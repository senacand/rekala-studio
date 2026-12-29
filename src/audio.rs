// SPDX-License-Identifier: MPL-2.0
//! 60 Hz automation with sample accurate playback at 48 kHz. Preview, audio review and
//! file encoding all reuse this bounded, seekable PCM mixer.
pub mod automation;
pub mod edges;
use crate::{
    animation::MAX_TICKS,
    editor::Focus,
    media::{DecoderPipe, file_decoder, process},
    model::*,
};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    collections::VecDeque,
    io::Cursor,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};
pub const HZ: u32 = 48000;
pub const TICK: usize = 800;
const PAGE: i32 = 60 * 12;
pub type Pair = [f32; 2];
pub const CURVES: &[(&str, &str)] = &[
    ("power", "Equal power"),
    ("linear", "Linear"),
    ("smooth", "Smooth S"),
    ("exponential", "Exponential"),
    ("fast", "Fast rise"),
    ("dip", "Dip to silence"),
];
pub fn rise(id: &str, t: f32) -> f32 {
    let u = t.clamp(0., 1.);
    match id {
        "linear" => u,
        "smooth" => u * u * (3. - 2. * u),
        "exponential" => u * u * u,
        "fast" => 1. - (1. - u).powi(3),
        _ => (u * std::f32::consts::FRAC_PI_2).sin(),
    }
}
fn linear(db: f32) -> f32 {
    if db <= -80. {
        0.
    } else {
        10f32.powf(db.min(60.) * 0.05)
    }
}
pub fn settings(l: &Layer) -> &Value {
    &l.meta["mix"]
}
pub fn mix_mut(l: &mut Layer) -> &mut Value {
    let meta = l.meta_mut();
    if !meta["mix"].is_object() {
        meta["mix"] = json!({});
    }
    &mut meta["mix"]
}
pub fn stream(l: &Layer) -> usize {
    int(settings(l), "stream", 0).max(0) as usize
}
pub fn mix_field(key: &str) -> bool {
    matches!(key, "gainDb" | "pan" | "mute" | "trimDb" | "duckDb")
}
/// A pinned music guide belongs to the root scene. "main" is a lookup
/// alias and a project may store any stable ID for that scene.
pub fn guide_eligible(p: &Project, sc: &Source, l: &Layer) -> bool {
    l.kind == "audio"
        && p.source("main").is_some_and(|root| root.id == sc.id)
        && p.asset(&l.asset).is_some_and(|a| s(a, "kind") == "audio")
}

/// Never hide edits just because a nested source is temporarily silent.
pub fn show_mix(p: &Project, sc: &Source, l: &Layer) -> bool {
    if !l.audio() || !has_audio(p, l) {
        return false;
    }
    if l.kind != "scene" {
        return true;
    }
    let m = settings(l);
    b(m, "solo")
        || int(m, "fadeIn", 0) > 0
        || int(m, "fadeOut", 0) > 0
        || !s(m, "next").is_empty()
        || l.props
            .iter()
            .any(|(k, v)| mix_field(k) && (!v.track.keys.is_empty() || v.track.initial != 0.))
        || sc.layers.iter().any(|other| s(settings(other), "next") == l.id)
        || p.audible_source(&l.source, 0)
}
pub fn has_audio(p: &Project, l: &Layer) -> bool {
    if let Some(a) = p.asset(&l.asset)
        && s(a, "kind") == "video"
        && stream(l) >= crate::clips::streams(a)
    {
        // A replacement can lack a selected stream. Preserve that selection
        // and play silence until the user chooses a different track.
        return false;
    }
    if b(settings(l), "detached") {
        return false;
    }
    match l.kind.as_str() {
        "audio" | "scene" => true,
        "video" => p
            .asset(&l.asset)
            .is_some_and(|v| b(v, "hasAudio") || b(v, "hasSound") || !arr(v, "streams").is_empty()),
        _ => false,
    }
}
fn frames(p: &Project, l: &Layer) -> i32 {
    p.asset(&l.asset).map_or_else(
        || p.source(&l.source).map_or(l.length, |sc| sc.ticks),
        |a| int(a, "frames", l.length),
    )
}
#[derive(Clone, Debug)]
pub struct Join {
    pub start: i32,
    pub end: i32,
    pub dip: bool,
    pub curve: String,
}
impl Join {
    pub fn between(doc: &Project, a: &Layer, b: &Layer) -> Option<Self> {
        let m = settings(a);
        let size = int(m, "duration", 0).clamp(0, MAX_TICKS);
        if size <= 0 || a.start > b.start || a.end() > b.end() || a.end() < b.start || a.id == b.id {
            return None;
        }
        let mut lo = b.start;
        let mut hi = a.end();
        let curve = s(m, "curve").to_string();
        if hi == lo && curve != "dip" {
            let head = if b.speed < 0. {
                frames(doc, b) as f64 - 1. - b.offset
            } else {
                b.offset
            };
            let tail = if a.speed < 0. {
                a.offset + 1.
            } else {
                frames(doc, a) as f64 - a.offset
            };
            let before = if b.repeat {
                b.start
            } else {
                (head / b.speed.abs().max(1e-6)).floor() as i32
            };
            let after = if a.repeat {
                b.length
            } else {
                (tail / a.speed.abs().max(1e-6)).floor() as i32 - a.length
            };
            lo = lo.saturating_sub(before.max(0)).max(a.start);
            hi = hi.saturating_add(after.max(0)).min(b.end());
        }
        if hi == lo || curve == "dip" {
            let mid = (a.end() + b.start) / 2;
            let part = ((size + 1) / 2).min(mid - a.start).min(b.end() - mid).max(1);
            return Some(Self {
                start: mid - part,
                end: mid + part,
                dip: true,
                curve,
            });
        }
        let size = size.min(hi - lo);
        let start = match int(m, "align", 0) {
            -1 => a.end() - size,
            1 => b.start,
            _ => (a.end() + b.start - size) / 2,
        }
        .clamp(lo, hi - size);
        Some(Self {
            start,
            end: start + size,
            dip: false,
            curve,
        })
    }
    pub fn factor(&self, t: f32, incoming: bool) -> f32 {
        let mut u = (t - self.start as f32) / (self.end - self.start).max(1) as f32;
        if !incoming {
            u = 1. - u;
        }
        if self.dip {
            rise("smooth", u * 2. - 1.)
        } else {
            rise(&self.curve, u)
        }
    }
}
pub fn gain(l: &Layer, t: f64) -> Pair {
    let k = (t.floor() as i32).clamp(l.start, l.end().max(l.start + 1) - 1);
    if l.f("mute", k, 0.) >= 0.5 || l.f("visible", k, 1.) < 0.5 {
        return [0.; 2];
    }
    let db = l.f("gainDb", k, 0.);
    let mut g = if db <= -80. {
        0.
    } else {
        linear(db + l.f("trimDb", k, 0.) + l.f("duckDb", k, 0.))
    };
    let pan = l.f("pan", k, 0.) * 0.01;
    let m = settings(l);
    let fi = int(m, "fadeIn", 0);
    let fo = int(m, "fadeOut", 0);
    if fi > 0 {
        g *= rise(s(m, "inCurve"), (t - l.start as f64) as f32 / fi as f32)
    }
    if fo > 0 {
        g *= rise(s(m, "outCurve"), (l.end() as f64 - t) as f32 / fo as f32)
    }
    [g * (1. - pan.max(0.)), g * (1. + pan.min(0.))]
}

struct Page {
    path: PathBuf,
    stream: usize,
    index: i32,
    samples: Arc<[Pair]>,
}
// Source offsets refer to the first sample of a 60 Hz tick. Reverse
// reads begin at its last sample, even after a fractional trim.
fn source_sample(tick: f64, rate: f64) -> f64 {
    tick * TICK as f64 + if rate < 0. { (TICK - 1) as f64 } else { 0. }
}
#[derive(Default)]
pub struct Mixer {
    verify_sources: bool,
    audible: std::collections::BTreeSet<String>,
    voices: std::collections::BTreeSet<String>,
    pages: VecDeque<Page>,
    paths: std::collections::HashMap<(PathBuf, String), PathBuf>,
}
pub struct Sound<'a> {
    pub doc: &'a Project,
    pub root: &'a Path,
    pub scene: &'a str,
    pub start: i32,
    pub length: i32,
    pub layer: Option<&'a str>,
    pub route: &'a [String],
}
impl<'a> Sound<'a> {
    pub fn new(doc: &'a Project, root: &'a Path, scene: &'a str, start: i32, length: i32) -> Self {
        Self {
            doc,
            root,
            scene,
            start,
            length,
            layer: None,
            route: &[],
        }
    }
}
#[derive(Copy, Clone)]
struct Clock {
    tick: f64,
    rate: f64,
    from: Pair,
    to: Pair,
    depth: u8,
}
impl Mixer {
    fn page(
        &mut self,
        path: &Path,
        stream: usize,
        index: i32,
        cancel: &dyn Fn() -> bool,
    ) -> Result<Arc<[Pair]>> {
        if let Some(item) = self
            .pages
            .iter()
            .find(|x| x.path == path && x.stream == stream && x.index == index)
        {
            return Ok(item.samples.clone());
        }
        // Decode one second before a page boundary. Resampling from timestamp zero
        // preserves delayed streams and lets compressed audio settle before the cut.
        let at = index * PAGE;
        let seek = (at - 60).max(0);
        let trim = (at - seek) as usize * TICK;
        let samples = PAGE as usize * TICK + 2;
        let mut command = file_decoder()?;
        command.args(["-threads", "1"]);
        if seek > 0 {
            command.args(["-ss", &format!("{}", seek / 60)]);
        }
        let filter = format!(
            "aresample=48000:async=1:first_pts=0,atrim=start_sample={trim},asetpts=PTS-STARTPTS,apad=whole_len={samples},atrim=end_sample={samples}"
        );
        command.arg("-i").arg(path).args([
            "-map",
            &format!("0:a:{stream}"),
            "-vn",
            "-sn",
            "-dn",
            "-af",
            &filter,
            "-ac",
            "2",
            "-ar",
            "48000",
            "-f",
            "f32le",
            "pipe:1",
        ]);
        let result = process::capture(&mut command, samples * 8, Duration::from_secs(30), || {
            ensure!(!cancel(), "Audio decode cancelled");
            Ok(())
        })
        .context("Failed to decode sound")?;
        ensure!(
            result.status.success(),
            "Cannot read audio from {}. {}",
            path.display(),
            String::from_utf8_lossy(&result.stderr)
        );
        let samples: Arc<[Pair]> = result
            .stdout
            .as_chunks::<8>()
            .0
            .iter()
            .map(|v| {
                let val = |b: &[u8]| {
                    let f = f32::from_le_bytes([b[0], b[1], b[2], b[3]]);
                    if f.is_finite() { f } else { 0. }
                };
                [val(v), val(&v[4..])]
            })
            .collect::<Vec<_>>()
            .into();
        if self.pages.len() >= 18 {
            self.pages.pop_front();
        }
        self.pages.push_back(Page {
            path: path.into(),
            stream,
            index,
            samples: samples.clone(),
        });
        Ok(samples)
    }
    fn clip(
        &mut self,
        job: &Sound<'_>,
        l: &Layer,
        clock: Clock,
        buf: &mut [Pair],
        cancel: &dyn Fn() -> bool,
    ) -> Result<()> {
        let a = job
            .doc
            .asset(&l.asset)
            .with_context(|| format!("Missing audio for {}", l.name))?;
        let key = (
            job.root.into(),
            format!(
                "{}|{}|{}|{}|{}",
                l.asset,
                s(a, "path"),
                s(&a["videoLink"], "key"),
                s(a, "videoSample"),
                s(a, "videoStamp")
            ),
        );
        let file = if let Some(path) = self.paths.get(&key) {
            path.clone()
        } else {
            if self.verify_sources {
                job.doc.verify_managed(job.root, a)?;
            }
            let path = job.doc.asset_file(job.root, a)?;
            self.pages.retain(|page| page.path != path);
            self.paths.insert(key, path.clone());
            path
        };
        let duration = int(a, "frames", l.length).max(1) as f64 * TICK as f64;
        let start = source_sample(clock.tick, clock.rate);
        let page_size = PAGE as f64 * TICK as f64;
        let mut current = -1;
        let mut data: Arc<[Pair]> = Arc::from([]);
        for (i, dst) in buf.iter_mut().enumerate() {
            let progress = i as f64 / TICK as f64;
            let mut t = start + clock.rate * i as f64;
            if l.repeat {
                t = t.rem_euclid(duration)
            }
            if !(0.0..duration).contains(&t) {
                continue;
            }
            let index = (t / page_size).floor() as i32;
            if current != index {
                data = self.page(&file, stream(l), index, cancel)?;
                current = index;
            }
            let x = t - index as f64 * page_size;
            let n = x.floor() as usize;
            let Some(&left) = data.get(n) else { continue };
            let frac = x.fract() as f32;
            let right = if l.repeat && t + 1. >= duration && frac > 0. {
                self.page(&file, stream(l), 0, cancel)?
                    .first()
                    .copied()
                    .unwrap_or(left)
            } else {
                data.get(n + 1).copied().unwrap_or(left)
            };
            for ch in 0..2 {
                let gain = clock.from[ch] + (clock.to[ch] - clock.from[ch]) * progress as f32;
                dst[ch] += (left[ch] + (right[ch] - left[ch]) * frac) * gain;
            }
        }
        Ok(())
    }
    fn visit(
        &mut self,
        job: &Sound<'_>,
        scene: &Source,
        clock: Clock,
        buf: &mut [Pair],
        cancel: &dyn Fn() -> bool,
    ) -> Result<()> {
        ensure!(clock.depth < 26, "Too many nested audio tracks");
        let solo = !self.audible.is_empty();
        for l in &scene.layers {
            if job
                .route
                .get(usize::from(clock.depth))
                .is_some_and(|k| k != &l.id)
                || !has_audio(job.doc, l)
                || solo && !self.audible.contains(&l.id)
                || clock.depth == 0 && job.layer.is_some_and(|k| k != l.id)
            {
                continue;
            }
            let input = scene
                .layers
                .iter()
                .find(|a| s(settings(a), "next") == l.id)
                .and_then(|a| Join::between(job.doc, a, l));
            let output = scene
                .layer(s(settings(l), "next"))
                .and_then(|a| Join::between(job.doc, l, a));
            if clock.tick < input.as_ref().map_or(l.start, |v| v.start) as f64
                || clock.tick >= output.as_ref().map_or(l.end(), |v| v.end) as f64
            {
                continue;
            }
            let factor = |time: f64, up: Pair| {
                let [a, b] = gain(l, time);
                let fades = input.as_ref().map_or(1., |j| j.factor(time as f32, true))
                    * output.as_ref().map_or(1., |j| j.factor(time as f32, false));
                [a * up[0] * fades, b * up[1] * fades]
            };
            let (tick, rate) = l.retimed(clock.tick);
            let next = Clock {
                tick,
                rate: clock.rate * rate,
                depth: clock.depth + 1,
                from: factor(clock.tick, clock.from),
                to: factor(clock.tick + clock.rate, clock.to),
            };
            if next.from == [0.; 2] && next.to == [0.; 2] {
                continue;
            }
            if l.kind == "scene"
                || l.kind == "audio" && l.asset.is_empty() && job.doc.source(&l.source).is_some()
            {
                let sc = job.doc.source(&l.source).context("Linked audio source missing")?;
                let tick = if l.repeat {
                    next.tick.rem_euclid(sc.ticks as f64)
                } else {
                    next.tick
                };
                self.visit(job, sc, Clock { tick, ..next }, buf, cancel)?;
            } else {
                if !self.voices.contains(&l.id) {
                    self.voices.insert(l.id.clone());
                }
                self.clip(job, l, next, buf, cancel)?
            }
        }
        Ok(())
    }
    pub fn voice_count(&self) -> usize {
        self.voices.len()
    }
    pub fn mix(&mut self, job: &Sound<'_>) -> Result<Vec<Pair>> {
        self.mix_until(job, &|| false)
    }
    /// Cancel superseded preview work even while FFmpeg is reading a page.
    /// Completed pages stay cached. A partial page is never published.
    pub fn mix_until(&mut self, job: &Sound<'_>, cancel: &dyn Fn() -> bool) -> Result<Vec<Pair>> {
        self.voices.clear();
        ensure!(
            (1..=3600).contains(&job.length),
            "Mix at most 60 seconds per block"
        );
        let scene = job.doc.source(job.scene).context("Select a scene to mix")?;
        self.audible.clear();
        // Soloing a voice in a nested Scene silences the surrounding mix but
        // keeps its entire path through the parent buses audible.
        if job.doc.sources.iter().any(|sc| {
            sc.layers
                .iter()
                .any(|l| b(settings(l), "solo") && has_audio(job.doc, l))
        }) {
            for (_, path) in stems(job.doc, job.scene)? {
                self.audible.extend(path);
            }
        }
        let mut buf = vec![[0.; 2]; job.length as usize * TICK];
        for (i, block) in buf.chunks_mut(TICK).enumerate() {
            ensure!(!cancel(), "Audio mix cancelled");
            let clock = Clock {
                tick: job.start.saturating_add(i as i32) as f64,
                rate: 1.,
                from: [1., 1.],
                to: [1., 1.],
                depth: 0,
            };
            self.visit(job, scene, clock, block, cancel)?;
        }
        Ok(buf)
    }
}
pub fn playback_origin(p: &Project, f: &Focus) -> (String, i32) {
    let (source, at) = crate::scope::outer_frame(p, &f.source, f.time, &f.parents);
    (source.to_owned(), at)
}
pub fn wav(
    job: &Sound<'_>,
    cancel: impl Fn() -> bool,
    writer: impl std::io::Write + std::io::Seek,
) -> Result<f32> {
    Ok(write_wav(job, cancel, writer, false)?.0)
}
/// Preserve over-unity levels in stems. The mix for AAC uses clipped signed PCM.
pub fn write_wav(
    job: &Sound<'_>,
    cancel: impl Fn() -> bool,
    writer: impl std::io::Write + std::io::Seek,
    float: bool,
) -> Result<(f32, i32)> {
    let mut peak = 0f32;
    let mut at = -1;
    ensure!(
        job.length > 0
            && (job.length as u64) * (TICK as u64) * if float { 8 } else { 4 } < u64::from(u32::MAX) - 256,
        "WAV exceeds 4 GiB. Export a shorter range."
    );
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: HZ,
        bits_per_sample: if float { 32 } else { 16 },
        sample_format: if float {
            hound::SampleFormat::Float
        } else {
            hound::SampleFormat::Int
        },
    };
    let mut wav = hound::WavWriter::new(writer, spec)?;
    let mut mixer = Mixer {
        verify_sources: true,
        ..Mixer::default()
    };
    for offset in (0..job.length).step_by(120) {
        ensure!(!cancel(), "Audio render cancelled");
        let mut page = Sound::new(
            job.doc,
            job.root,
            job.scene,
            job.start + offset,
            120.min(job.length - offset),
        );
        page.layer = job.layer;
        page.route = job.route;
        for (index, pair) in mixer.mix_until(&page, &cancel)?.into_iter().enumerate() {
            for v in pair {
                if v.abs() > peak {
                    peak = v.abs();
                    at = page.start.saturating_add((index / TICK) as i32);
                }
                if float {
                    wav.write_sample(v)?;
                } else {
                    wav.write_sample((v.clamp(-1., 1.) * 32767.).round() as i16)?;
                }
            }
        }
    }
    wav.finalize()?;
    Ok((peak, at))
}
/// A stem is a path through placements. Two placements of one asset are distinct.
pub fn stems(p: &Project, scene: &str) -> Result<Vec<(String, Vec<String>)>> {
    stems_in(p, scene, None)
}
pub fn stems_in(p: &Project, scene: &str, window: Option<(i32, i32)>) -> Result<Vec<(String, Vec<String>)>> {
    routed_stems(p, scene, window).map(|(tracks, _)| tracks)
}
pub type StemRoutes = Vec<(String, Vec<String>)>;
pub fn routed_stems(p: &Project, scene: &str, window: Option<(i32, i32)>) -> Result<(StemRoutes, bool)> {
    struct Route {
        name: String,
        path: Vec<String>,
        solo: bool,
        intersects: bool,
    }
    fn visit(
        p: &Project,
        k: &str,
        chain: &mut Vec<String>,
        out: &mut Vec<Route>,
        window: Option<(i32, i32)>,
        solo: bool,
        budget: &mut u32,
    ) -> Result<()> {
        ensure!(
            chain.len() < 26 && *budget > 0,
            "Too many nested audio placements"
        );
        *budget -= 1;
        let sc = p.source(k).context("Missing audio scene")?;
        for l in &sc.layers {
            if !has_audio(p, l) {
                continue;
            }
            let solo = solo || b(settings(l), "solo");
            let part = window.map(|(a, b)| {
                let incoming = sc
                    .layers
                    .iter()
                    .find(|other| s(settings(other), "next") == l.id)
                    .and_then(|other| Join::between(p, other, l));
                let outgoing = sc
                    .layer(s(settings(l), "next"))
                    .and_then(|other| Join::between(p, l, other));
                (
                    a.max(incoming.map_or(l.start, |f| f.start)),
                    b.min(outgoing.map_or(l.end(), |f| f.end)),
                )
            });
            chain.push(l.id.clone());
            if l.kind == "scene" || l.kind == "audio" && l.asset.is_empty() && !l.source.is_empty() {
                let range = match part {
                    Some((a, b)) if b <= a => Some((0, 0)),
                    Some((a, b)) if !l.repeat && l.speed == 1. && l.ramp().is_none() => Some((
                        (l.retimed(a as f64).0).floor() as i32,
                        (l.retimed(b as f64).0).ceil() as i32,
                    )),
                    _ => None,
                };
                visit(p, &l.source, chain, out, range, solo, budget)?;
            } else {
                ensure!(
                    out.len() < 2048,
                    "Over 2048 audio sources. Export a shorter Scene."
                );
                out.push(Route {
                    name: l.name.clone(),
                    path: chain.clone(),
                    solo,
                    intersects: part.is_none_or(|(a, b)| b > a),
                });
            }
            chain.pop();
        }
        Ok(())
    }
    let mut out = vec![];
    visit(p, scene, &mut vec![], &mut out, window, false, &mut 8192)?;
    let solo = out.iter().any(|v| v.solo);
    Ok((
        out.into_iter()
            .filter(|v| v.intersects && (!solo || v.solo))
            .map(|v| (v.name, v.path))
            .collect(),
        solo,
    ))
}
pub fn wave_bytes(job: &Sound<'_>) -> Result<Vec<u8>> {
    ensure!(
        (1..=1200).contains(&job.length),
        "Use an audio review window up to 20 seconds"
    );
    let mut data = Cursor::new(Vec::new());
    wav(job, || false, &mut data)?;
    Ok(data.into_inner())
}
/// Eight peaks per tick preserve onsets even when the ruler is zoomed into frames.
pub const WAVE_PARTS: usize = 8;
pub fn peaks(path: &Path, stream: usize) -> Result<Vec<f32>> {
    let mut command = file_decoder()?;
    command.args(["-threads", "1", "-i"]).arg(path).args([
        "-map",
        &format!("0:a:{stream}"),
        "-vn",
        "-sn",
        "-dn",
        "-af",
        "aresample=48000:async=1:first_pts=0",
        "-ac",
        "2",
        "-ar",
        "48000",
        "-f",
        "s16le",
        "pipe:1",
    ]);
    let mut pipe = DecoderPipe::open(&mut command)?;
    let mut bands = Vec::new();
    let mut bytes = vec![0u8; TICK * 4 * 60];
    let maximum = MAX_TICKS as usize * WAVE_PARTS;
    while bands.len() < maximum {
        let len = pipe.read_block(&mut bytes)?;
        for block in bytes[..len]
            .chunks(TICK * 4 / WAVE_PARTS)
            .take(maximum - bands.len())
        {
            bands.push(
                block
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|b| i16::from_le_bytes([b[0], b[1]]).unsigned_abs())
                    .max()
                    .unwrap_or(0) as f32
                    / 32768.,
            );
        }
        if len < bytes.len() {
            break;
        }
    }
    Ok(bands)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reverse_starts_at_the_same_sample_at_any_speed() {
        for tick in [479.5, PAGE as f64 - 0.5, PAGE as f64] {
            assert_eq!(source_sample(tick, 1.5), tick * 800.);
            for rate in [-0.5, -1., -1.5, -4.] {
                let start = source_sample(tick, rate);
                assert_eq!(start, (tick + 1.) * 800. - 1.);
                assert_eq!(source_sample(tick + rate, rate), start + 800. * rate);
            }
        }
    }
    #[test]
    fn curves_and_gain() -> Result<()> {
        let c = Catalog::load()?;
        let mut l = c.create("audio", "A", 60)?;
        for (id, _) in CURVES {
            assert_eq!(rise(id, 0.), 0.);
            assert!((rise(id, 1.) - 1.).abs() < 0.001);
        }
        mix_mut(&mut l)["fadeIn"] = json!(30);
        assert_eq!(gain(&l, 0.), [0., 0.]);
        assert!((gain(&l, 15.)[0] - 0.707).abs() < 0.001);
        l.set("pan", 0, -100.)?;
        assert_eq!(gain(&l, 30.), [1., 0.]);
        Ok(())
    }
}

/// Read guide samples *before* clip volume automation, retaining source offset and speed.
pub fn guide<'a>(p: &'a Project, f: &Focus) -> Option<(&'a Layer, i32)> {
    let mut origin = 0;
    let mut scene = p.source(&f.source)?;
    for visit in f.parents.iter().rev() {
        if let Some(layer) = scene
            .layers
            .iter()
            .find(|l| b(settings(l), "guide") && !l.asset.is_empty())
        {
            return Some((layer, origin));
        }
        let outer = p.source(&visit.source)?;
        let placement = outer.layer(&visit.layer)?;
        if placement.source != scene.id {
            break;
        }
        origin = origin.saturating_add(placement.parent_tick(0)?);
        scene = outer;
    }
    scene
        .layers
        .iter()
        .find(|l| b(settings(l), "guide") && !l.asset.is_empty())
        .map(|l| (l.as_ref(), origin))
}
#[allow(clippy::too_many_arguments)]
pub fn amplitude(
    p: &Project,
    root: &Path,
    f: &Focus,
    first: i32,
    last: i32,
    step: i32,
    lo: f64,
    hi: f64,
) -> Result<Vec<(i32, f64)>> {
    ensure!(
        step > 0 && first >= 0 && first <= last && last < MAX_TICKS && (last - first) / step < 100_000,
        "Select a shorter range or wider spacing"
    );
    let (layer, offset) = guide(p, f).context("Choose a music guide in this Scene or a parent first")?;
    let mut mixer = Mixer::default();
    let sound = Sound::new(p, root, &f.source, first, last - first + 1);
    let mut peaks = vec![];
    let mut maximum = 0.0005f64;
    let mut t = first;
    let mut left = first;
    let mut block = [[0f32; 2]; TICK];
    loop {
        let mut rms = 0f64;
        let next = t.saturating_add(step).min(last);
        let end = if t == last { last + 1 } else { (t + next) / 2 + 1 };
        for frame in left..end {
            let at = frame.saturating_add(offset);
            if at < layer.start || at >= layer.end() {
                continue;
            }
            let (tick, rate) = layer.retimed(f64::from(at));
            block.fill([0.; 2]);
            mixer.clip(
                &sound,
                layer,
                Clock {
                    tick,
                    rate,
                    from: [1.; 2],
                    to: [1.; 2],
                    depth: 0,
                },
                &mut block,
                &|| false,
            )?;
            rms += block.iter().flatten().map(|&s| f64::from(s).powi(2)).sum::<f64>();
        }
        let level = (rms / (f64::from(end - left) * 2. * TICK as f64)).sqrt();
        maximum = maximum.max(level);
        peaks.push((t, level));
        if t == last {
            break;
        }
        t = next;
        left = end;
    }
    let mut keys = Vec::<(i32, f64)>::new();
    for (tick, amplitude) in peaks {
        let v = lo + (amplitude / maximum) * (hi - lo);
        if let [.., (_, first), (_, second)] = keys.as_slice()
            && *first == v
            && *second == v
        {
            keys.pop();
        }
        keys.push((tick, v));
    }
    Ok(keys)
}

#[cfg(test)]
mod mix_visibility {
    use super::*;
    #[test]
    fn nested_audio_uses_routing_and_keeps_edits() -> Result<()> {
        let lib = Catalog::load()?;
        let mut p = Project::blank("Mix check");
        let root = p.add_source(&lib, "Parent", false, 100)?;
        let child = p.add_source(&lib, "Child", false, 100)?;
        let sc = p.source(&root).context("parent")?;
        let mut l = p.create_layer(&lib, sc, "scene", "Link", "", &child)?;
        assert!(!show_mix(&p, sc, &l));
        l.prop_mut("gainDb")?.track.initial = -4.;
        assert!(show_mix(&p, sc, &l));
        l.prop_mut("gainDb")?.track.initial = 0.;
        let mut leaf = lib.create("audio", "Guide", 100)?;
        leaf.asset = "track".into();
        p.source_mut(&child)?.insert(leaf);
        assert!(show_mix(&p, p.source(&root).context("parent")?, &l));
        mix_mut(&mut l)["detached"] = json!(true);
        assert!(!show_mix(&p, p.source(&root).context("parent")?, &l));
        Ok(())
    }
}
