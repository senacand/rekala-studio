// SPDX-License-Identifier: MPL-2.0
//! Selection commands. The clipboard stores layer dependencies or a set of keys.
use super::*;
use crate::{
    animation::Key,
    timeline::{Cut, KeyRef},
};

#[derive(Default, Clone)]
pub struct Clipboard {
    pub duration: i32,
    pub selected: Vec<String>,
    pub dependencies: BTreeSet<String>,
    pub feeds: Vec<String>,
    pub targets: Vec<String>,
    pub layers: Vec<Arc<Layer>>,
    pub cuts: Vec<Cut>,
    pub keys: Vec<(KeyRef, Key)>,
    pub source: String,
}

impl Editor {
    pub fn delete(&mut self) -> Result<()> {
        self.edit("Delete", |p, f, _| {
            let sc = p.source_mut(&f.source)?;
            if !f.keys.is_empty() {
                let mut channels: BTreeMap<(&str, &str), BTreeSet<i32>> = BTreeMap::new();
                for k in &f.keys {
                    channels
                        .entry((&k.layer, &k.property))
                        .or_default()
                        .insert(k.time);
                }
                for ((id, k), times) in channels {
                    sc.layer_mut(id)?
                        .prop_mut(k)?
                        .track
                        .delete_where(f.time, |v| times.contains(&v.frame))?;
                }
            } else if !f.channel.is_empty() {
                sc.layer_mut(f.primary())?
                    .prop_mut(&f.channel)?
                    .track
                    .delete_where(f.time, |_| true)?;
            } else {
                ensure!(!f.selected.is_empty(), "Select an object or keyframe");
                sc.remove_layers(&f.selected)?;
                p.resync_cuts();
                f.select(vec![]);
            }
            f.keys.clear();
            Ok(())
        })
    }
    pub fn copy(&mut self) -> Result<()> {
        let sc = self.scene()?;
        let mut clip = Clipboard {
            source: sc.id.clone(),
            ..Default::default()
        };
        if !self.focus.keys.is_empty() {
            for k in &self.focus.keys {
                if let Some(q) = sc
                    .layer(&k.layer)
                    .and_then(|r| r.prop(&k.property))
                    .and_then(|p| p.track.keys.iter().find(|x| x.frame == k.time))
                {
                    clip.keys.push((k.clone(), q.clone()));
                }
            }
        } else {
            clip = self.project.copy_rows(&sc.id, &self.focus.selected)?;
        }
        ensure!(
            !clip.layers.is_empty() || !clip.keys.is_empty(),
            "Select an object or keyframe to copy"
        );
        self.clipboard = clip;
        Ok(())
    }
    pub fn paste(&mut self, duplicate: bool) -> Result<()> {
        self.paste_at(duplicate, duplicate)
    }
    pub fn paste_original(&mut self) -> Result<()> {
        self.paste_at(false, true)
    }
    fn paste_at(&mut self, duplicate: bool, original: bool) -> Result<()> {
        let clip = self.clipboard.clone();
        self.edit(if duplicate { "Duplicate" } else { "Paste" }, |p, f, _| {
            let sc = p.source_mut(&f.source)?;
            if !clip.keys.is_empty() {
                let first = clip
                    .keys
                    .iter()
                    .map(|k| k.1.frame)
                    .min()
                    .context("Keys missing")?;
                ensure!(
                    clip.source == sc.id,
                    "Paste in the original Scene or another use of it"
                );
                let origin = if duplicate {
                    clip.keys
                        .iter()
                        .map(|k| k.1.frame)
                        .max()
                        .and_then(|t| t.checked_add(1))
                        .context("Invalid last key")?
                } else if original {
                    first
                } else {
                    f.time
                };
                let delta = origin.checked_sub(first).context("Invalid paste time")?;
                let mut keys = BTreeSet::new();
                // Check the whole clipboard before inserting. A collision on a
                // later property must not leave the earlier properties changed.
                for (id, k) in &clip.keys {
                    let layer = sc.layer(&id.layer).context("The original layer is missing")?;
                    let track = &layer
                        .prop(&id.property)
                        .context("The original property is missing")?
                        .track;
                    let time = k.frame.checked_add(delta).context("Invalid key time")?;
                    ensure!(
                        !layer.locked && !track.locked,
                        "Unlock the destination before pasting keys"
                    );
                    ensure!(
                        (0..sc.ticks).contains(&time) && !track.key(time),
                        "Choose empty frames inside the Scene. No keys were overwritten."
                    );
                }
                let mut targets = Vec::new();
                for (mut id, mut k) in clip.keys {
                    k.frame = k.frame.checked_add(delta).context("Invalid key time")?;
                    id.time = k.frame;
                    if !targets.contains(&id.layer) {
                        targets.push(id.layer.clone())
                    }
                    sc.layer_mut(&id.layer)?.prop_mut(&id.property)?.track.put(k)?;
                    keys.insert(id);
                }
                f.selected = targets;
                if let Some(active) = keys.iter().find(|k| k.layer == f.primary()) {
                    f.channel = active.property.clone();
                }
                f.keys = keys;
                return Ok(());
            }
            let names = p.paste_rows(&f.source, &clip, (!original).then_some(f.time), duplicate)?;
            f.select(
                clip.selected
                    .iter()
                    .filter_map(|id| names.get(id).cloned())
                    .collect(),
            );
            Ok(())
        })
    }
}
