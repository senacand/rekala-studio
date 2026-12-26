// SPDX-License-Identifier: MPL-2.0
//! Camera and FX pickers use compact integer channels on disk. Never
//! remove a slot without rebinding the values that use the surviving IDs.
use crate::model::*;
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

struct Slots {
    names: Vec<String>,
    map: Vec<Option<usize>>,
}
impl Slots {
    fn live(scene: &Source, k: &str, members: &BTreeSet<&str>) -> Self {
        let mut names = Vec::new();
        let mut indexes = BTreeMap::new();
        let mut map = Vec::new();
        for slot in arr(&scene.meta, k) {
            let name = slot.as_str().unwrap_or_default();
            if !members.contains(name) {
                map.push(None);
                continue;
            }
            let index = *indexes.entry(name).or_insert_with(|| {
                names.push(name.to_owned());
                names.len() - 1
            });
            map.push(Some(index));
        }
        Self { names, map }
    }
    fn changed(&self) -> bool {
        self.map.iter().enumerate().any(|(i, x)| Some(i) != *x)
    }
    fn reassign(&self, l: &mut Arc<Layer>, field: &str) -> Result<()> {
        let Some(c) = l.prop(field) else { return Ok(()) };
        let direct = match field {
            "scope" => &*l.owner,
            "source" => &*l.source,
            _ => "",
        };
        let fallback = self.names.iter().position(|k| k == direct);
        let resolve = |value: f64| -> Option<f64> {
            self.map
                .get(value.round() as usize)
                .copied()
                .flatten()
                .map(|n| n as f64)
                .or_else(|| (field == "inCamera").then_some(0.))
        };
        let track = &c.track;
        let initial = fallback
            .map(|x| x as f64)
            .or_else(|| resolve(track.initial))
            .or_else(|| track.keys.first().and_then(|x| resolve(x.value)));
        let initial = initial.with_context(|| format!("Reassign {} before removing its source", l.name))?;
        let mut changed = initial != track.initial;
        for key in &track.keys {
            let slot = resolve(key.value).with_context(|| {
                format!(
                    "Reassign {} at tick {} before removing its source",
                    l.name, key.frame
                )
            })?;
            changed |= slot != key.value;
        }
        if !changed {
            return Ok(());
        }
        let ctrl = Arc::make_mut(l)
            .props
            .get_mut(field)
            .context("Missing routing channel")?;
        ctrl.track.initial = initial;
        for key in &mut ctrl.track.keys {
            key.value = resolve(key.value).context("The route was removed")?;
        }
        ctrl.max = ctrl.max.max(self.names.len().saturating_sub(1) as f64);
        Ok(())
    }
}

// Direct links are stable across layer reordering. Keyframes store indices in
// the Scene's slot tables. Keep both representations in agreement at edit time.
impl Source {
    pub fn destinations<'a>(&'a self, l: &Layer, key: &str) -> Option<Vec<(usize, &'a str)>> {
        let table = match (key, l.kind.as_str()) {
            ("source", "feed") | ("inCamera", _) => "feeds",
            ("scope", "effect") => "targets",
            ("fxRegion", "effect") => {
                return Some(vec![(0, "Whole image"), (1, "Subject"), (2, "Background")]);
            }
            _ => return None,
        };
        let result = arr(&self.meta, table)
            .iter()
            .enumerate()
            .filter_map(|(slot, v)| {
                if slot == 0 && key == "inCamera" {
                    return Some((0, "Canvas"));
                }
                let obj = self.layer(v.as_str()?)?;
                let valid = if key == "scope" {
                    obj.receives_fx()
                } else {
                    obj.kind == "camera"
                };
                valid.then_some((slot, obj.name.as_str()))
            })
            .collect::<Vec<_>>();
        (!result.is_empty()).then_some(result)
    }
    pub(crate) fn initialize_links(&mut self) {
        if !self
            .layers
            .iter()
            .any(|l| l.kind == "feed" || l.effect() || l.prop("inCamera").is_some())
        {
            return;
        }
        self.bind_order();
        let feeds = arr(&self.meta, "feeds");
        let targets = arr(&self.meta, "targets");
        for row in &mut self.layers {
            let (list, id, k) = if row.kind == "feed" {
                (feeds, &row.source, "source")
            } else if row.effect() {
                (targets, &row.owner, "scope")
            } else {
                continue;
            };
            let Some(p) = row.prop(k) else { continue };
            if id.is_empty() || !p.track.keys.is_empty() {
                continue;
            }
            let Some(i) = list.iter().position(|v| v == id) else {
                continue;
            };
            let max = if k == "source" {
                (feeds.len().saturating_sub(1) as f64).max(p.min)
            } else {
                p.max.max(i as f64)
            };
            if (max != p.max || p.track.initial != i as f64)
                && let Some(ctrl) = Arc::make_mut(row).props.get_mut(k)
            {
                ctrl.track.initial = i as f64;
                ctrl.max = max;
            }
        }
    }
    pub(crate) fn update_links(&mut self, previous: &Source) -> Result<()> {
        let bindings_changed = arr(&self.meta, "feeds") != arr(&previous.meta, "feeds")
            || arr(&self.meta, "targets") != arr(&previous.meta, "targets");
        for i in 0..self.layers.len() {
            let row = &self.layers[i];
            if row.kind != "feed" && !row.effect() && row.prop("inCamera").is_none() {
                continue;
            }
            let prev = previous
                .layers
                .get(i)
                .filter(|old| old.id == row.id)
                .or_else(|| previous.layers.iter().find(|l| l.id == row.id));
            let Some(old) = prev else { continue };
            if Arc::ptr_eq(old, row) {
                continue;
            }
            let (key, field) = if row.kind == "feed" {
                ("source", "feeds")
            } else if row.effect() {
                ("scope", "targets")
            } else {
                ("inCamera", "feeds")
            };
            let Some(ctrl) = row.prop(key) else { continue };
            let Some(was) = old.prop(key) else { continue };
            if ctrl.track.initial == was.track.initial && ctrl.track.keys == was.track.keys {
                continue;
            }
            if bindings_changed
                || key == "source" && old.source != row.source
                || key == "scope" && old.owner != row.owner
            {
                continue;
            }
            let links = arr(&self.meta, field);
            let resolve = |v: f64| -> Result<&str> {
                let slot = v.round() as usize;
                ensure!(
                    v >= 0. && v.is_finite() && v.fract() == 0.,
                    "Expected a whole layer index"
                );
                if slot == 0 && key == "inCamera" {
                    return Ok("");
                }
                let id = links
                    .get(slot)
                    .and_then(Value::as_str)
                    .context("Unknown layer for this property")?;
                let target = self.layer(id).context("Choose an existing layer")?;
                if key == "scope" {
                    ensure!(
                        target.receives_fx(),
                        "Choose a camera, a canvas layer or Scene Output"
                    );
                } else {
                    ensure!(target.kind == "camera", "Select a camera in this Scene");
                }
                Ok(id)
            };
            for point in &ctrl.track.keys {
                resolve(point.value)?;
            }
            if key == "inCamera" {
                if ctrl.track.keys.is_empty() {
                    resolve(ctrl.track.initial)?;
                }
                continue;
            }
            let next = if ctrl.track.keys.is_empty() {
                resolve(ctrl.track.initial)?.to_owned()
            } else if key == "scope" {
                String::new()
            } else {
                resolve(ctrl.at(0))?.to_owned()
            };
            let row = Arc::make_mut(&mut self.layers[i]);
            if key == "scope" {
                row.owner = next;
            } else {
                row.source = next;
            }
        }
        Ok(())
    }
}
impl Source {
    /// A direct feed is part of its camera. Animated feeds can have more
    /// than one source and must be reassigned before an active one is removed.
    pub(crate) fn check_removal_routes(&self, drop: &BTreeSet<String>) -> Result<()> {
        for row in &self.layers {
            let (k, field) = if row.kind == "feed" {
                ("source", "feeds")
            } else if row.effect() && row.owner.is_empty() {
                ("scope", "targets")
            } else {
                continue;
            };
            let Some(ctrl) = row.prop(k) else { continue };
            if ctrl.track.keys.is_empty() {
                continue;
            }
            let refs = arr(&self.meta, field);
            let removed = ctrl
                .track
                .keys
                .iter()
                .filter(|key| {
                    refs.get(key.value.round() as usize)
                        .and_then(Value::as_str)
                        .is_some_and(|id| drop.contains(id))
                })
                .count();
            ensure!(
                removed == 0 || removed == ctrl.track.keys.len() || drop.contains(&row.id),
                "{} switches between multiple sources. Include it or change its routing before deleting a source.",
                row.name
            );
        }
        Ok(())
    }
    pub(crate) fn compact_routes(&mut self) -> Result<()> {
        if arr(&self.meta, "feeds").is_empty() && arr(&self.meta, "targets").is_empty() {
            return Ok(());
        }
        // A split may have created a new direct owner since slots were last bound.
        self.bind_order();
        let members = self.layers.iter().map(|l| l.id.as_str()).collect::<BTreeSet<_>>();
        let feeds = Slots::live(self, "feeds", &members);
        let targets = Slots::live(self, "targets", &members);
        if feeds.changed() {
            for l in &mut self.layers {
                let channel = if l.kind == "feed" { "source" } else { "inCamera" };
                feeds.reassign(l, channel)?;
            }
            Arc::make_mut(&mut self.meta)["feeds"] = json!(feeds.names);
        }
        if targets.changed() {
            for l in self.layers.iter_mut().filter(|l| l.effect()) {
                targets.reassign(l, "scope")?;
            }
            Arc::make_mut(&mut self.meta)["targets"] = json!(targets.names);
        }
        Ok(())
    }
    pub(crate) fn inherit_routes(&mut self, outer: &Source) -> Result<()> {
        let old = outer.output().map_or("", |r| r.id.as_str());
        let new = self.output().context("Missing Scene Output")?.id.clone();
        for key in ["feeds", "targets"] {
            let slots = arr(&outer.meta, key)
                .iter()
                .map(|v| if v == old { json!(new) } else { v.clone() })
                .collect();
            Arc::make_mut(&mut self.meta)[key] = Value::Array(slots);
        }
        self.compact_routes()?;
        self.camera_choices();
        Ok(())
    }
}
