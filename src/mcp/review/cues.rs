// SPDX-License-Identifier: MPL-2.0
//! Collect animation cues in placement time. A trim, switch or camera cut
//! hidden by an ancestor should never appear in a review of the visible edit.
use super::*;
use std::collections::BTreeMap;
type Cue = (u8, &'static str);

/// A hard cut changes projected framing much more than neighbouring frames.
/// Adjacent keys are also common in baked animation, even on a steady pan.
fn camera_jump(camera: &Layer, t: i32) -> bool {
    let delta = |a: Lens, b: Lens| {
        let depth = a.target.distance(a.eye).min(b.target.distance(b.eye)).max(0.001);
        let fov = a.fov.min(b.fov).max(1.);
        let span = 2. * depth * (0.5 * fov.min(160.).to_radians()).tan();
        let pan = a.forward().dot(b.forward()).clamp(-1., 1.).acos().to_degrees() / fov;
        let roll = ((b.roll - a.roll + 180.).rem_euclid(360.) - 180.).abs() / 75.;
        pan.max((a.fov - b.fov).abs() / fov)
            .max(a.eye.distance(b.eye) / span)
            .max(roll)
    };
    let at = |offset| Lens::from_layer(camera, t.saturating_add(offset));
    let a = at(-1);
    let b = at(0);
    let jump = delta(a, b);
    jump >= 0.055 && jump > 3. * delta(at(-2), a).max(delta(b, at(1)))
}

pub(super) struct Sampling {
    pub mode: String,
    pub first: i32,
    pub last: i32,
    pub count: usize,
    pub next: i32,
    pub frames: Vec<i32>,
    events: BTreeMap<i32, Cue>,
    cuts: BTreeMap<i32, &'static str>,
    pub highlight: bool,
}
struct Window<'a> {
    source: &'a Source,
    origin: i32,
    first: i32,
    last: i32,
}
type Parents<'a> = Vec<(&'a Layer, i32)>;
struct Collector<'a> {
    project: &'a Project,
    old: Option<&'a Project>,
    mode: &'a str,
    events: BTreeMap<i32, Cue>,
    cuts: BTreeMap<i32, &'static str>,
    transitions: Vec<crate::timeline::Cut>,
    remaining: usize,
}
impl<'a> Collector<'a> {
    fn event(&mut self, t: i32, key: Cue) {
        self.events
            .entry(t)
            .and_modify(|v| {
                if key.0 > v.0 {
                    *v = key;
                }
            })
            .or_insert(key);
    }
    fn edge(&mut self, t: i32, key: Cue, clip: bool, shot: bool) {
        self.event(t, key);
        if self.mode == "layers" || clip || self.mode != "clips" && shot {
            self.cuts
                .entry(t)
                .and_modify(|name| {
                    if clip || key.1 == "transition" {
                        *name = key.1
                    }
                })
                .or_insert(key.1);
        }
    }
    fn visit(&mut self, w: Window<'a>, parents: &mut Parents<'a>) -> Result<()> {
        ensure!(
            parents.len() <= 32 && self.remaining > 0,
            "The review contains too many nested placements"
        );
        self.remaining -= 1;
        let Window {
            source,
            origin,
            first,
            last,
        } = w;
        if first > last {
            return Ok(());
        }
        let shown = |path: &Parents<'_>, t: i32| {
            path.iter()
                .all(|(layer, zero)| layer.visible(t.saturating_sub(*zero)))
        };
        let original = self.old.and_then(|p| p.source(&source.id));
        for l in &source.layers {
            let a = origin.saturating_add(l.start);
            let z = origin.saturating_add(l.end());
            if z <= first || a > last || l.kind == "audio" {
                continue;
            }
            let start = first.max(a);
            let end = last.min(z - 1);
            let is_clip = matches!(l.kind.as_str(), "video" | "scene");
            let shot = matches!(l.kind.as_str(), "camera" | "feed");
            let edge = if is_clip { (9, "clip") } else { (6, "trim") };
            if a > first && shown(parents, a) && l.visible(l.start) {
                self.edge(a, edge, is_clip, shot);
            }
            if z <= last && shown(parents, z - 1) && l.visible(l.end() - 1) {
                self.edge(z, edge, is_clip, shot);
            }
            if self.mode == "clips" {
                continue;
            }
            let previous = original.and_then(|old| old.layer(&l.id));
            for (name, p) in &l.props {
                let old = previous.and_then(|row| row.prop(name)).map(|v| &v.track);
                if old.is_some_and(|v| v.text != p.track.text) {
                    for at in [start + (end - start) / 2, start, end] {
                        if shown(parents, at) && l.visible(at.saturating_sub(origin)) {
                            self.event(at, (14, "draft text"));
                            break;
                        }
                    }
                }
                let gate = l.visibility() == name;
                let feed = l.kind == "feed" && name == "source";
                let pose = l.kind == "camera"
                    && matches!(
                        name.as_str(),
                        "x" | "y" | "z" | "aimX" | "aimY" | "aimZ" | "roll" | "bank" | "fov"
                    );
                let keys = &p.track.keys;
                let lo = keys.partition_point(|key| key.frame < start.saturating_sub(origin));
                for (i, k) in keys.iter().enumerate().skip(lo) {
                    let t = origin.saturating_add(k.frame);
                    if t > end {
                        break;
                    }
                    if !shown(parents, t) || !gate && !l.visible(k.frame) {
                        continue;
                    }
                    if t > start && i > 0 {
                        let prev = &keys[i - 1];
                        if prev.value != k.value {
                            if gate || feed {
                                self.edge(
                                    t,
                                    if gate { (7, "visibility") } else { (9, "camera") },
                                    false,
                                    shot,
                                );
                            } else if pose
                                && (prev.ease == "hold"
                                    || p.track.curve == "hold"
                                    || k.frame - prev.frame == 1)
                                && camera_jump(l, k.frame)
                            {
                                self.edge(t, (8, "camera"), false, true);
                            }
                        }
                    }
                    let changed = old.is_some_and(|v| {
                        v.keys
                            .binary_search_by_key(&k.frame, |z| z.frame)
                            .ok()
                            .is_none_or(|at| v.keys[at].value != k.value)
                    });
                    self.event(
                        t,
                        if changed {
                            (14, "draft key")
                        } else if pose {
                            (5, "camera key")
                        } else {
                            (3, "key")
                        },
                    );
                }
            }
            if l.kind == "scene"
                && let Some(nested) = self.project.source(&l.source)
            {
                let begin = a.saturating_sub(l.offset.round() as i32);
                parents.push((l, origin));
                self.visit(
                    Window {
                        source: nested,
                        origin: begin,
                        first: start.max(begin),
                        last: end.min(begin.saturating_add(nested.ticks - 1)),
                    },
                    parents,
                )?;
                parents.pop();
            }
        }
        for i in 0..self.transitions.len() {
            let c = &self.transitions[i];
            let into = source.layer(&c.incoming);
            let out = source.layer(&c.outgoing);
            let Some(owner) = into.or(out) else { continue };
            let clip = matches!(&*owner.kind, "scene" | "video");
            let joint = origin.saturating_add(into.map_or_else(|| owner.end(), |l| l.start));
            let a = origin.saturating_add(c.first);
            let b = origin.saturating_add(c.last);
            if joint > first && joint <= last && shown(parents, joint) {
                self.edge(joint, (10, "transition"), clip, true);
            }
            for (t, cue) in [
                (a, (7, "transition in")),
                (a + (b - a) / 2, (9, "transition")),
                (b, (7, "transition out")),
            ] {
                if (first..=last).contains(&t) && shown(parents, t) {
                    self.event(t, cue);
                }
            }
        }
        Ok(())
    }
}
impl Sampling {
    pub fn reason(&self, t: i32, i: usize) -> std::borrow::Cow<'_, str> {
        if self.mode == "cuts" {
            let before = i.is_multiple_of(2);
            let key = if before { t.saturating_add(1) } else { t };
            if let Some(name) = self.cuts.get(&key) {
                let side = if before { "before" } else { "at" };
                return format!("{side} {name}").into();
            }
        }
        std::borrow::Cow::Borrowed(if self.mode == "auto" {
            self.events.get(&t).map_or("overview", |v| v.1)
        } else {
            self.mode.as_str()
        })
    }
    pub fn new(
        p: &Project,
        old: Option<&Project>,
        sc: &Source,
        scope: &Scope,
        a: &Value,
        head: i32,
    ) -> Result<Self> {
        let first = int(a, "first", scope.first);
        let last = int(a, "last", scope.last);
        ensure!(
            first >= scope.first && last <= scope.last && last >= first,
            "Keep the range inside the Scene at {}–{}",
            scope.first,
            scope.last
        );
        let explicit = a.get("frames").is_some();
        let mode = match s(a, "mode") {
            "" => "auto",
            m => m,
        };
        let choice = s(a, "cutScope");
        let mut data = Collector {
            project: p,
            old,
            mode: choice,
            events: BTreeMap::new(),
            cuts: BTreeMap::new(),
            transitions: p.cuts(),
            remaining: 20000,
        };
        if !explicit && matches!(mode, "cuts" | "auto") {
            data.visit(
                Window {
                    source: sc,
                    origin: scope.origin,
                    first,
                    last,
                },
                &mut vec![],
            )?;
            for m in arr(&p.meta, "marks") {
                let t = int(m, "frame", -1);
                if crate::markers::on_timeline(scope, p, m) && (first..=last).contains(&t) {
                    data.event(t, (12, "pin"));
                }
            }
        }
        let Collector { cuts, events, .. } = data;
        let mut next = -1;
        let count = int(
            a,
            "count",
            match mode {
                "cuts" => 4,
                "motion" => 5,
                _ => 8,
            },
        )
        .clamp(1, 12) as usize;
        let mut frames = vec![];
        let highlight = mode == "auto" && !explicit && a.get("frame").is_none();
        if explicit {
            for tick in arr(a, "frames") {
                let t = tick
                    .as_i64()
                    .and_then(|x| i32::try_from(x).ok())
                    .context("Invalid review tick")?;
                if !frames.contains(&t) {
                    frames.push(t);
                }
            }
            ensure!(!frames.is_empty(), "Choose one or more ticks");
        } else if mode == "motion" {
            let step = int(a, "spacing", 2).clamp(1, 600);
            let mid = int(a, "frame", head.clamp(first, last));
            ensure!(
                (first..=last).contains(&mid),
                "Choose a frame inside this placement"
            );
            let lo =
                (mid - (count as i32 / 2) * step).clamp(first, (last - (count as i32 - 1) * step).max(first));
            frames = (0..count)
                .map(|i| lo + i as i32 * step)
                .take_while(|t| *t <= last)
                .collect();
        } else if let Some(t) = a.get("frame") {
            frames.push(serde_json::from_value(t.clone())?);
        } else if mode == "cuts" {
            let offset = int(a, "offset", 0).max(0) as usize;
            let many = count.min(6);
            ensure!(
                offset == 0 || offset < cuts.len(),
                "Cut offset exceeds the edit list"
            );
            for &v in cuts.keys().skip(offset).take(many) {
                frames.extend([v - 1, v]);
            }
            if offset + many < cuts.len() {
                next = (offset + many) as i32;
            }
        } else {
            let target = count.min((last - first + 1) as usize);
            let mut picked = BTreeSet::new();
            let distance = (last - first) as f64 / target.saturating_sub(1).max(1) as f64;
            for i in 0..target {
                let slot = first + (distance * i as f64).round() as i32;
                picked.insert(slot);
            }
            if mode == "auto" && target >= 3 {
                let mut candidates = events
                    .iter()
                    .filter(|(t, _)| **t != first && **t != last)
                    .map(|(t, (w, _))| (*w, *t))
                    .collect::<Vec<_>>();
                candidates.sort_by_key(|&(weight, t)| (std::cmp::Reverse(weight), t));
                let mut open = picked.clone();
                open.remove(&first);
                open.remove(&last);
                for (weight, t) in candidates {
                    if open.is_empty() {
                        break;
                    }
                    let Some(slot) = open.iter().min_by_key(|q| q.abs_diff(t)).copied() else {
                        break;
                    };
                    if weight < 11 && f64::from(t.abs_diff(slot)) > distance * 0.48 {
                        continue;
                    }
                    open.remove(&slot);
                    picked.remove(&slot);
                    picked.insert(t);
                }
            }
            frames.extend(picked);
        }
        ensure!(
            frames.len() <= 12 && frames.iter().all(|x| *x >= first && *x <= last),
            "Choose up to 12 ticks inside the requested range"
        );
        Ok(Self {
            frames,
            mode: mode.to_string(),
            first,
            last,
            count: cuts.len(),
            next,
            events,
            cuts,
            highlight,
        })
    }
}
