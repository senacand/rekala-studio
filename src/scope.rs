// SPDX-License-Identifier: MPL-2.0
//! A source ID addresses local time. A chain of layer IDs after a slash
//! addresses the visible part of a placement in the root scene's clock.
use crate::{editor::Editor, model::*};
use anyhow::{Context, Result, ensure};
use std::sync::Arc;
mod instances;
#[cfg(feature = "mcp")]
pub(crate) use instances::kind;
pub use instances::{Instance, InstanceTarget, template_count};
mod placements;
pub use placements::Placement;
#[derive(Clone)]
pub struct Scope {
    pub source: String,
    pub clock: String,
    pub path: String,
    pub first: i32,
    pub last: i32,
    pub origin: i32,
    pub layers: Vec<String>,
}
impl Scope {
    pub fn resolve(p: &Project, request: &str) -> Result<Self> {
        let mut parts = request.split('/');
        let key = parts.next().unwrap_or("main");
        let sc = p
            .source(if key.is_empty() { "main" } else { key })
            .or_else(|| {
                p.sources
                    .iter()
                    .find(|sc| !key.is_empty() && s(&sc.meta, "id") == key)
                    .map(Arc::as_ref)
            })
            .with_context(|| format!("Unknown scene or Set {request}"))?;
        let mut view = Self::root(sc);
        let mut parent = sc;
        for id in parts {
            let l = parent
                .layer(id)
                .filter(|l| l.kind == "scene" || l.displays_scene())
                .with_context(|| format!("Invalid placement {id}"))?;
            let child = p.source(&l.source).context("Missing child Scene")?;
            view = view.child(l, child)?;
            parent = child;
        }
        Ok(view)
    }

    fn root(sc: &Source) -> Self {
        Self {
            source: sc.id.clone(),
            clock: sc.id.clone(),
            path: sc.id.clone(),
            first: 0,
            last: sc.ticks - 1,
            origin: 0,
            layers: vec![],
        }
    }
    fn child(&self, l: &Layer, sc: &Source) -> Result<Self> {
        ensure!(self.layers.len() < 32, "Placement path too deep");
        let (at, span) = l.scene_interval();
        let origin = self
            .origin
            .saturating_add(at)
            .saturating_sub(l.offset.round() as i32);
        let first = self.first.max(self.origin.saturating_add(span.start)).max(origin);
        let last = self
            .last
            .min(self.origin.saturating_add(span.end).saturating_sub(1))
            .min(origin.saturating_add(sc.ticks - 1));
        ensure!(last >= first, "Empty placement");
        let mut layers = self.layers.clone();
        layers.push(l.id.clone());
        Ok(Self {
            source: sc.id.clone(),
            clock: self.clock.clone(),
            path: format!("{}/{}", self.path, l.id),
            first,
            last,
            origin,
            layers,
        })
    }

    /// Restore the whole breadcrumb chain at a frame visible through every trim.
    /// This is shared by the Scene library, command finder and MCP navigation.
    pub fn enter(&self, e: &mut Editor) -> Result<()> {
        let current = Self::current(e).ok().filter(|q| q.clock == self.clock);
        let cursor = current.map(|q| q.origin.saturating_add(e.focus.time));
        if e.focus.source != self.clock || !e.focus.parents.is_empty() {
            e.open_source(&self.clock, None)?;
        }
        if !self.layers.is_empty() {
            let t = cursor.unwrap_or(e.focus.time);
            e.seek(if (self.first..=self.last).contains(&t) {
                t
            } else {
                self.first
            });
        }
        for key in &self.layers {
            let child = e.scene()?.layer(key).context("Placement missing")?.source.clone();
            e.open_source(&child, Some(key))?;
        }
        e.focus.playing = false;
        Ok(())
    }
    pub fn current(e: &Editor) -> Result<Self> {
        let Some(root) = e.focus.parents.first() else {
            return Self::resolve(&e.project, &e.focus.source);
        };
        let mut path = root.source.clone();
        for parent in &e.focus.parents {
            path.push('/');
            path.push_str(&parent.layer);
        }
        let local = e.focus.time;
        if let Ok(q) = Self::resolve(&e.project, &path)
            && q.source == e.focus.source
            && (q.first..=q.last).contains(&q.origin.saturating_add(local))
        {
            return Ok(q);
        }
        Self::resolve(&e.project, &e.focus.source)
    }
    pub fn local(&self, t: i32) -> i32 {
        t.saturating_sub(self.origin)
    }

    pub fn in_context(e: &Editor) -> Option<Self> {
        let path = e.focus.location();
        let resolved = Self::resolve(&e.project, &path).ok()?;
        (resolved.source == e.focus.source && !resolved.layers.is_empty()).then_some(resolved)
    }
    pub fn marked(&self, e: &Editor) -> Option<[i32; 2]> {
        let [first, last] = e.bookmark(&self.path)?;
        let a = first.saturating_add(self.origin).max(self.first);
        let z = last.saturating_add(self.origin).min(self.last);
        (a <= z && (a > self.first || z < self.last)).then_some([a, z])
    }
}

/// Follow the exact path used to enter a linked Scene. Playback and clean
/// preview must agree on which placement and which parent frame to use.
/// Outside a trimmed placement the child can still be reviewed on its own.
pub fn outer_frame<'a>(
    p: &Project,
    mut source: &'a str,
    mut at: i32,
    parents: &'a [crate::editor::Visit],
) -> (&'a str, i32) {
    for visit in parents.iter().rev() {
        let Some(l) = p.source(&visit.source).and_then(|sc| sc.layer(&visit.layer)) else {
            break;
        };
        if l.source != source {
            break;
        }
        let Some(t) = l.parent_tick(at) else {
            break;
        };
        if !l.scene_interval().1.contains(&t) {
            break;
        }
        source = &visit.source;
        at = t;
    }
    (source, at)
}
