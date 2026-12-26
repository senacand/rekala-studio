// SPDX-License-Identifier: MPL-2.0
//! Project-wide lookup for the Inspector and MCP. A result describes one
//! editable layer even when several clips reference its source.
use super::*;
use std::collections::HashMap;

pub(crate) fn kind(l: &Layer) -> &str {
    let saved = s(&l.meta, "type");
    if !saved.is_empty() {
        return saved;
    }
    match l.kind.as_str() {
        "camera" => "Camera",
        "output" => "SceneOutput",
        "feed" => "CameraFeed",
        "effect" => "CameraEffect",
        "audio" => "Audio",
        "set" => "Set",
        "model" => "Model",
        "script" => "ScriptedObject",
        "directional" | "spot" | "point" => "Light",
        _ if l.canvas() => "Artwork",
        _ => "Mesh",
    }
}

fn same_template(layer: &Layer, other: &Layer) -> bool {
    let name = s(&layer.meta, "template");
    !name.trim().is_empty() && name == s(&other.meta, "template") && kind(layer) == kind(other)
}

pub fn template_count(p: &Project, l: &Layer) -> usize {
    if s(&l.meta, "template").trim().is_empty() {
        return 0;
    }
    p.sources
        .iter()
        .flat_map(|u| u.layers.iter())
        .filter(|x| same_template(l, x))
        .count()
}

pub struct Instance<'a> {
    pub layer: &'a Layer,
    pub source: &'a Source,
    pub control: &'a Property,
    pub matching: bool,
    pub active: bool,
    pub first: i32,
    pub last: i32,
    pub target: InstanceTarget,
}

#[derive(Clone, PartialEq)]
pub struct InstanceTarget {
    pub path: String,
    pub layer: String,
    pub key: String,
    pub frame: i32,
}

impl InstanceTarget {
    /// An agent may have changed a trim while a menu was open. Validate the
    /// path, property and cue together before changing the user's selection.
    pub fn open(&self, e: &mut Editor) -> Result<()> {
        let q = Scope::resolve(&e.project, &self.path)?;
        let layer = e
            .project
            .source(&q.source)
            .and_then(|sc| sc.layer(&self.layer))
            .context("This layer no longer exists")?;
        ensure!(layer.prop(&self.key).is_some(), "This property no longer exists");
        ensure!(
            q.range(layer).is_some_and(|[a, b]| (a..=b).contains(&self.frame)),
            "The clip timing changed. Find this layer again."
        );
        if e.focus.location() != q.path {
            q.enter(e)?;
        }
        e.focus.playing = false;
        e.seek(q.local(self.frame));
        e.focus.select(vec![self.layer.clone()]);
        e.focus.channel.clone_from(&self.key);
        Ok(())
    }
}

impl Scope {
    pub fn range(&self, l: &Layer) -> Option<[i32; 2]> {
        let first = l.start.saturating_add(self.origin).max(self.first);
        let last = l
            .end()
            .saturating_sub(1)
            .saturating_add(self.origin)
            .min(self.last);
        (first <= last).then_some([first, last])
    }

    fn placements(&self, p: &Project) -> Result<HashMap<String, Vec<Scope>>> {
        let mut by_source = HashMap::new();
        let mut paths = vec![Self::resolve(p, &self.clock)?];
        let mut count = 1usize;
        while let Some(q) = paths.pop() {
            let sc = p.source(&q.source).context("Missing source")?;
            for l in &sc.layers {
                if (l.kind == "scene" || l.displays_scene())
                    && let Some(child) = p.source(&l.source)
                    && let Ok(placement) = q.child(l, child)
                {
                    count += 1;
                    ensure!(
                        count <= 8192,
                        "Too many nested placements. Open a source directly."
                    );
                    paths.push(placement);
                }
            }
            by_source.entry(q.source.clone()).or_insert_with(Vec::new).push(q);
        }
        Ok(by_source)
    }

    /// Pick the closest visible occurrence *per layer*. Two disjoint trims
    /// of the same Scene can expose completely different sets of objects.
    pub fn instances<'a>(
        &self,
        p: &'a Project,
        now: i32,
        owner: &Layer,
        key: &str,
    ) -> Result<Vec<Instance<'a>>> {
        if s(&owner.meta, "template").trim().is_empty() {
            return Ok(Vec::new());
        }
        let placements = self.placements(p)?;
        let mut entries = vec![];
        for sc in &p.sources {
            let local = Self::root(sc);
            let uses = placements.get(&sc.id);
            for l in sc.layers.iter().filter(|l| same_template(owner, l)) {
                let matching = l.prop(key).is_some();
                let Some((key, control)) = l
                    .props
                    .get_key_value(key)
                    .or_else(|| l.order.iter().find_map(|k| l.props.get_key_value(k)))
                    .or_else(|| l.props.first_key_value())
                else {
                    continue;
                };
                let selected = uses
                    .into_iter()
                    .flatten()
                    .filter_map(|q| q.range(l).map(|span| (q, span)))
                    .min_by_key(|(q, [a, b])| {
                        (q.path != self.path, now.abs_diff(now.clamp(*a, *b)), *a, &q.path)
                    });
                // A source may be in the library only, or every placed clip
                // may omit this layer. Keep it editable in its own timeline.
                let Some((q, [first, last])) = selected.or_else(|| local.range(l).map(|r| (&local, r)))
                else {
                    continue;
                };
                let active = q.clock == self.clock && (first..=last).contains(&now);
                let frame = if active { now } else { first + (last - first) / 2 };
                entries.push(Instance {
                    layer: l,
                    source: sc,
                    control,
                    matching,
                    active,
                    first,
                    last,
                    target: InstanceTarget {
                        path: q.path.clone(),
                        layer: l.id.clone(),
                        key: key.clone(),
                        frame,
                    },
                });
            }
        }
        entries.sort_by_key(|i| (i.first, i.last));
        Ok(entries)
    }
}
