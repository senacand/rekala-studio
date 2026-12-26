// SPDX-License-Identifier: MPL-2.0
//! Linked Scene and Set sources, placement editing and selection transfer.
//! Hierarchy folders never introduce transforms or composition boundaries.
use crate::{
    animation::MAX_TICKS,
    audio,
    editor::{Clipboard, Focus},
    model::*,
    timeline::Cut,
};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

mod clipboard;
type Names = BTreeMap<String, String>;
pub(crate) fn remap_refs(v: &mut Value, ids: &Names) {
    match v {
        Value::String(s) => {
            if let Some(id) = ids.get(s) {
                s.clone_from(id);
            }
        }
        Value::Array(rows) => {
            for r in rows {
                remap_refs(r, ids);
            }
        }
        Value::Object(obj) => {
            for (k, t) in obj {
                if !matches!(k.as_str(), "text" | "name" | "description" | "path" | "label") {
                    remap_refs(t, ids);
                }
            }
        }
        _ => {}
    }
}

// A source created from a trim is still linked to the original. Only its
// framing and time window belong to the new Scene.
impl Project {
    /// Add an independently editable source and its linked layer as one edit.
    pub fn append_scene(
        &mut self,
        lib: &Catalog,
        focus: &mut Focus,
        name: &str,
        ticks: i32,
        size: [u32; 2],
    ) -> Result<String> {
        let sc = self.source(&focus.source).context("Open a scene")?;
        ensure!(!sc.is_set, "Append scenes to a scene timeline");
        let start = sc.sequence_end();
        ensure!(
            start >= 0 && start.saturating_add(ticks) <= MAX_TICKS,
            "The linked scene would exceed the maximum timeline length"
        );
        let (next, _) = self.new_scene(lib, name, ticks, size, None)?;
        let sc = self.source(&focus.source).context("Missing parent scene")?;
        let mut row = self.create_layer(lib, sc, "scene", "", "", &next)?;
        row.start = start;
        let layer = row.id.clone();
        let sc = self.source_mut(&focus.source)?;
        sc.extend_for(row.end())?;
        sc.insert_picture(row);
        focus.select(vec![layer.clone()]);
        Ok(layer)
    }
    /// A new project has one internal timeline for drag-in media and tool calls.
    /// Claim it once, so a user-created empty Scene is still visible after saving.
    pub(crate) fn claim_starter(
        &mut self,
        title: &str,
        ticks: Option<i32>,
        size: [u32; 2],
    ) -> Result<String> {
        ensure!(
            crate::documents::pristine(self),
            "The first scene has already been created"
        );
        ensure!(valid_name(title), "Enter a name");
        let sc = self.source_mut("main")?;
        sc.resize(ticks.unwrap_or(300))?;
        sc.set_canvas(size[0], size[1])?;
        sc.name = title.trim().into();
        Arc::make_mut(&mut sc.meta)["autoDuration"] = json!(ticks.is_none());
        let id = sc.id.clone();
        if let Some(map) = Arc::make_mut(&mut self.meta).as_object_mut() {
            map.remove("starterScene");
        }
        Ok(id)
    }
    pub fn new_scene(
        &mut self,
        lib: &Catalog,
        name: &str,
        ticks: i32,
        size: [u32; 2],
        from: Option<(&str, i32)>,
    ) -> Result<(String, Option<String>)> {
        if let Some((source, offset)) = from {
            let src = self.source(source).context("Missing source Scene")?;
            ensure!(
                !src.is_set && offset >= 0 && offset.saturating_add(ticks) <= src.ticks,
                "Choose a range within the source Scene"
            );
        }
        let next = self.add_source(lib, name, false, ticks)?;
        self.source_mut(&next)?.set_canvas(size[0], size[1])?;
        let Some((source, offset)) = from else {
            return Ok((next, None));
        };
        let src = self.source(source).context("Missing source Scene")?;
        let sc = self.source(&next).context("New Scene missing")?;
        let mut row = self.create_layer(lib, sc, "scene", "", "", &src.id)?;
        let [w, h] = sc.dimensions(self);
        let [sw, sh] = src.dimensions(self);
        let aspect = f64::from(w) / f64::from(h.max(1));
        let ratio = f64::from(sw) / f64::from(sh.max(1));
        let y = 2. * (aspect / ratio).max(1.);
        row.set("width", 0, y * ratio)?;
        row.set("height", 0, y)?;
        row.offset = f64::from(offset);
        row.length = ticks;
        let layer = row.id.clone();
        self.source_mut(&next)?.insert_picture(row);
        Ok((next, Some(layer)))
    }
}
fn remap_cut(c: &mut Cut, ids: &Names) {
    if let Some(k) = ids.get(&c.outgoing) {
        c.outgoing = k.clone();
    }
    if let Some(k) = ids.get(&c.incoming) {
        c.incoming = k.clone();
    }
}
pub(crate) fn remap_layer(l: &mut Layer, ids: &Names) {
    if let Some(k) = ids.get(&l.id) {
        l.set_id(k);
    }
    for value in [&mut l.asset, &mut l.folder, &mut l.owner] {
        if let Some(next) = ids.get(value) {
            value.clone_from(next);
        }
    }
    if (matches!(l.kind.as_str(), "feed" | "scene" | "set" | "audio") || b(&l.meta, "sceneTexture"))
        && let Some(next) = ids.get(&l.source)
    {
        l.source.clone_from(next);
    }
    remap_refs(l.meta_mut(), ids);
    if let Some(slots) = l
        .meta_mut()
        .get_mut("slotBindings")
        .and_then(Value::as_object_mut)
    {
        for entry in slots.values_mut() {
            crate::surface::remap_retained(entry, ids);
        }
    }
}
pub fn open_focus(f: &mut Focus, id: &str, set: bool) {
    f.source = id.to_string();
    f.parents.clear();
    f.select(vec![]);
    f.time = 0;
    f.range = None;
    f.playing = false;
    f.workspace = if set {
        crate::editor::Workspace::World
    } else {
        crate::editor::Workspace::Canvas
    };
}
impl Source {
    /// Follow timing links in both directions. Optionally include attached effects.
    pub fn related(&self, members: &[String], effects: bool) -> Result<Vec<String>> {
        let mut chosen = BTreeSet::from_iter(members.iter().cloned());
        ensure!(
            !chosen.is_empty() && chosen.len() == members.len(),
            "Select distinct layers"
        );
        for id in members {
            self.layer(id).context("Layer missing")?;
        }
        loop {
            let old = chosen.len();
            for l in &self.layers {
                let link = s(audio::settings(l), "link");
                if !link.is_empty() {
                    if chosen.contains(link) {
                        chosen.insert(l.id.clone());
                    }
                    if chosen.contains(&l.id) && self.layer(link).is_some() {
                        chosen.insert(link.into());
                    }
                }
                if effects && l.effect() && chosen.contains(self.effect_owner(l, 0)) {
                    chosen.insert(l.id.clone());
                }
            }
            if old == chosen.len() {
                break;
            }
        }
        Ok(self
            .layers
            .iter()
            .filter(|l| chosen.contains(&l.id))
            .map(|l| l.id.clone())
            .collect())
    }
    pub fn extend_for(&mut self, edge: i32) -> Result<()> {
        if edge > self.ticks {
            self.resize(edge)?;
        }
        Ok(())
    }
    pub fn set_canvas(&mut self, w: u32, h: u32) -> Result<()> {
        ensure!(!self.is_set, "A Set has no canvas");
        ensure!(
            (w == 0 && h == 0)
                || [w, h]
                    .iter()
                    .all(|x| (64..=4096).contains(x) && x.is_multiple_of(2)),
            "Use even dimensions from 64 to 4096, or zero for both to match the project"
        );
        self.width = w;
        self.height = h;
        Ok(())
    }
    pub fn bind_order(&mut self) {
        let mut feeds = arr(&self.meta, "feeds").to_vec();
        let mut targets = arr(&self.meta, "targets").to_vec();
        for l in &self.layers {
            if (l.kind == "camera" || l.kind == "output") && !feeds.iter().any(|x| x == &l.id) {
                feeds.push(json!(l.id));
            }
            if l.receives_fx() && !targets.iter().any(|x| x == &l.id) {
                targets.push(json!(l.id));
            }
        }
        let m = Arc::make_mut(&mut self.meta);
        m["targets"] = json!(targets);
        m["feeds"] = json!(feeds);
    }
    pub fn visible_key(&mut self, id: &str, at: i32, on: bool) -> Result<()> {
        let row = self.layer_mut(id)?;
        let key = row.visibility();
        let from = row.start.max(0);
        let ctrl = row.prop_mut(key)?;
        let current = ctrl.at(at);
        if ctrl.track.keys.is_empty() && at > from {
            ctrl.set(from, current, true)?;
        }
        ctrl.set(at, if on { 1. } else { 0. }, true)
    }
    pub fn split_candidates(&self, at: i32) -> Vec<String> {
        self.layers
            .iter()
            .filter(|l| {
                !l.locked && l.has_clip() && (l.canvas() || l.kind == "audio") && l.start < at && at < l.end()
            })
            .map(|l| l.id.clone())
            .collect()
    }
}
impl Project {
    /// Compute each duration in its own clock. Pins use a root timeline, while a
    /// linked clip constrains the child at its source offset, not its start.
    pub fn duration_targets(&self) -> BTreeMap<&str, (i32, String)> {
        let mut result = BTreeMap::new();
        let mut include = |id, end: i32, reason: String| {
            if end > 0 && result.get(id).is_none_or(|&(current, _)| end > current) {
                result.insert(id, (end.min(MAX_TICKS), reason));
            }
        };
        let root = self.source("main").map_or("", |v| v.id.as_str());
        for m in arr(&self.meta, "marks") {
            let key = s(m, "timeline");
            include(
                if key.is_empty() || key == "main" {
                    root
                } else {
                    key
                },
                int(m, "frame", -1).saturating_add(1),
                "Review pin".into(),
            );
        }
        for sc in &self.sources {
            if let Some((len, reason)) = sc.timed_end() {
                include(sc.id.as_str(), len, reason);
            }
            for l in sc
                .layers
                .iter()
                .filter(|l| !l.source.is_empty() && !l.repeat && matches!(l.kind.as_str(), "scene" | "audio"))
            {
                let end = l
                    .layer_time(l.end() - 1)
                    .max(l.layer_time(l.start))
                    .ceil()
                    .min(f64::from(MAX_TICKS)) as i32;
                include(
                    l.source.as_str(),
                    end.saturating_add(1),
                    format!("Linked clip · {}", l.name),
                );
            }
        }
        result
    }
    pub fn fit_source(&self, id: &str) -> Result<i32> {
        let sc = self.source(id).context("Missing source")?;
        self.duration_targets()
            .get(sc.id.as_str())
            .map(|x| x.0)
            .context("No timed content in this source")
    }
    pub fn set_duration(&mut self, id: &str, ticks: i32, auto: bool) -> Result<()> {
        let sc = self.source_mut(id)?;
        sc.resize(ticks)?;
        Arc::make_mut(&mut sc.meta)["autoDuration"] = json!(auto);
        self.resync_cuts();
        Ok(())
    }
    pub fn auto_lengths(&mut self) -> Result<()> {
        if !self.sources.iter().any(|sc| b(&sc.meta, "autoDuration")) {
            return Ok(());
        }
        let targets = self.duration_targets();
        let todo = self
            .sources
            .iter()
            .filter(|sc| b(&sc.meta, "autoDuration"))
            .filter_map(|sc| {
                targets
                    .get(sc.id.as_str())
                    .filter(|(n, _)| *n != sc.ticks)
                    .map(|(len, _)| (sc.id.clone(), *len))
            })
            .collect::<Vec<_>>();
        for (id, len) in todo {
            self.source_mut(&id)?.resize(len)?;
        }
        Ok(())
    }
    pub fn remove_source(&mut self, id: &str) -> Result<()> {
        let key = &self.source(id).context("Missing scene or Set")?.id;
        ensure!(
            self.source("main").is_none_or(|l| l.id != *key),
            "The starting scene cannot be removed"
        );
        ensure!(
            !self
                .sources
                .iter()
                .any(|parent| parent.layers.iter().any(|l| l.source == *key
                    && (matches!(l.kind.as_str(), "scene" | "set" | "audio") || b(&l.meta, "sceneTexture")))),
            "Remove all placements of this source first"
        );
        let key = key.clone();
        self.sources.retain(|l| l.id != key);
        self.resync_cuts();
        Ok(())
    }
    pub fn duplicate_source(&mut self, id: &str, name: &str) -> Result<String> {
        let mut sc = self.source(id).context("Select a source")?.clone();
        let old = sc.id.clone();
        sc.id = uid("source");
        let mut names = Names::from([(old, sc.id.clone())]);
        sc.name = if name.is_empty() {
            format!("{} copy", sc.name)
        } else {
            name.into()
        };
        ensure!(valid_name(&sc.name), "Choose a shorter name");
        for l in &sc.layers {
            names.insert(l.id.clone(), uid(if l.effect() { "fx" } else { "obj" }));
        }
        for folder in &sc.folders {
            names.insert(folder.id.clone(), uid("folder"));
        }
        for l in &mut sc.layers {
            let l = Arc::make_mut(l);
            remap_layer(l, &names);
            if b(audio::settings(l), "guide") {
                audio::mix_mut(l)["guide"] = json!(false);
            }
        }
        for row in &mut sc.folders {
            if let Some(new) = names.get(&row.id) {
                row.id = new.clone();
            }
            for id in &mut row.members {
                if let Some(new) = names.get(id) {
                    *id = new.clone();
                }
            }
        }
        remap_refs(Arc::make_mut(&mut sc.meta), &names);
        let mut cuts = self.cuts();
        let copy = cuts
            .iter()
            .filter(|x| names.contains_key(&x.incoming) || names.contains_key(&x.outgoing))
            .cloned()
            .map(|mut cut| {
                remap_cut(&mut cut, &names);
                cut
            })
            .collect::<Vec<_>>();
        cuts.extend(copy);
        self.set_cuts(&cuts);
        let id = sc.id.clone();
        self.sources.push(Arc::new(sc));
        Ok(id)
    }
    pub fn extract(
        &mut self,
        lib: &Catalog,
        parent: &str,
        ids: &[String],
        name: &str,
        set: bool,
        include_world: bool,
    ) -> Result<(String, String)> {
        let mut outer = self.source(parent).context("Select a scene")?.clone();
        ensure!(!outer.is_set || set, "A Set can only nest other Sets");
        outer.bind_order();
        let mut selected = ids.to_vec();
        if include_world {
            for l in &outer.layers {
                if (l.world() || l.kind == "feed")
                    && !selected.contains(&l.id)
                    && !(set && matches!(l.kind.as_str(), "camera" | "feed"))
                {
                    selected.push(l.id.clone());
                }
            }
        }
        let all = outer.related(&selected, true)?;
        ensure!(
            all.iter()
                .all(|v| outer.layer(v).is_some_and(|l| l.kind != "output" && !l.locked)),
            "Select unlocked layers"
        );
        let mut inner = vec![];
        let mut first = outer.ticks;
        let mut last = 0;
        let mut index = outer.layers.len();
        for (i, l) in outer.layers.iter().enumerate() {
            if !all.contains(&l.id) {
                ensure!(
                    !(l.kind == "feed" && all.contains(&l.source)),
                    "Move camera feeds with their cameras"
                );
                continue;
            }
            if set {
                ensure!(
                    l.world() && crate::construct::kinds::accepts_placement(true, &l.kind),
                    "Sets only accept 3D objects, lights and 3D surfaces"
                );
            }
            if !set && l.world() {
                ensure!(include_world, "Include the whole 3D world or create a Set");
            }
            if l.kind == "feed" {
                ensure!(all.contains(&l.source), "Include the camera used by the feed");
            }
            if !l.effect() {
                first = first.min(l.start.max(0));
                last = last.max(l.end().min(outer.ticks));
                index = index.min(i);
            }
            let mut copy = l.as_ref().clone();
            copy.folder.clear();
            if l.effect() && l.prop("scope").is_none_or(|c| c.track.keys.is_empty()) {
                copy.owner = outer.effect_owner(l, 0).into();
            }
            inner.push(copy);
        }
        ensure!(last > first, "Choose visible timeline layers");
        for cut in self.cuts() {
            ensure!(
                (cut.outgoing.is_empty() || cut.incoming.is_empty())
                    || all.contains(&cut.outgoing) == all.contains(&cut.incoming),
                "Include both sides of a transition"
            );
        }
        // Preserve the source clock of a Scene so it can be extended in either
        // direction without destroying key times. A Set repeats from its own zero.
        let span = last - first;
        let (origin, source_length) = if set { (first, span) } else { (0, outer.ticks) };
        let new = self.add_source(lib, name, set, source_length)?;
        let child = self.source_mut(&new)?;
        if !set {
            child.width = outer.width;
            child.height = outer.height;
        }
        if let Some(out) = child.layers.first_mut() {
            if include_world
                && !set
                && let Some(main) = outer.output()
            {
                let mut copy = main.clone();
                copy.set_id(&out.id);
                copy.length = source_length;
                copy.start = 0;
                for c in copy.props.values_mut() {
                    for k in &mut c.track.keys {
                        k.frame = k.frame.saturating_sub(origin);
                    }
                }
                *out = Arc::new(copy);
            } else if let Some(alpha) = Arc::make_mut(out).props.get_mut("backgroundAlpha") {
                alpha.track.initial = 0.;
            }
        }
        for mut l in inner {
            if !l.effect() {
                if origin != 0 {
                    l.shift(-origin)?;
                }
            } else {
                l.start = 0;
                l.length = source_length;
                for p in l.props.values_mut() {
                    for k in &mut p.track.keys {
                        k.frame = k.frame.saturating_sub(origin);
                    }
                }
            }
            child.layers.push(Arc::new(l));
        }
        child.inherit_routes(&outer)?;
        let before = outer
            .layers
            .iter()
            .take(index)
            .filter(|l| !all.contains(&l.id))
            .count();
        outer.remove_layers(&all)?;
        let mut placement =
            self.create_layer(lib, &outer, if set { "set" } else { "scene" }, name, "", &new)?;
        placement.start = first;
        placement.length = span;
        placement.offset = f64::from(first - origin);
        let key = placement.id.clone();
        outer
            .layers
            .insert(before.min(outer.layers.len()), Arc::new(placement));
        *self.source_mut(parent)? = outer;
        self.resync_cuts();
        Ok((new, key))
    }
}
