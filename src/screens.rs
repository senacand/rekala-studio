// SPDX-License-Identifier: MPL-2.0
//! A Scene can supply the pixels of a mesh material. A Set contributes
//! geometry instead and can contain mapped meshes, but cannot be a texture.
use crate::model::{Layer, Project, arr, b, int, s};
use anyhow::{Context, Result, ensure};
use serde_json::json;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, Default)]
pub struct ScreenTime {
    pub start: i32,
    pub source_in: i32,
    pub length: i32,
}
impl Layer {
    pub fn displays_scene(&self) -> bool {
        b(&self.meta, "sceneTexture")
    }
    /// A mapped material can be active for a shorter interval than its mesh.
    /// Return the untrimmed clock origin and its intersection with the host.
    pub fn scene_interval(&self) -> (i32, std::ops::Range<i32>) {
        if self.displays_scene() {
            let at = int(&self.meta, "textureStart", self.start);
            let end = at.saturating_add(int(&self.meta, "textureDuration", self.length));
            (at, at.max(self.start)..end.min(self.end()))
        } else {
            (self.start, self.start..self.end())
        }
    }
    /// Tick in the parent corresponding to an inner source tick. A Set
    /// may repeat many times, so it has no unambiguous inverse.
    pub fn parent_tick(&self, local: i32) -> Option<i32> {
        if (self.kind != "scene" && !self.displays_scene()) || self.speed.abs() < 1e-6 {
            return None;
        }
        let (at, _) = self.scene_interval();
        Some(at.saturating_add(((f64::from(local) - self.offset) / self.speed).round() as i32))
    }
    pub fn input_tick(&self, parent: i32) -> i32 {
        let (at, _) = self.scene_interval();
        parent.saturating_sub(at).saturating_add(self.start)
    }
    pub fn can_display(&self) -> bool {
        self.world()
            && (matches!(
                self.kind.as_str(),
                "model" | "sphere" | "floor" | "plane" | "cylinder" | "cube" | "script3d"
            ) || self.kind.starts_with("pack_")
                || s(&self.meta, "component") == "script3d")
    }
    pub fn references_source(&self) -> bool {
        self.displays_scene()
            || matches!(self.kind.as_str(), "scene" | "set")
            || self.kind == "audio" && self.asset.is_empty() && !self.source.is_empty()
    }
}
impl Project {
    /// Exclude the target and every ancestor from the picker in a single
    /// walk. A busy project can have several thousand placements.
    pub fn ancestors<'a>(&'a self, sid: &'a str) -> HashSet<&'a str> {
        let mut parents: HashMap<&str, Vec<&str>> = HashMap::new();
        for scene in &self.sources {
            for l in scene.layers.iter().filter(|l| l.references_source()) {
                parents.entry(&l.source).or_default().push(&scene.id);
            }
        }
        let mut seen = HashSet::from([sid]);
        let mut stack = vec![sid];
        while let Some(id) = stack.pop() {
            for &p in parents.get(id).into_iter().flatten() {
                if seen.insert(p) {
                    stack.push(p);
                }
            }
        }
        seen
    }
    pub fn scene_texture(
        &mut self,
        sid: &str,
        id: &str,
        source: Option<&str>,
        timing: ScreenTime,
    ) -> Result<()> {
        let span = self.source(sid).context("Open a Scene or Set")?.ticks;
        let duration = if let Some(source) = source {
            let child = self
                .source(source)
                .filter(|c| !c.is_set)
                .context("Select a Scene with an image")?;
            ensure!(
                !self.ancestors(sid).contains(source),
                "A Scene cannot display itself, even through another Scene"
            );
            let room = span
                .saturating_sub(timing.start)
                .min(child.ticks.saturating_sub(timing.source_in));
            let duration = if timing.length == 0 { room } else { timing.length };
            ensure!(
                timing.start >= 0 && timing.source_in >= 0 && (1..=room).contains(&duration),
                "Keep the placement inside both Scenes"
            );
            duration
        } else {
            span
        };
        let r = self.source_mut(sid)?.layer_mut(id)?;
        r.editable()?;
        ensure!(r.can_display(), "Choose a 3D mesh or model");
        let was = r.displays_scene();
        if !was && source.is_none() {
            return Ok(());
        }
        r.source = source.unwrap_or_default().to_owned();
        r.start = if source.is_some() { timing.start } else { 0 };
        r.offset = if source.is_some() {
            f64::from(timing.source_in)
        } else {
            0.
        };
        r.length = duration;
        let meta = r.meta_mut().as_object_mut().context("Invalid layer metadata")?;
        meta.remove("textureStart");
        meta.remove("textureDuration");
        meta.insert("sceneTexture".into(), json!(source.is_some()));
        if source.is_some() {
            let before = r.order.len();
            r.projection_controls();
            // Track ownership. A custom mesh may already have a corner or
            // texture control that should survive removal of a Scene.
            if !was {
                let added = r.order.iter().skip(before).cloned().collect::<Vec<_>>();
                r.meta_mut()["mappedControls"] = json!(added);
            }
        } else {
            const DISPLAY: [&str; 12] = [
                "textureSlot",
                "screenUnlit",
                "screenAspect",
                "surfaceFit",
                "clipLeft",
                "clipRight",
                "clipTop",
                "clipBottom",
                "round",
                "feather",
                "flipX",
                "flipY",
            ];
            let added = arr(&r.meta, "mappedControls");
            let remove = DISPLAY
                .into_iter()
                .filter(|k| {
                    r.meta.get("mappedControls").is_none() || added.iter().any(|x| x.as_str() == Some(*k))
                })
                .collect::<Vec<_>>();
            for k in remove {
                r.props.remove(k);
                r.order.retain(|x| x != k);
            }
            if let Some(meta) = r.meta_mut().as_object_mut() {
                meta.remove("mappedControls");
            }
        }
        Ok(())
    }
}
