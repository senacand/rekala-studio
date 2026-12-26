// SPDX-License-Identifier: MPL-2.0
//! Key edits shared by the timeline, curve inspector, and local assistant.
use crate::{
    animation::{MAX_TICKS, valid_ease},
    editor::Editor,
    model::*,
    timeline::KeyRef,
};
use anyhow::{Context, Result, ensure};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
pub enum KeyEdit {
    Select,
    Move(i32),
    Copy(i32),
    Set(f64),
    Offset(f64),
    Erase,
    Ease(String),
}
/// Move the tracks and their selection together in both drag and command edits.
fn shift_selection(sc: &mut Source, keys: &mut BTreeSet<KeyRef>, delta: i32, copy: bool) -> Result<()> {
    sc.shift_keys(keys, delta, copy)?;
    *keys = std::mem::take(keys)
        .into_iter()
        .map(|mut key| {
            key.time = key.time.saturating_add(delta);
            key
        })
        .collect();
    Ok(())
}

impl Editor {
    /// A drag clamps at the start and uses the gesture's original selection.
    pub fn drag_keys(&mut self, delta: i32, copy: bool) -> Result<()> {
        self.gesture(|p, f| {
            let start = f
                .keys
                .iter()
                .map(|k| k.time)
                .min()
                .context("Select at least one key")?;
            let delta = delta.max(start.saturating_neg());
            if delta == 0 {
                return Ok(());
            }
            shift_selection(p.source_mut(&f.source)?, &mut f.keys, delta, copy)
        })
    }
    pub fn edit_keys(&mut self, keys: BTreeSet<KeyRef>, action: KeyEdit) -> Result<()> {
        ensure!(!keys.is_empty(), "Select at least one key");
        let mut by_track = BTreeMap::<(String, String), BTreeSet<i32>>::new();
        for k in &keys {
            let c = self
                .scene()?
                .layer(&k.layer)
                .and_then(|l| l.prop(&k.property))
                .context("Unknown property")?;
            ensure!(c.track.key(k.time), "No key at {} on {}", k.time, c.track.id);
            by_track
                .entry((k.layer.clone(), k.property.clone()))
                .or_default()
                .insert(k.time);
        }
        let selected = by_track
            .keys()
            .map(|(g, _)| g.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        if matches!(action, KeyEdit::Select) {
            self.focus.select(selected);
            if by_track.len() == 1
                && let Some(k) = keys.first()
            {
                self.focus.channel = k.property.clone();
            }
            self.focus.keys = keys;
            return Ok(());
        }
        self.edit("Edit keys", |p, f, _| {
            let sc = p.source_mut(&f.source)?;
            let mut new = keys;
            match &action {
                KeyEdit::Move(dt) | KeyEdit::Copy(dt) => {
                    ensure!(*dt != 0, "Choose a nonzero time offset");
                    shift_selection(sc, &mut new, *dt, matches!(action, KeyEdit::Copy(_)))?;
                }
                _ => {
                    if matches!(action, KeyEdit::Offset(_) | KeyEdit::Set(_)) {
                        ensure!(by_track.len() == 1, "Choose keys on just one property");
                    }
                    for ((id, k), times) in &by_track {
                        let c = sc.layer_mut(id)?.prop_mut(k)?;
                        ensure!(!c.track.locked, "Property is locked");
                        match &action {
                            KeyEdit::Erase => {
                                c.track.delete_where(f.time, |key| times.contains(&key.frame))?
                            }
                            KeyEdit::Ease(ease) => {
                                ensure!(
                                    valid_ease(ease) && !c.track.hold,
                                    "Choose a continuous property and a valid easing curve"
                                );
                                ensure!(
                                    !c.track.keys.last().is_some_and(|v| times.contains(&v.frame)),
                                    "The last key has no outgoing segment"
                                );
                                for v in &mut c.track.keys {
                                    if times.contains(&v.frame) {
                                        v.ease.clone_from(ease);
                                    }
                                }
                            }
                            KeyEdit::Set(v) | KeyEdit::Offset(v) => {
                                ensure!(
                                    v.is_finite() && !matches!(c.kind.as_str(), "text" | "choice" | "toggle"),
                                    "Choose numeric keys"
                                );
                                for &t in times {
                                    let z = if matches!(action, KeyEdit::Offset(_)) {
                                        c.at(t) + v
                                    } else {
                                        *v
                                    };
                                    c.set(t, z, true)?;
                                }
                            }
                            _ => {}
                        }
                    }
                    if matches!(action, KeyEdit::Erase) {
                        new.clear();
                    }
                }
            }
            f.select(selected);
            f.keys = new;
            if by_track.len() == 1
                && let Some(k) = f.keys.first()
            {
                f.channel = k.property.clone();
            }
            Ok(())
        })
    }
}
impl Layer {
    pub fn set_color(&mut self, k: &str, t: i32, rgb: [u8; 3]) -> Result<()> {
        let (prefix, suffixes) = [
            ["red", "green", "blue"],
            ["Red", "Green", "Blue"],
            ["r", "g", "b"],
            ["R", "G", "B"],
        ]
        .into_iter()
        .find_map(|set| {
            set.iter()
                .find_map(|part| k.strip_suffix(part))
                .map(|prefix| (prefix, set))
        })
        .context("Select an RGB component")?;
        for (key, ch) in suffixes.iter().zip(rgb) {
            self.set(&format!("{prefix}{key}"), t, f64::from(ch) / 255.)?;
        }
        Ok(())
    }
    pub fn reset_property(&mut self, k: &str) -> Result<()> {
        let c = self.prop_mut(k)?;
        ensure!(!c.track.locked, "Property is locked");
        c.track.initial = n(&c.meta, "start", n(&c.meta, "value", 0.));
        c.track.text = s(&c.meta, "text").into();
        c.track.keys.clear();
        let curve = s(&c.meta, "curve");
        if valid_ease(curve) {
            c.track.curve = curve.into();
        }
        ensure!(c.track.initial.is_finite(), "Invalid default value");
        Ok(())
    }
    pub fn freeze(&mut self, k: &str, t: i32) -> Result<()> {
        ensure!(t.unsigned_abs() <= MAX_TICKS as u32, "Invalid freeze time");
        let c = self.prop_mut(k)?;
        let v = c.at(t);
        c.track.delete_where(t, |_| true)?;
        c.track.initial = v;
        Ok(())
    }
}
