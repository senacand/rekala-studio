// SPDX-License-Identifier: MPL-2.0
//! Selection commands shared by input adapters. One command has one history entry.
//! Graph and timing invariants belong on Project or Source, not in the UI.
use super::*;
use crate::timeline::{Edge, TimingEdit};
impl Editor {
    pub fn set_scene_texture(&mut self, layer: String, child: Option<String>) -> Result<()> {
        self.edit("Scene texture", |p, f, _| {
            p.scene_texture(&f.source, &layer, child.as_deref(), Default::default())?;
            f.select(vec![layer]);
            Ok(())
        })
    }

    pub fn cut_selection(&mut self) -> Result<()> {
        self.copy()?;
        self.delete()
    }

    pub fn duplicate_selection(&mut self) -> Result<()> {
        self.copy()?;
        self.paste(true)
    }

    pub fn remove_channel_keys(&mut self) -> Result<()> {
        ensure!(!self.focus.channel.is_empty(), "Select a property");
        self.edit("Clear property keys", |p, f, _| {
            p.source_mut(&f.source)?
                .layer_mut(f.primary())?
                .prop_mut(&f.channel)?
                .track
                .delete_where(f.time, |_| true)?;
            f.keys.clear();
            Ok(())
        })
    }

    pub fn select_unlocked(&mut self) -> Result<()> {
        let ids = self
            .scene()?
            .layers
            .iter()
            .filter(|l| l.has_clip() && !l.locked)
            .map(|l| l.id.clone())
            .collect();
        self.focus.select(ids);
        Ok(())
    }

    pub fn make_independent(&mut self) -> Result<()> {
        self.edit("Make independent", |p, f, _| {
            let from = p
                .source(&f.source)
                .and_then(|sc| sc.layer(f.primary()))
                .map(|l| l.source.clone())
                .context("Choose a placement")?;
            let key = p.duplicate_source(&from, "")?;
            p.source_mut(&f.source)?.layer_mut(f.primary())?.source = key;
            Ok(())
        })
    }

    pub fn ungroup_selection(&mut self) -> Result<()> {
        self.edit("Ungroup", |p, f, _| {
            p.source_mut(&f.source)?.ungroup(&f.selected);
            Ok(())
        })
    }

    pub fn toggle_layer_lock(&mut self) -> Result<()> {
        self.edit("Lock layers", |p, f, _| {
            let sc = p.source_mut(&f.source)?;
            let state = !sc.layer(f.primary()).context("Select an object")?.locked;
            for i in &f.selected {
                sc.layer_mut(i)?.locked = state;
            }
            Ok(())
        })
    }

    pub fn toggle_layer_visibility(&mut self) -> Result<()> {
        self.edit("Toggle visibility", |p, f, _| {
            let sc = p.source_mut(&f.source)?;
            let first = sc.layer(f.primary()).context("Select an object")?;
            let on = first.v(first.visibility(), f.time, 1.) < 0.5;
            for i in &f.selected {
                let l = sc.layer_mut(i)?;
                let k = l.visibility();
                l.set(k, f.time, if on { 1. } else { 0. })?;
            }
            Ok(())
        })
    }

    pub fn place_behind(&mut self, owner: String, camera: String, anchor: String, level: i32) -> Result<()> {
        self.edit("Place behind", |p, f, _| {
            let sc = p.source_mut(&f.source)?;
            sc.stack(&owner, &camera, &anchor, level, f.time)?;
            f.select(vec![owner]);
            Ok(())
        })
    }

    pub fn arrange_selection(&mut self, command: &str) -> Result<()> {
        self.edit("Arrange on canvas", |p, f, _| {
            let [w, h] = p.source(&f.source).context("Select a scene")?.dimensions(p);
            let sc = p.source_mut(&f.source)?;
            let ratio = f64::from(w) / f64::from(h.max(1));
            for key in &f.selected {
                let l = sc.layer_mut(key)?;
                l.editable()?;
                if command == "uncrop" {
                    l.crop(f.time, [0., 0., 1., 1.])?;
                } else {
                    l.adjust_layout(f.time, command, ratio)?;
                }
            }
            Ok(())
        })
    }

    pub fn split_selection(&mut self) -> Result<()> {
        self.edit("Split clips", |p, f, _| {
            let ids = p.split(&f.source, &f.selected, f.time)?;
            f.select(ids);
            Ok(())
        })
    }

    pub fn trim_selection(&mut self, edge: Edge) -> Result<()> {
        self.edit("Trim clips", |p, f, _| {
            p.edit_timing(&f.source, &f.selected, TimingEdit::TrimTo(edge, f.time))
        })
    }

    pub fn fit_duration(&mut self) -> Result<()> {
        self.edit("Fit duration", |p, f, _| {
            let ticks = p.fit_source(&f.source)?;
            p.set_duration(&f.source, ticks, false)
        })
    }

    pub fn reorder_selection(&mut self, dir: i32) -> Result<()> {
        self.edit("Reorder layers", |p, f, _| {
            let sc = p.source_mut(&f.source)?;
            let first = sc
                .layers
                .iter()
                .position(|r| f.selected.contains(&r.id))
                .context("Select an object")?;
            let last = sc
                .layers
                .iter()
                .rposition(|r| f.selected.contains(&r.id))
                .context("Select an object")?;
            let index = if dir < 0 {
                first.saturating_sub(1).max(1)
            } else {
                last + 2
            };
            let before = sc.layers.get(index).map(|x| x.id.clone());
            if before.as_ref().is_some_and(|v| f.selected.contains(v)) {
                return Ok(());
            }
            sc.reorder(&f.selected, before.as_deref())
        })
    }

    pub fn apply_grade(&mut self, target: String, preset: String) -> Result<()> {
        self.edit("Apply color grade", |p, f, lib| {
            let layer = p.source_mut(&f.source)?.layer_mut(&target)?;
            layer.editable()?;
            layer.grade(lib, &preset, f.time)
        })
    }

    pub fn add_effect_to_selection(&mut self, code: String) -> Result<()> {
        let id = self.focus.primary();
        let time = self.focus.time;
        let sc = self.scene()?;
        let owner = match sc.layer(id) {
            Some(l) if l.effect() => sc.effect_owner(l, time),
            Some(l) if l.receives_fx() => &l.id,
            _ => "",
        }
        .to_string();
        self.add_effect(&owner, &code)?;
        Ok(())
    }

    pub fn remove_effect(&mut self, key: String) -> Result<()> {
        self.edit("Remove effect", |p, f, _| {
            let sc = p.source_mut(&f.source)?;
            let fx = sc.layer(&key).context("Effect not found")?;
            let owner = sc.effect_owner(fx, f.time).to_owned();
            sc.remove_layers(&[key])?;
            f.select(vec![owner]);
            Ok(())
        })
    }

    pub fn place_selection(&mut self, world: bool) -> Result<()> {
        self.edit("Change placement", |p, f, _| {
            p.place_layers(&f.source, &f.selected, world)
        })
    }

    pub fn animate_selection(&mut self, code: String) -> Result<()> {
        self.edit("Apply animation", |p, f, lib| {
            let sc = p.source_mut(&f.source)?;
            for lid in &f.selected {
                sc.layer_mut(lid)?.motion(lib, &code, f.time, 30)?;
            }
            Ok(())
        })
    }

    pub fn set_typeface(&mut self, asset_id: Option<&str>, name: &str) -> Result<()> {
        self.edit("Change font", |p, f, _| {
            let face = asset_id
                .map(|asset| {
                    p.asset(asset)
                        .cloned()
                        .context("The selected font is no longer in this project")
                })
                .transpose()?;
            p.source_mut(&f.source)?
                .layer_mut(f.primary())?
                .set_face(face.as_ref(), name)
        })
    }
}
