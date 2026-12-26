// SPDX-License-Identifier: MPL-2.0
//! Analyses take a bounded snapshot. Results can be polled without a write
//! lease, but applying one requires the identical project and placement.
use crate::{animation::Key, editor::Editor, model::*, scope};
use crate::{
    audio::{self, Mixer, Sound},
    rhythm::{self, BeatGrid, Detection, Spectrum},
};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{path::Path, sync::Arc};
use std::{
    sync::{
        Weak,
        atomic::{AtomicUsize, Ordering},
    },
    thread::JoinHandle,
};

struct Level {
    peak: f64,
    at: i32,
    delta: f64,
    regions: usize,
    keys: Vec<Key>,
}
enum Data {
    Level(Level),
    Beats(Detection),
}
struct Work {
    id: String,
    request: Value,
    binding: Weak<Project>,
    revision: u64,
    path: String,
    first: i32,
    last: i32,
    worker: Option<JoinHandle<Result<Data>>>,
    progress: Arc<AtomicUsize>,
    result: Option<Data>,
    error: String,
}
#[derive(Default)]
pub struct Analyzer {
    audio: Option<Work>,
    beat: Option<Work>,
}
impl Drop for Work {
    fn drop(&mut self) {
        self.progress.store(usize::MAX, Ordering::Relaxed);
    }
}
fn range(q: &scope::Scope, a: &Value) -> Result<(i32, i32)> {
    let first = int(a, "first", q.first);
    let last = int(a, "last", q.last);
    ensure!(
        first >= q.first && first <= last && last <= q.last,
        "Choose times inside the current placement"
    );
    Ok((first, last))
}
fn measure(
    p: &Project,
    root: &Path,
    q: &scope::Scope,
    span: (i32, i32),
    a: &Value,
    progress: &AtomicUsize,
) -> Result<Data> {
    let (first, last) = span;
    let beats = s(a, "op") == "list_beats";
    let duck = s(a, "action") == "duck";
    let isolated = s(a, if duck { "source" } else { "group" });
    let mut route = vec![];
    if !isolated.is_empty() {
        route = q.layers.clone();
        route.push(isolated.into());
    }
    let mut mix = Mixer::default();
    let mut position = first;
    let length = last - first + 1;
    let mut spectrum = beats.then(Spectrum::default);
    let mut peak = 0f64;
    let mut at = first;
    let mut rms = Vec::new();
    while position <= last {
        ensure!(progress.load(Ordering::Relaxed) != usize::MAX, "Scan cancelled");
        let mut job = Sound::new(p, root, &q.clock, position, (last + 1 - position).min(120));
        job.route = &route;
        let frames = mix.mix(&job)?;
        if let Some(spec) = spectrum.as_mut() {
            spec.append(&frames);
        } else {
            for (index, frame) in frames.as_chunks::<{ audio::TICK }>().0.iter().enumerate() {
                let mut sum = [0f64; 2];
                for pair in frame {
                    for c in 0..2 {
                        let v = f64::from(pair[c]);
                        sum[c] += v * v;
                        if v.abs() > peak {
                            peak = v.abs();
                            at = position + index as i32;
                        }
                    }
                }
                if duck {
                    rms.push(sum[0].max(sum[1]) / audio::TICK as f64);
                }
            }
        }
        position += job.length;
        progress.fetch_max(((position - first) * 90 / length) as usize, Ordering::Relaxed);
    }
    if let Some(spec) = spectrum {
        return Ok(Data::Beats(spec.finish(first, length)?));
    }
    ensure!(
        peak > 1e-6,
        "No audible signal. Check the clip range, mute and solo settings."
    );
    let peak = 20. * peak.log10();
    let (regions, keys) = if duck {
        rhythm::envelope(
            &rms,
            q.local(first),
            n(a, "thresholdDb", -36.),
            n(a, "depthDb", 12.),
            int(a, "attack", 9),
            int(a, "release", 24),
        )?
    } else {
        (0, vec![])
    };
    Ok(Data::Level(Level {
        peak,
        at,
        delta: n(a, "targetDb", -1.) - peak,
        regions,
        keys,
    }))
}
fn page(mut reply: Value, frames: &[i32], a: &Value) -> Value {
    let first = int(a, "offset", 0).max(0) as usize;
    let count = int(a, "limit", 128).clamp(1, 512) as usize;
    reply["count"] = json!(frames.len());
    reply["frames"] = json!(frames.iter().skip(first).take(count).collect::<Vec<_>>());
    reply["next"] = json!(if first + count < frames.len() {
        (first + count) as i64
    } else {
        -1
    });
    reply
}
fn fits(l: &Layer, delta: f64) -> bool {
    l.prop("trimDb").is_some_and(|c| {
        std::iter::once(c.track.initial)
            .chain(c.track.keys.iter().map(|k| k.value))
            .all(|v| (c.min..=c.max).contains(&(v + delta)))
    })
}
impl Work {
    fn check(&mut self, e: &Editor, q: &scope::Scope, key: &str) -> Result<()> {
        ensure!(
            self.id == key
                && self.path == q.path
                && e.revision == self.revision
                && Weak::ptr_eq(&self.binding, &Arc::downgrade(&e.project)),
            "The Scene changed. Run the scan again."
        );
        if self.worker.as_ref().is_some_and(JoinHandle::is_finished)
            && let Some(worker) = self.worker.take()
        {
            match worker.join() {
                Ok(Ok(v)) => self.result = Some(v),
                Ok(Err(err)) => self.error = format!("{err:#}"),
                Err(_) => self.error = "Analysis worker stopped".into(),
            }
        }
        ensure!(self.error.is_empty(), "{}", self.error);
        Ok(())
    }
    fn reply(&self, e: &Editor, q: &scope::Scope, a: &Value) -> Result<Value> {
        let Some(data) = &self.result else {
            return Ok(
                json!({"state":"analyzing","reviewId":self.id,"progress":self.progress.load(Ordering::Relaxed)}),
            );
        };
        match data {
            Data::Beats(d) => Ok(page(
                json!({"state":"done","scene":q.source,"first":self.first,"last":self.last,"ticksPerSecond":60,
                "reviewId":self.id,"bpm":d.bpm,"origin":d.origin,"alignment":d.alignment}),
                &d.hits,
                a,
            )),
            Data::Level(level) => {
                let id = s(&self.request, "group");
                let l = e
                    .scene()?
                    .layer(id)
                    .context("Choose an audio layer in the current Scene")?;
                let is_duck = !level.keys.is_empty();
                let channel = format!("{id}.{}", if is_duck { "duckDb" } else { "trimDb" });
                Ok(
                    json!({"state":"done","reviewId":self.id,"scene":q.source,"first":self.first,"last":self.last,
                    "group":id,"source":s(&self.request,"source"),"channel":channel,"peakDb":level.peak,"peakFrame":level.at,
                    "action":if is_duck{"duck"}else{"peak"},"targetDb":(!is_duck).then(||n(&self.request,"targetDb",-1.)),
                    "deltaDb":(!is_duck).then_some(level.delta),"inRange":is_duck||fits(l,level.delta),
                    "replacesDucking":is_duck&&l.ducked(),"regions":level.regions,"keyCount":level.keys.len(),
                    "keys":level.keys.iter().take(8).map(|k|json!({"frame":k.frame+q.origin,"value":k.value})).collect::<Vec<_>>() }),
                )
            }
        }
    }
}
impl Analyzer {
    pub fn scan(&mut self, e: &Editor, a: &Value) -> Result<Value> {
        let q = scope::Scope::current(e)?;
        let sc = e.scene()?;
        let beats = s(a, "op") == "list_beats";
        let key = s(a, "reviewId");
        let slot = if beats { &mut self.beat } else { &mut self.audio };
        if key.is_empty() {
            let (mut first, mut last) = range(&q, a)?;
            if beats && s(a, "action") != "detect" {
                let grid = sc.beats();
                let frames = grid
                    .ticks
                    .iter()
                    .map(|v| *v + q.origin)
                    .filter(|v| *v >= first && *v <= last)
                    .collect::<Vec<_>>();
                return Ok(page(
                    json!({"state":"done","scene":sc.id,"first":first,"last":last,"ticksPerSecond":60,"bpm":grid.bpm,"origin":grid.anchor+q.origin}),
                    &frames,
                    a,
                ));
            }
            ensure!(
                slot.as_ref()
                    .is_none_or(|w| w.worker.as_ref().is_none_or(JoinHandle::is_finished)),
                "A scan is already running"
            );
            let id = s(a, "group");
            if !beats || !id.is_empty() {
                let l = sc
                    .layer(id)
                    .context("Choose an audio layer in the current Scene")?;
                ensure!(
                    audio::has_audio(&e.project, l),
                    "Choose a sound, video or Scene mix"
                );
                if !beats {
                    first = first.max(q.origin + l.start);
                    last = last.min(q.origin + l.end() - 1);
                    if s(a, "action") == "duck" {
                        let trigger = sc
                            .layer(s(a, "source"))
                            .context("Choose an audio layer in the current Scene")?;
                        ensure!(
                            trigger.id != l.id && audio::has_audio(&e.project, trigger),
                            "Choose a separate trigger track"
                        );
                    }
                }
            }
            ensure!(
                first <= last && last - first < 72000 && (!beats || last - first >= 119),
                "Choose up to twenty minutes. Beat detection needs at least two seconds."
            );
            let progress = Arc::new(AtomicUsize::new(0));
            let state = progress.clone();
            let root = e.root.clone();
            let project = e.project.clone();
            let view = q.clone();
            let opts = a.clone();
            let worker = std::thread::Builder::new()
                .name("Sound analysis".into())
                .spawn(move || measure(&project, &root, &view, (first, last), &opts, &state))?;
            *slot = Some(Work {
                id: uuid::Uuid::new_v4().simple().to_string(),
                binding: Arc::downgrade(&e.project),
                revision: e.revision,
                path: q.path.clone(),
                first,
                last,
                worker: Some(worker),
                progress,
                result: None,
                error: String::new(),
                request: a.clone(),
            });
        }
        let w = slot.as_mut().context("Run the analysis first")?;
        if !key.is_empty() {
            w.check(e, &q, key)?;
        }
        w.reply(e, &q, a)
    }
    pub fn level(&mut self, e: &mut Editor, a: &Value) -> Result<Value> {
        let w = self.audio.as_mut().context("Analyze this sound first")?;
        w.check(e, &scope::Scope::current(e)?, s(a, "reviewId"))?;
        let Some(Data::Level(level)) = &w.result else {
            bail!("Wait for the scan to finish")
        };
        let id = s(&w.request, "group");
        ensure!(s(a, "group") == id, "Choose the analyzed clip");
        e.edit("Apply measured audio level", |p, f, _| {
            let l = p.source_mut(&f.source)?.layer_mut(id)?;
            if level.keys.is_empty() {
                ensure!(fits(l, level.delta), "Trim would fall outside its range");
                let t = &mut l.prop_mut("trimDb")?.track;
                ensure!(!t.locked, "Unlock level trim");
                t.initial += level.delta;
                for k in &mut t.keys {
                    k.value += level.delta;
                }
            } else {
                ensure!(
                    !l.ducked() || b(a, "enabled"),
                    "This would replace existing ducking keys"
                );
                let t = &mut l.prop_mut("duckDb")?.track;
                ensure!(!t.locked, "Unlock ducking");
                t.initial = 0.;
                t.curve = "linear".into();
                t.keys = level.keys.clone();
            }
            Ok(json!({"group":id,"keyCount":level.keys.len()}))
        })
    }
    pub fn markers(&mut self, e: &mut Editor, a: &Value) -> Result<Value> {
        let q = scope::Scope::current(e)?;
        let action = s(a, "action");
        let id = s(a, "group");
        let frame = int(a, "frame", e.focus.time + q.origin);
        let local = q.local(frame);
        let (mut first, mut last) = range(&q, a)?;
        ensure!(
            (q.first..=q.last).contains(&frame),
            "Choose a frame in the current view"
        );
        if matches!(action, "hits" | "estimate") {
            self.beat
                .as_mut()
                .context("Detect beats first")?
                .check(e, &q, s(a, "reviewId"))?;
        }
        e.edit("Beat markers", |p, f, _| {
            let sc = p.source_mut(&f.source)?;
            let mut g = sc.beats();
            let data = match action {
                "add" | "remove" => {
                    first = frame;
                    last = frame;
                    if action == "add" { vec![local] } else { vec![] }
                }
                "clear" => vec![],
                "grid" => {
                    g.bpm = n(a, "bpm", g.bpm);
                    g.anchor = local;
                    BeatGrid::even(q.local(first), q.local(last), g.bpm, local)?
                }
                "set" => arr(a, "frames")
                    .iter()
                    .map(|v| {
                        v.as_i64()
                            .and_then(|x| i32::try_from(x).ok())
                            .map(|v| q.local(v))
                            .context("Use integer frame numbers")
                    })
                    .collect::<Result<Vec<_>>>()?,
                "align" | "bake" => {
                    sc.animate_beats(id, (action == "align").then_some(local))?;
                    return Ok(json!({"group":id}));
                }
                "hits" | "estimate" => {
                    let w = self.beat.as_ref().context("Detect the beats first")?;
                    ensure!(
                        w.id == s(a, "reviewId") && w.path == q.path,
                        "Choose the current beat scan"
                    );
                    let Some(Data::Beats(d)) = &w.result else {
                        bail!("Wait for detection to finish")
                    };
                    first = w.first;
                    last = w.last;
                    g.bpm = d.bpm;
                    g.anchor = q.local(d.origin);
                    if action == "hits" {
                        d.hits.iter().map(|v| q.local(*v)).collect()
                    } else {
                        BeatGrid::even(q.local(first), q.local(last), g.bpm, g.anchor)?
                    }
                }
                _ => bail!("Unknown marker command"),
            };
            g.replace(q.local(first), q.local(last), data)?;
            let count = g.ticks.len();
            sc.put_beats(g)?;
            Ok(json!({"group":sc.id,"scene":sc.id,"count":count}))
        })
    }
}
