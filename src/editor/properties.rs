// SPDX-License-Identifier: MPL-2.0
//! Property and key edits shared with desktop gestures and command handlers.
use super::*;
impl Editor {
    /// A field edit also applies to matching channels of selected, unlocked
    /// layers. Material slot names belong to one model. Scrubbing supplies a
    /// delta from the gesture baseline. Typing supplies an absolute value.
    pub fn change_selection_value(&mut self, layer: &str, k: &str, value: f64, relative: bool) -> Result<()> {
        let op = |p: &mut Project, f: &mut Focus| {
            let multi =
                !k.starts_with("mat_") && f.selected.len() > 1 && f.selected.iter().any(|id| id == layer);
            let apply = |p: &mut Project, id: &str| -> Result<()> {
                if p.source(&f.source)
                    .and_then(|sc| sc.layer(id))
                    .is_some_and(|row| row.prop(k).is_some() && !row.locked)
                {
                    edit_value(p, f, id, k, value, relative, false)?;
                }
                Ok(())
            };
            if multi {
                for id in &f.selected {
                    apply(p, id)?;
                }
            } else {
                apply(p, layer)?;
            }
            Ok(())
        };
        if relative {
            self.gesture(op)
        } else {
            self.edit("Set value", |p, f, _| op(p, f))
        }
    }

    pub fn set_value(&mut self, id: &str, k: &str, val: f64, force: bool) -> Result<()> {
        self.edit("Set property", |p, f, _| {
            edit_value(p, f, id, k, val, false, force)
        })
    }

    pub fn toggle(&mut self, id: &str, k: &str) -> Result<()> {
        self.edit("Toggle keyframe", |p, f, _| {
            let property = p.source_mut(&f.source)?.layer_mut(id)?.prop_mut(k)?;
            ensure!(property.kind != "text", "Change text on separate layers");
            property.track.toggle(f.time)?;
            f.channel = k.to_string();
            f.keys.clear();
            Ok(())
        })
    }
}
pub fn edit_value(
    p: &mut Project,
    f: &Focus,
    id: &str,
    property: &str,
    value: f64,
    relative: bool,
    force: bool,
) -> Result<()> {
    let sc = p.source_mut(&f.source)?;
    let layer = sc.layer_mut(id)?;
    let track = layer.prop_mut(property)?;
    let keys = f
        .keys
        .iter()
        .filter(|k| k.layer == id && k.property == property)
        .map(|k| k.time)
        .collect::<Vec<_>>();
    if !keys.is_empty() && !force {
        ensure!(value.is_finite(), "Enter a finite number");
        let mut delta = value;
        if relative && track.min < track.max {
            if matches!(track.kind.as_str(), "integer" | "enum" | "toggle" | "choice") {
                delta = delta.round()
            }
            // Preserve the spacing of poses. A limit on any selected key stops the whole drag.
            let (min, max) = keys
                .iter()
                .fold((f64::NEG_INFINITY, f64::INFINITY), |(lo, hi), &t| {
                    let current = track.at(t);
                    (lo.max(track.min - current), hi.min(track.max - current))
                });
            ensure!(min <= max, "Selected keys exceed the range of this property");
            delta = delta.clamp(min, max);
        }
        for t in keys {
            let next = if relative { track.at(t) + delta } else { value };
            track.set(t, next, true)?
        }
    } else {
        let next = if relative { track.at(f.time) + value } else { value };
        track.set(f.time, next, force)?
    }
    Ok(())
}
