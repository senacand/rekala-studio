// SPDX-License-Identifier: MPL-2.0
//! Clip timing is separate from decoding. Both the desktop and the MCP use
//! these edit operations, including when a linked clip is hidden or muted.
use crate::{
    animation::MAX_TICKS,
    audio::{self, mix_mut, settings},
    model::*,
    retime::Ramp,
};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::sync::Arc;

/// The destination frame and the selected range inside the source stream.
/// A zero length uses the remainder of the recording.
#[derive(Clone, Copy, Debug, Default)]
pub struct AudioPlacement {
    pub start: i32,
    pub offset: i32,
    pub length: i32,
    pub stream: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct Fade<'a> {
    pub kind: &'a str,
    pub ticks: i32,
    pub align: i32,
    pub overlap: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MediaEdit {
    Move(i32),
    Trim(i32, i32),
    Timing {
        first: i32,
        duration: i32,
        media_in: f64,
        speed: f64,
        repeat: bool,
    },
    Speed(f64),
    Reverse,
    /// Loop button or MCP loop command, using the scene's right edge.
    Repeat(bool),
    /// Timing form with an explicit duration. Keep the trim handles in place.
    RepeatWithinTrim(bool),
    Ramp(Value),
    Freeze(i32, i32),
    Resume(i32),
    Reset,
}
/// Return the playable part of this interval if the clip stops looping.
/// Speed ramps are monotone but their inverse is not affine. Search the
/// sampled times to retain the last valid tick for either travel direction.
fn without_loop(layer: &Layer, span: i32) -> Result<i32> {
    let valid = |i: i32| {
        let t = layer.layer_time(layer.start.saturating_add(i));
        t >= -1e-8 && t < f64::from(span)
    };
    ensure!(valid(0), "Source in is outside this recording");
    let mut lo = 0;
    let mut hi = layer.length.max(1);
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if valid(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Ok(hi)
}
fn separated_name(base: &str, asset: Option<&Value>, stream: usize, several: bool) -> String {
    let label = if several {
        asset
            .and_then(|a| arr(a, "streams").get(stream))
            .map(|v| s(v, "name").trim())
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| format!("Track {}", stream + 1))
    } else {
        "Audio".to_owned()
    };
    let title = format!("{base} · {label}");
    if title.chars().count() <= 60 {
        title
    } else {
        title.chars().take(59).chain(['…']).collect()
    }
}
pub fn streams(a: &Value) -> usize {
    arr(a, "streams").len().max(usize::from(
        b(a, "hasSound") || b(a, "hasAudio") || s(a, "kind") == "audio",
    ))
}
impl Project {
    pub fn has_solos(&self) -> bool {
        self.sources.iter().any(|sc| sc.has_solos())
    }

    /// The transport badge is project-wide. Check every affected clip before
    /// making any change, and leave unrelated sources shared with undo history.
    pub fn clear_solos(&mut self) -> Result<()> {
        for sc in &self.sources {
            for clip in sc
                .layers
                .iter()
                .filter(|clip| clip.audio() && b(settings(clip), "solo"))
            {
                clip.editable()?;
            }
        }
        for sc in &mut self.sources {
            if sc.has_solos() {
                Arc::make_mut(sc).mix_flag("", "solo", false)?;
            }
        }
        Ok(())
    }
    pub fn choose_stream(&mut self, sid: &str, id: &str, index: usize) -> Result<()> {
        let clip = self
            .source(sid)
            .and_then(|sc| sc.layer(id))
            .context("Choose a sound source")?;
        clip.editable()?;
        ensure!(
            clip.audio() && self.asset(&clip.asset).is_some_and(|v| index < streams(v)),
            "Choose an existing stream"
        );
        mix_mut(self.source_mut(sid)?.layer_mut(id)?)["stream"] = json!(index);
        Ok(())
    }
    pub fn media_span(&self, l: &Layer) -> i32 {
        self.asset(&l.asset)
            .map(|v| int(v, "frames", l.length))
            .or_else(|| self.source(&l.source).map(|s| s.ticks))
            .unwrap_or(l.length)
            .max(1)
    }
    pub fn media_edit(&mut self, sid: &str, id: &str, op: MediaEdit) -> Result<()> {
        let sc = self.source(sid).context("Scene missing")?;
        let r = sc.layer(id).context("Choose a clip")?;
        ensure!(
            matches!(&*r.kind, "video" | "audio" | "scene"),
            "Choose an audio, video or Scene clip"
        );
        let delta = |t: i32| t.saturating_sub(r.start);
        let op_length = r.length;
        let origin = r.offset;
        let old_rate = r.speed;
        let target = match op {
            MediaEdit::Move(t) | MediaEdit::Trim(t, _) | MediaEdit::Timing { first: t, .. } => delta(t),
            _ => 0,
        };
        let ids = if matches!(op, MediaEdit::Freeze(..) | MediaEdit::Resume(..)) {
            vec![id.to_string()]
        } else {
            sc.related(&[id.to_string()], false)?
        };
        let mut edge = 0;
        for key in ids {
            let l = self
                .source(sid)
                .and_then(|sc| sc.layer(&key))
                .context("Missing linked layer")?;
            let span = self.media_span(l);
            let sc = self.source_mut(sid)?;
            let scene_ticks = sc.ticks;
            let r = sc.layer_mut(&key)?;
            r.editable()?;
            let start = r.start.saturating_add(target);
            match &op {
                MediaEdit::Move(_) => r.shift(target)?,
                MediaEdit::Trim(_, length) => {
                    let len = r.length.saturating_add(length.saturating_sub(op_length));
                    r.trim_span(start, len)?;
                }
                MediaEdit::Timing {
                    duration,
                    media_in,
                    speed,
                    repeat,
                    ..
                } => {
                    // A separately recorded soundtrack can have a different
                    // source in point or length from the picture it follows.
                    let duration = if key == id {
                        *duration
                    } else {
                        r.length.saturating_add(duration.saturating_sub(op_length))
                    };
                    let media_in = if key == id {
                        *media_in
                    } else {
                        r.offset + (*media_in - origin)
                    };
                    let speed = if key == id {
                        *speed
                    } else {
                        r.speed * (*speed / old_rate)
                    };
                    ensure!(
                        (0.05..=8.).contains(&speed.abs())
                            && media_in.is_finite()
                            && media_in >= -1e-8
                            && media_in < f64::from(span),
                        "Invalid source position or playback speed"
                    );
                    ensure!(
                        (1..=MAX_TICKS).contains(&duration) && start.saturating_add(duration) > 0,
                        "Invalid clip length"
                    );
                    if target != 0 {
                        r.length = r.length.max(duration);
                        r.shift(target)?;
                    }
                    r.offset = media_in.max(0.);
                    r.repeat = *repeat;
                    r.speed = speed;
                    r.length = duration;
                    r.clear_ramp();
                }
                MediaEdit::Speed(speed) => {
                    let rate = if key == id {
                        *speed
                    } else {
                        r.speed * (*speed / old_rate)
                    };
                    r.stretch_speed(rate, span)?;
                }
                MediaEdit::Reverse => r.reverse()?,
                MediaEdit::RepeatWithinTrim(on) => r.repeat = *on,
                MediaEdit::Repeat(on) => {
                    if *on {
                        let duration = scene_ticks.saturating_sub(r.start);
                        ensure!(
                            (1..=MAX_TICKS).contains(&duration),
                            "Clip starts outside the scene"
                        );
                        r.length = duration;
                    } else if r.repeat {
                        r.offset = r.offset.rem_euclid(f64::from(span));
                        r.length = without_loop(r, span)?;
                    }
                    r.repeat = *on;
                }
                MediaEdit::Ramp(v) => {
                    let curve = Ramp::from_document(v, r.length)?;
                    ensure!(
                        curve.points.is_empty() || r.length >= 2,
                        "A speed curve needs at least two ticks"
                    );
                    let rate = r.curve_speed();
                    ensure!(
                        (0.04999..=8.0001).contains(&rate.abs()),
                        "The trimmed clip needs a speed between 0.05× and 8×"
                    );
                    r.speed = rate.signum() * rate.abs().clamp(0.05, 8.);
                    if curve.points.is_empty() {
                        r.clear_ramp();
                    } else {
                        r.put_ramp(curve)?;
                    }
                }
                MediaEdit::Freeze(at, length) => {
                    ensure!(
                        r.kind == "video" && *at >= r.start && *at < r.end(),
                        "Move inside the video to freeze it"
                    );
                    let which = r.time(*at, span);
                    let end = at.saturating_add((*length).max(1)).min(r.end());
                    let start = r.start;
                    let c = r.prop_mut("holdFrame")?;
                    let after = c.at(end);
                    let before = c.at(start);
                    if c.track.keys.is_empty() && *at > start {
                        c.set(start, before, true)?;
                    }
                    c.set(*at, f64::from(which), true)?;
                    c.set(end, after, true)?;
                }
                MediaEdit::Resume(at) => r.prop_mut("holdFrame")?.set(*at, -1., true)?,
                MediaEdit::Reset => {
                    r.offset = 0.;
                    r.speed = 1.;
                    r.length = span.min(scene_ticks.saturating_sub(r.start).max(1));
                    r.repeat = false;
                    r.clear_ramp();
                }
            }
            let r = sc.layer(&key).context("Missing linked layer")?;
            ensure!(r.end() > 0 && r.end() <= MAX_TICKS, "Clip outside timeline");
            let end = r.layer_time(r.end() - 1);
            if !r.repeat
                && !matches!(
                    op,
                    MediaEdit::Move(_) | MediaEdit::Freeze(..) | MediaEdit::Resume(..)
                )
            {
                ensure!(
                    r.offset >= -0.00001
                        && r.offset < f64::from(span)
                        && end >= -0.00001
                        && end < f64::from(span) + 0.00001,
                    "This edit runs past the available media. Shorten the clip or turn on Loop."
                );
            }
            edge = edge.max(r.end());
        }
        self.source_mut(sid)?.extend_for(edge)?;
        self.resync_cuts();
        Ok(())
    }
    /// Replace the project soundtrack in place. This is distinct from pinning
    /// an arbitrary existing clip for nested editing. Both calls keep the
    /// guide on the normal audio timeline and never add a parallel copy.
    pub fn set_soundtrack(&mut self, lib: &Catalog, asset: &str, fit: bool) -> Result<String> {
        let main = self.source("main").context("Open a project")?;
        let sid = main.id.clone();
        let old = main
            .layers
            .iter()
            .find(|r| r.kind == "audio" && b(settings(r), "guide"));
        let prior = old.map(|v| v.id.clone());
        if old.is_none() && asset.is_empty() {
            return Ok(String::new());
        }
        ensure!(
            !main.output().is_some_and(|l| l.locked),
            "Unlock the main scene output first"
        );
        if let Some(l) = old {
            l.editable()?;
            ensure!(
                s(settings(l), "link").is_empty(),
                "Unlink the music from the picture before changing the guide"
            );
            if asset.is_empty() {
                ensure!(
                    !arr(&self.meta, "marks").iter().any(|m| s(m, "selection") == l.id),
                    "Resolve the review notes on the guide before removing it"
                );
                let id = l.id.clone();
                self.source_mut(&sid)?.remove_layers(&[id])?;
                return Ok(String::new());
            }
        }
        let data = self
            .asset(asset)
            .filter(|a| s(a, "kind") == "audio")
            .context("Select an audio file in Assets")?;
        let frames = int(data, "frames", 0);
        ensure!(
            (1..=MAX_TICKS).contains(&frames),
            "The music file has no valid duration"
        );
        let len = if fit { frames } else { frames.min(main.ticks) };
        let mut row = self.create_layer(lib, main, "audio", "", asset, "")?;
        row.length = len;
        let clip = prior.clone().unwrap_or_else(|| row.id.clone());
        let target = self.source_mut(&sid)?;
        if prior.is_some() {
            let replace = target.layer_mut(&clip)?;
            replace.asset = row.asset;
            replace.name = row.name;
            replace.start = 0;
            replace.offset = 0.;
            replace.speed = 1.;
            replace.repeat = false;
            replace.length = len;
            replace.clear_ramp();
            let mix = mix_mut(replace);
            mix["stream"] = json!(0);
            for key in ["fadeIn", "fadeOut"] {
                if int(mix, key, 0) > len {
                    mix[key] = json!(len);
                }
            }
        } else {
            mix_mut(&mut row)["guide"] = json!(true);
            target.insert(row);
        }
        if fit {
            if let Some((end, why)) = self.duration_targets().get(sid.as_str()) {
                ensure!(
                    *end <= frames,
                    "{why} continues past the end of the music. Keep the current duration or trim it first."
                );
            }
            self.set_duration(&sid, frames, false)?;
        }
        Ok(clip)
    }
    pub fn place_sound(
        &mut self,
        lib: &Catalog,
        sid: &str,
        asset: &str,
        placement: AudioPlacement,
    ) -> Result<String> {
        let AudioPlacement {
            start,
            offset,
            length,
            stream,
        } = placement;
        let a = self.asset(asset).context("Missing audio asset")?;
        ensure!(
            matches!(s(a, "kind"), "audio" | "video") && streams(a) > stream,
            "Choose a file with that audio stream"
        );
        let sc = self.source(sid).context("Open a Scene")?;
        let mut l = self.create_layer(lib, sc, "audio", "", asset, "")?;
        let available = l.length.saturating_sub(offset);
        ensure!(
            offset >= 0 && available > 0 && length >= 0 && length <= available,
            "Choose a range within the audio source"
        );
        l.start = start;
        l.offset = f64::from(offset);
        l.length = if length == 0 { available } else { length };
        ensure!(
            l.end() > 0 && l.end() <= MAX_TICKS,
            "Place at least one tick inside this Scene"
        );
        if sc.layers.iter().all(|r| r.kind == "output") && s(&self.meta, "starterScene") == sid {
            mix_mut(&mut l)["guide"] = json!(true);
        }
        mix_mut(&mut l)["stream"] = json!(stream);
        let id = l.id.clone();
        let sc = self.source_mut(sid)?;
        sc.extend_for(l.end())?;
        sc.insert(l);
        Ok(id)
    }
    pub fn detach(
        &mut self,
        lib: &Catalog,
        sid: &str,
        id: &str,
        all: bool,
        linked: bool,
    ) -> Result<Vec<String>> {
        let sc = self.source(sid).context("Open a Scene")?;
        let r = sc.layer(id).context("Choose a clip")?;
        r.editable()?;
        ensure!(
            matches!(&*r.kind, "video" | "scene") && audio::has_audio(self, r),
            "Choose a video or Scene with attached audio"
        );
        if r.kind == "scene" {
            ensure!(self.audible_source(&r.source, 0), "The Scene has no routed audio");
        }
        let count = self.asset(&r.asset).map_or(1, streams);
        let current = audio::stream(r);
        ensure!(count <= 256 && current < count, "Missing audio stream");
        let mut rows = vec![];
        let mut ids = vec![];
        let mut owner = String::new();
        for stream in 0..count {
            if !all && stream != current {
                continue;
            }
            let mut l = lib.create("audio", "Audio", r.length)?;
            l.name = separated_name(&r.name, self.asset(&r.asset), stream, all && count > 1);
            l.start = r.start;
            l.offset = r.offset;
            l.speed = r.speed;
            l.repeat = r.repeat;
            l.asset = r.asset.clone();
            if r.kind == "scene" {
                l.source.clone_from(&r.source);
            }
            if let Some(curve) = r.ramp() {
                l.put_ramp(curve)?;
            }
            for (k, p) in &mut l.props {
                if let Some(prev) = r.prop(k) {
                    p.track = prev.track.clone();
                    p.track.id = format!("{}.{k}", l.id);
                }
            }
            if stream == current {
                owner = l.id.clone();
            }
            l.meta_mut()["mix"] = settings(r).clone();
            let m = mix_mut(&mut l);
            m["stream"] = json!(stream);
            m["link"] = json!(if linked { id } else { "" });
            m["detached"] = json!(false);
            if stream != current {
                m["next"] = json!("");
                m["duration"] = json!(0);
                m["solo"] = json!(false);
                m["guide"] = json!(false);
            }
            ids.push(l.id.clone());
            rows.push(Arc::new(l));
        }
        let sc = self.source_mut(sid)?;
        for o in &mut sc.layers {
            if s(settings(o), "next") == id {
                o.editable()?;
                mix_mut(Arc::make_mut(o))["next"] = json!(owner);
            }
        }
        let m = mix_mut(sc.layer_mut(id)?);
        m["detached"] = json!(true);
        m["solo"] = json!(false);
        m["guide"] = json!(false);
        for k in ["duration", "fadeIn", "fadeOut"] {
            m[k] = json!(0);
        }
        m["next"] = json!("");
        let pos = sc
            .layers
            .iter()
            .position(|r| r.id == id)
            .context("Missing picture")?
            + 1;
        sc.layers.splice(pos..pos, rows);
        Ok(ids)
    }
    pub fn audible_source(&self, id: &str, depth: u8) -> bool {
        // A nested source can be placed hundreds of times. Visit each source
        // once, in shortest path order. Ignore cycles and excessively deep input.
        let Some(first) = self.source(id) else {
            return false;
        };
        let mut pending = std::collections::VecDeque::from([(first, depth)]);
        let mut seen = std::collections::HashSet::from([first.id.as_str()]);
        while let Some((sc, level)) = pending.pop_front() {
            if level >= 32 {
                continue;
            }
            for l in &sc.layers {
                if !audio::has_audio(self, l) {
                    continue;
                }
                if l.kind == "scene" || l.kind == "audio" && l.asset.is_empty() {
                    if let Some(nested) = self.source(&l.source)
                        && seen.insert(nested.id.as_str())
                    {
                        pending.push_back((nested, level + 1));
                    }
                } else {
                    return true;
                }
            }
        }
        false
    }
    pub fn sound_transition(&mut self, sid: &str, left: &str, right: &str, fade: Fade<'_>) -> Result<()> {
        let Fade {
            kind,
            ticks,
            align,
            overlap,
        } = fade;
        ensure!(
            !left.is_empty() || !right.is_empty(),
            "Choose a start, end or pair of audio clips"
        );
        ensure!(
            kind == "cut" || audio::CURVES.iter().any(|c| c.0 == kind) && ticks > 0 && ticks <= MAX_TICKS,
            "Choose a fade and duration"
        );
        ensure!((-1..=1).contains(&align), "Choose an alignment");
        let sc = self.source(sid).context("Scene missing")?;
        for id in [left, right].into_iter().filter(|s| !s.is_empty()) {
            let row = sc.layer(id).context("Unknown audio clip")?;
            row.editable()?;
            ensure!(audio::has_audio(self, row), "Choose a sound source");
        }
        let pair = !left.is_empty() && !right.is_empty();
        if pair {
            if kind == "cut" {
                ensure!(
                    sc.layer(left).is_some_and(|l| s(settings(l), "next") == right),
                    "There is no crossfade between these clips."
                );
            } else {
                let mut chain = right;
                for _ in 0..=sc.layers.len() {
                    ensure!(chain != left, "An audio transition cannot make a loop.");
                    chain = match sc.layer(chain).map(|l| s(settings(l), "next")) {
                        None | Some("") => break,
                        Some(key) => key,
                    };
                }
            }
        }
        if pair && kind != "cut" {
            let a = sc.layer(left).context("Choose an outgoing clip")?;
            let b = sc.layer(right).context("Choose an incoming clip")?;
            ensure!(
                a.id != b.id && a.start <= b.start && a.end() <= b.end() && a.end() >= b.start,
                "Choose two sounds which overlap or touch"
            );
            let off = a.end() - b.start;
            if overlap && ticks > off {
                ensure!(
                    b.kind == "audio" && s(settings(b), "link").is_empty() && ticks < a.length.min(b.length),
                    "Unlink incoming audio before moving it. Choose a fade shorter than both clips."
                );
                self.source_mut(sid)?.layer_mut(right)?.shift(off - ticks)?;
            }
        }
        let sc = self.source_mut(sid)?;
        for r in &mut sc.layers {
            let to = s(settings(r), "next");
            if to.is_empty() {
                continue;
            }
            if (!left.is_empty() && r.id == left || !right.is_empty() && to == right)
                && (!pair || kind != "cut" || r.id == left && to == right)
            {
                r.editable()?;
                let m = mix_mut(Arc::make_mut(r));
                m["next"] = json!("");
                m["duration"] = json!(0);
            }
        }
        for (id, incoming) in [(left, false), (right, true)] {
            if id.is_empty() {
                continue;
            }
            let r = sc.layer_mut(id)?;
            let len = if kind == "cut" || pair {
                0
            } else {
                ticks.min(r.length)
            };
            let m = mix_mut(r);
            m[if incoming { "fadeIn" } else { "fadeOut" }] = json!(len);
            m[if incoming { "inCurve" } else { "outCurve" }] =
                json!(if kind == "cut" { "power" } else { kind });
            if pair && kind != "cut" && !incoming {
                m["duration"] = json!(ticks);
                m["curve"] = json!(kind);
                m["next"] = json!(right);
                m["align"] = json!(align);
            }
        }
        Ok(())
    }
}

impl Source {
    pub fn has_solos(&self) -> bool {
        self.layers.iter().any(|l| l.audio() && b(settings(l), "solo"))
    }
    pub fn link(&mut self, id: &str, sounds: &[String], linked: bool) -> Result<()> {
        let row = self.layer(id).context("Unknown clip")?;
        row.editable()?;
        let mut items = sounds.to_vec();
        if !linked && row.kind == "audio" {
            items = vec![id.into()];
        } else {
            ensure!(matches!(&*row.kind, "scene" | "video"), "Choose one picture");
            if !linked && items.is_empty() {
                items = self
                    .layers
                    .iter()
                    .filter(|r| s(settings(r), "link") == id)
                    .map(|r| r.id.clone())
                    .collect();
            }
        }
        ensure!(!items.is_empty(), "Choose audio clips to link");
        for key in items {
            let l = self.layer_mut(&key)?;
            l.editable()?;
            ensure!(l.kind == "audio", "Select an audio clip");
            let prev = s(settings(l), "link");
            ensure!(
                !linked || prev.is_empty() || prev == id,
                "Unlink this sound first"
            );
            mix_mut(l)["link"] = json!(if linked { id } else { "" });
        }
        Ok(())
    }
    pub fn mix_flag(&mut self, id: &str, key: &str, on: bool) -> Result<()> {
        if !id.is_empty() {
            let l = self.layer(id).context("Choose a sound source")?;
            l.editable()?;
            ensure!(l.audio(), "Choose a sound source");
            ensure!(
                key != "guide" || !l.asset.is_empty(),
                "A music guide needs a file"
            );
        }
        match key {
            "solo" | "guide" => {
                for l in &mut self.layers {
                    if l.id == id || b(settings(l), key) && (id.is_empty() || key == "guide" && on) {
                        l.editable()?;
                        let flag = on && l.id == id;
                        mix_mut(Arc::make_mut(l))[key] = json!(flag);
                    }
                }
            }
            "restore" => {
                let row = self.layer_mut(id)?;
                ensure!(
                    matches!(row.kind.as_str(), "scene" | "video"),
                    "Select the original clip"
                );
                mix_mut(row)["detached"] = json!(false);
            }
            _ => bail!("Invalid mix flag"),
        }
        Ok(())
    }
}
impl Layer {
    pub fn ducked(&self) -> bool {
        self.prop("duckDb")
            .is_some_and(|p| p.track.initial != 0. || !p.track.keys.is_empty())
    }
    pub fn clear_ducking(&mut self) -> Result<()> {
        ensure!(self.audio() && self.ducked(), "Select audio with ducking");
        let track = &mut self.prop_mut("duckDb")?.track;
        ensure!(!track.locked, "Unlock ducking before clearing it");
        track.keys.clear();
        track.initial = 0.;
        Ok(())
    }
    fn clear_ramp(&mut self) {
        if let Some(m) = self.meta_mut().get_mut("movie").and_then(Value::as_object_mut) {
            m.remove("ramp");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clearing_project_solos_is_atomic_across_scenes() -> Result<()> {
        let mut project = Project::blank("Mix");
        let lib = Catalog::load()?;
        let mut pairs = Vec::new();
        for name in ["Verse", "Chorus"] {
            let scene = project.add_source(&lib, name, false, 120)?;
            let mut clip = lib.create("audio", name, 120)?;
            mix_mut(&mut clip)["solo"] = true.into();
            clip.locked = name == "Chorus";
            pairs.push((scene.clone(), clip.id.clone()));
            project.source_mut(&scene)?.insert(clip);
        }
        assert!(project.clear_solos().is_err());
        for (scene, clip) in pairs {
            let sc = project.source_mut(&scene)?;
            assert!(sc.has_solos());
            sc.layer_mut(&clip)?.locked = false;
        }
        project.clear_solos()?;
        assert!(!project.has_solos());
        Ok(())
    }
    #[test]
    fn clearing_ducking_honors_locks_and_keeps_the_mix() -> Result<()> {
        let mut clip = Catalog::load()?.create("audio", "Test audio", 80)?;
        clip.prop_mut("gainDb")?.track.initial = -6.;
        clip.prop_mut("trimDb")?.track.initial = 3.;
        let track = &mut clip.prop_mut("duckDb")?.track;
        track.initial = -3.;
        track.set(3, -10., true)?;
        track.locked = true;
        assert!(clip.clear_ducking().is_err());
        assert!(clip.ducked());
        clip.prop_mut("duckDb")?.track.locked = false;
        clip.locked = true;
        assert!(clip.clear_ducking().is_err());
        clip.locked = false;
        clip.clear_ducking()?;
        assert!(!clip.ducked());
        assert_eq!(clip.v("duckDb", 3, -1.), 0.);
        assert_eq!(clip.v("gainDb", 3, -1.), -6.);
        assert_eq!(clip.v("trimDb", 3, -1.), 3.);
        Ok(())
    }

    #[test]
    fn separate_recordings_keep_their_titles() {
        let asset = json!({"streams":[{"name":"Game"},{"name":"Voice"}]});
        assert_eq!(separated_name("Take", Some(&asset), 0, true), "Take · Game");
        assert_eq!(separated_name("Take", Some(&asset), 1, true), "Take · Voice");
        assert_eq!(separated_name("Take", Some(&asset), 1, false), "Take · Audio");
        assert_eq!(separated_name("Take", None, 2, true), "Take · Track 3");
        let name = separated_name(&"音".repeat(65), None, 0, false);
        assert_eq!(name.chars().count(), 60);
        assert!(name.ends_with('…'));
    }
}
