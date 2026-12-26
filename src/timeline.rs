// SPDX-License-Identifier: MPL-2.0
//! Non-destructive clip editing. Scene ticks run at 60 Hz. Clip intervals are
//! half-open. Cut.first and Cut.last are the first and last visible frames.
mod timing;
use crate::{animation::*, model::*};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    sync::Arc,
};
pub use timing::{ClipDrag, PlayheadEdits, SequenceEdit, Snap, TimingEdit};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Cut {
    pub outgoing: String,
    pub incoming: String,
    pub kind: String,
    pub first: i32,
    pub last: i32,
    pub align: i32,
    pub smooth: bool,
    pub asset_id: String,
    pub settings: Vec<Value>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}
impl Default for Cut {
    fn default() -> Self {
        Self {
            outgoing: String::new(),
            incoming: String::new(),
            kind: "mix".into(),
            first: 0,
            last: 29,
            align: 0,
            smooth: true,
            asset_id: String::new(),
            settings: vec![],
            extra: Default::default(),
        }
    }
}
impl Cut {
    pub fn empty() -> Self {
        Self {
            kind: String::new(),
            last: 0,
            ..Self::default()
        }
    }
    pub fn ticks(&self) -> i32 {
        self.last.saturating_sub(self.first).saturating_add(1)
    }
    pub fn progress(&self, t: i32) -> f32 {
        let p = (t.saturating_sub(self.first) as f32 / self.ticks().saturating_sub(1).max(1) as f32)
            .clamp(0., 1.);
        if self.smooth { p * p * (3. - 2. * p) } else { p }
    }
    pub fn includes(&self, id: &str) -> bool {
        !id.is_empty() && (self.outgoing == id || self.incoming == id)
    }
    pub fn overlaps(&self, old: &Self) -> bool {
        (!self.outgoing.is_empty() && self.outgoing == old.outgoing)
            || (!self.incoming.is_empty() && self.incoming == old.incoming)
    }
    pub fn anchor(&mut self, scene: &Source, duration: i32) -> Result<()> {
        let a = scene.layer(&self.outgoing);
        let b = scene.layer(&self.incoming);
        ensure!(a.is_some() || b.is_some(), "Select a layer to transition");
        ensure!(
            (self.incoming.is_empty() || b.is_some()) && (self.outgoing.is_empty() || a.is_some()),
            "Both layers must be in the same Scene"
        );
        ensure!(
            a.is_none_or(Layer::canvas) && b.is_none_or(Layer::canvas),
            "Use a canvas layer or a camera output"
        );
        let (joint, lead, lo, hi) = match (a, b) {
            (Some(x), Some(y)) => {
                ensure!(
                    x.start < y.start && x.end() < y.end() && x.end() >= y.start,
                    "The end of the first clip must touch or overlap the next clip"
                );
                (
                    (y.start + x.end()) / 2,
                    match self.align {
                        -1 => duration,
                        1 => 0,
                        _ => duration / 2,
                    },
                    x.start,
                    y.end(),
                )
            }
            (Some(x), _) => (x.end(), duration, x.start, x.end()),
            (_, Some(y)) => (y.start, 0, y.start, y.end()),
            _ => bail!("Missing layer"),
        };
        ensure!(
            (2..=3600).contains(&duration) && (-1..=1).contains(&self.align),
            "Invalid transition length or alignment"
        );
        self.first = joint - lead;
        self.last = self.first + duration - 1;
        ensure!(
            self.first >= lo && self.last < hi,
            "Not enough room for this transition"
        );
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct KeyRef {
    pub layer: String,
    pub property: String,
    pub time: i32,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Edge {
    Left,
    Right,
}
impl Layer {
    pub fn editable(&self) -> Result<()> {
        ensure!(!self.locked, "{} is locked", self.name);
        ensure!(self.kind != "output", "Scene Output cannot be moved or removed");
        Ok(())
    }
    pub fn shift(&mut self, delta: i32) -> Result<()> {
        self.editable()?;
        let start = self.start.checked_add(delta).context("Invalid start")?;
        ensure!(
            start.unsigned_abs() <= MAX_TICKS as u32 && start + self.length > 0,
            "A clip needs at least one visible frame"
        );
        for c in self.props.values_mut() {
            for k in &mut c.track.keys {
                k.frame = k.frame.checked_add(delta).context("Invalid key time")?;
            }
        }
        self.start = start;
        Ok(())
    }
    pub fn trim(&mut self, edge: Edge, at: i32) -> Result<()> {
        self.editable()?;
        ensure!(at.unsigned_abs() <= MAX_TICKS as u32, "Outside timeline");
        let (lo, hi) = match edge {
            Edge::Left => (at, self.end()),
            Edge::Right => (self.start, at),
        };
        ensure!(
            hi > lo && hi > 0 && hi - lo <= MAX_TICKS,
            "Keep at least one frame"
        );
        if matches!(self.kind.as_str(), "audio" | "video" | "scene" | "set") {
            let data = self.layer_time(lo);
            if !self.repeat && self.kind != "set" {
                ensure!(data >= -0.0001, "No more media before this point")
            }
            if let Some(mut curve) = self.ramp() {
                curve.phase += f64::from(lo - self.start);
                self.put_ramp(curve)?;
            }
            self.offset = data;
        }
        self.start = lo;
        self.length = hi - lo;
        Ok(())
    }
    pub fn split(&mut self, at: i32) -> Result<Layer> {
        ensure!(
            self.start < at && at < self.end(),
            "Place the playhead inside the clip"
        );
        let mut tail = self.clone();
        tail.set_id(&uid("obj"));
        tail.trim(Edge::Left, at)?;
        self.trim(Edge::Right, at)?;
        if self.audio() {
            if let Some(m) = self.meta_mut().get_mut("mix").filter(|v| v.is_object()) {
                m["fadeOut"] = json!(0);
                m["next"] = json!("");
                m["duration"] = json!(0);
            }
            if let Some(m) = tail.meta_mut().get_mut("mix").filter(|v| v.is_object()) {
                m["fadeIn"] = json!(0);
            }
        }
        Ok(tail)
    }
}
impl Source {
    pub fn split(&mut self, ids: &[String], at: i32) -> Result<BTreeMap<String, String>> {
        self.bind_order();
        let mut tails = BTreeMap::new();
        let mut result = vec![];
        for row in &self.layers {
            if !ids.contains(&row.id) || row.start >= at || row.end() <= at || !row.has_clip() {
                result.push(row.clone());
                continue;
            }
            let mut l = row.as_ref().clone();
            let tail = l.split(at)?;
            tails.insert(row.id.clone(), tail.id.clone());
            result.push(Arc::new(tail));
            result.push(Arc::new(l));
        }
        ensure!(!tails.is_empty(), "The playhead is outside the selected clips");
        let mut extra = vec![];
        for layer in &result {
            if layer.effect()
                && let Some(tail) = tails.get(self.effect_owner(layer, at))
            {
                let mut cloned = layer.as_ref().clone();
                cloned.set_id(&uid("fx"));
                cloned.owner = tail.clone();
                extra.push(Arc::new(cloned));
            }
        }
        result.extend(extra);
        self.layers = result;
        self.split_routes(&tails, at)?;
        for folder in &mut self.folders {
            for (k, v) in &tails {
                if let Some(i) = folder.members.iter().position(|x| x == k) {
                    folder.members.insert(i, v.clone())
                }
            }
        }
        Ok(tails)
    }
    pub fn remove_layers(&mut self, ids: &[String]) -> Result<()> {
        let mut drop = self.related(ids, true)?.into_iter().collect::<BTreeSet<_>>();
        let explicit = ids.iter().cloned().collect::<BTreeSet<_>>();
        self.check_removal_routes(&explicit)?;
        for id in &drop {
            self.layer(id).context("Layer missing")?.editable()?;
        }
        for x in &self.layers {
            if x.effect() && drop.contains(self.effect_owner(x, 0))
                || x.kind == "feed" && drop.contains(&x.source)
            {
                drop.insert(x.id.clone());
            }
        }
        for r in &self.layers {
            if drop.contains(&r.id) {
                r.editable()?;
            }
        }
        self.layers.retain(|r| !drop.contains(&r.id));
        self.compact_routes()?;
        for r in &mut self.layers {
            if drop.contains(s(crate::audio::settings(r), "next")) {
                let mix = crate::audio::mix_mut(Arc::make_mut(r));
                mix["next"] = json!("");
                mix["duration"] = json!(0);
            }
        }
        for g in &mut self.folders {
            g.members.retain(|id| !drop.contains(id))
        }
        self.folders.retain(|g| !g.members.is_empty());
        Ok(())
    }
    pub fn group(&mut self, ids: &[String], name: &str) -> Result<String> {
        ensure!(
            valid_name(name) && !ids.is_empty(),
            "Select layers and name the folder"
        );
        let mut members = vec![];
        for row in &self.layers {
            if ids.contains(&row.id) {
                ensure!(row.kind != "output", "Scene Output stays outside folders");
                members.push(row.id.clone());
            }
        }
        ensure!(members.len() == ids.len(), "Invalid group members");
        self.ungroup(ids);
        let id = uid("folder");
        for k in ids {
            self.layer_mut(k)?.folder = id.clone();
        }
        self.folders.push(Folder {
            id: id.clone(),
            name: name.into(),
            members,
            extra: Default::default(),
        });
        Ok(id)
    }
    pub fn ungroup(&mut self, ids: &[String]) {
        for g in &mut self.folders {
            g.members.retain(|id| !ids.contains(id));
        }
        self.folders.retain(|g| !g.members.is_empty());
        for r in &mut self.layers {
            if ids.contains(&r.id) {
                Arc::make_mut(r).folder.clear();
            }
        }
    }
    pub fn reorder(&mut self, ids: &[String], before: Option<&str>) -> Result<()> {
        let list = self
            .layers
            .iter()
            .filter(|x| ids.contains(&x.id))
            .cloned()
            .collect::<Vec<_>>();
        ensure!(
            list.len() == ids.len() && list.iter().all(|x| x.kind != "output" && !x.locked),
            "Choose unlocked layers"
        );
        if before.is_some_and(|id| ids.iter().any(|x| x == id)) {
            return Ok(());
        }
        self.layers.retain(|x| !ids.contains(&x.id));
        let pos = before
            .and_then(|id| self.layers.iter().position(|x| x.id == id))
            .unwrap_or(self.layers.len())
            .max(usize::from(
                self.layers.first().is_some_and(|r| r.kind == "output"),
            ));
        self.layers.splice(pos..pos, list);
        let ranks = self
            .layers
            .iter()
            .enumerate()
            .map(|(i, x)| (&x.id, i))
            .collect::<BTreeMap<_, _>>();
        for folder in &mut self.folders {
            folder
                .members
                .sort_by_key(|id| ranks.get(id).copied().unwrap_or(usize::MAX));
        }
        Ok(())
    }
    pub fn timed_end(&self) -> Option<(i32, String)> {
        let fixed = |l: &Layer| {
            !l.effect()
                && l.kind != "output"
                && (l.start != 0
                    || l.length != self.ticks
                    || matches!(l.kind.as_str(), "audio" | "video" | "scene"))
        };
        let mut result = None;
        for layer in &self.layers {
            let clipped = fixed(layer);
            if !clipped && layer.effect() && self.layer(&layer.owner).is_some_and(fixed) {
                continue;
            }
            let end = if clipped {
                layer.end()
            } else {
                let last = layer
                    .props
                    .values()
                    .filter_map(|p| p.track.keys.last().map(|k| k.frame.saturating_add(1)))
                    .max();
                let Some(end) = last else { continue };
                end
            };
            if end > 0 && result.as_ref().is_none_or(|(n, _)| end > *n) {
                result = Some((
                    end,
                    if clipped {
                        layer.name.clone()
                    } else {
                        format!("Last key · {}", layer.name)
                    },
                ));
            }
        }
        result
    }
    pub fn fit_duration(&self) -> Option<i32> {
        self.timed_end().map(|x| x.0)
    }
    pub fn shift_keys(&mut self, keys: &BTreeSet<KeyRef>, delta: i32, copy: bool) -> Result<()> {
        let end = self.ticks;
        // Index once when a summary diamond selects keys across many properties.
        let mut tracks = BTreeMap::new();
        for k in keys {
            tracks
                .entry((&k.layer, &k.property))
                .or_insert_with(HashSet::new)
                .insert(k.time);
        }
        for ((id, channel), frames) in tracks {
            let track = &mut self.layer_mut(id)?.prop_mut(channel)?.track;
            ensure!(!track.locked, "Keyframes are locked");
            let mut moving = track
                .keys
                .iter()
                .filter(|x| frames.contains(&x.frame))
                .cloned()
                .collect::<Vec<_>>();
            ensure!(moving.len() == frames.len(), "The selected keys no longer exist");
            if !copy {
                track.keys.retain(|x| !frames.contains(&x.frame));
            }
            for k in &mut moving {
                k.frame = k.frame.checked_add(delta).context("Invalid key time")?;
                ensure!(
                    k.frame >= 0 && k.frame < end,
                    "Keys must stay inside the timeline"
                );
                ensure!(!track.key(k.frame), "A key already exists at this time");
                track.put(k.clone())?;
            }
        }
        Ok(())
    }
}
impl Project {
    pub fn cuts(&self) -> Vec<Cut> {
        arr(&self.seq, "layerCuts")
            .iter()
            .filter_map(|v| serde_json::from_value(v.clone()).ok())
            .collect()
    }
    pub fn set_cuts(&mut self, rows: &[Cut]) {
        Arc::make_mut(&mut self.seq)["layerCuts"] = json!(rows);
    }
    pub fn add_transition(&mut self, sid: &str, mut cut: Cut, length: i32) -> Result<Cut> {
        cut.anchor(self.source(sid).context("Scene missing")?, length)?;
        let mut cuts = self.cuts();
        cuts.retain(|x| !cut.overlaps(x));
        ensure!(
            !cuts.iter().any(|x| x.first <= cut.last
                && x.last >= cut.first
                && (x.includes(&cut.outgoing) || x.includes(&cut.incoming))),
            "Another transition uses this part of the layer"
        );
        cuts.push(cut.clone());
        self.set_cuts(&cuts);
        Ok(cut)
    }
    pub fn resync_cuts(&mut self) {
        let mut cuts = self.cuts();
        if cuts.is_empty() {
            return;
        }
        cuts.retain_mut(|cut| {
            let Some((sc, _)) = self.find(if cut.incoming.is_empty() {
                &cut.outgoing
            } else {
                &cut.incoming
            }) else {
                return false;
            };
            cut.anchor(sc, cut.ticks()).is_ok()
        });
        self.set_cuts(&cuts);
    }
    pub fn split(&mut self, sid: &str, ids: &[String], at: i32) -> Result<Vec<String>> {
        let sc = self.source_mut(sid)?;
        let related = sc.related(ids, false)?;
        let mut tails = sc.split(&related, at)?;
        for row in &mut sc.layers {
            if tails.values().any(|id| *id == row.id) {
                let link = s(crate::audio::settings(row), "link").to_string();
                if !link.is_empty() || b(crate::audio::settings(row), "guide") {
                    let m = crate::audio::mix_mut(Arc::make_mut(row));
                    m["guide"] = json!(false);
                    if !link.is_empty() {
                        m["link"] = json!(tails.get(&link).cloned().unwrap_or_default());
                    }
                }
            }
        }
        let mut cuts = self.cuts();
        for cut in &mut cuts {
            if let Some(id) = tails.get(&cut.outgoing) {
                cut.outgoing = id.clone()
            }
        }
        self.set_cuts(&cuts);
        self.resync_cuts();
        let mut selected: Vec<_> = ids.iter().filter_map(|id| tails.remove(id)).collect();
        selected.extend(tails.into_values());
        Ok(selected)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn split_keeps_media_and_keys() -> Result<()> {
        let c = Catalog::load()?;
        let mut p = Project::blank("Test");
        let scene = p.add_source(&c, "Main", false, 300)?;
        let mut v = c.create("video", "", 300)?;
        let id = v.id.clone();
        v.offset = 23.;
        v.speed = 1.5;
        v.prop_mut("x")?.track.put(Key::new(50, 1.))?;
        let expected = v.layer_time(120);
        p.source_mut(&scene)?.insert(v);
        let tail = p
            .split(&scene, std::slice::from_ref(&id), 80)?
            .pop()
            .context("tail")?;
        let row = p.find(&tail).context("Tail not found")?.1;
        assert_eq!(row.layer_time(120), expected);
        assert_eq!(row.v("x", 120, 0.), 1.);
        let cut = p.add_transition(
            &scene,
            Cut {
                outgoing: id,
                incoming: tail,
                ..Cut::default()
            },
            30,
        )?;
        assert_eq!((cut.first, cut.last), (65, 94));
        Ok(())
    }
}
