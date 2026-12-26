// SPDX-License-Identifier: MPL-2.0
//! Selection transforms use scene units in the world and half-frame heights on
//! canvas. Camera and feed rectangles are stored as fractions of the output.
use crate::{model::*, timeline::Cut};
use anyhow::{Context, Result, ensure};
use glam::{DQuat, DVec3, EulerRot};
use serde_json::json;
use std::sync::Arc;

// A visual transition composites canvas textures. Projecting a clip removes
// that texture from the stack, even when both clips become planes.
pub(crate) fn check_projection(layer: &Layer, cuts: &[Cut]) -> Result<()> {
    ensure!(
        !cuts.iter().any(|cut| cut.includes(&layer.id)),
        "Remove the canvas transition on {} before placing it in 3D, or place the containing Scene in 3D.",
        layer.name
    );
    Ok(())
}

impl Project {
    /// Placement is a group edit. Check every member before touching any layer.
    pub fn place_layers(&mut self, sid: &str, ids: &[String], world: bool) -> Result<()> {
        ensure!(!ids.is_empty(), "Choose layers to place");
        let sc = self.source(sid).context("Select a Scene or Set")?;
        ensure!(world || !sc.is_set, "A Set only supports 3D placement");
        let cuts = if world { self.cuts() } else { Vec::new() };
        for id in ids {
            let layer = sc.layer(id).context("Layer missing")?;
            layer.check_placeable()?;
            if world && layer.canvas() {
                check_projection(layer, &cuts)?;
            }
        }
        let sc = self.source_mut(sid)?;
        for id in ids {
            let layer = sc.layer_mut(id)?;
            if layer.world() != world {
                layer.place(world)?;
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Change {
    pub canvas: bool,
    pub individual: bool,
    pub delta: DVec3,
    pub degrees: DVec3,
    pub factor: f64,
}
impl Default for Change {
    fn default() -> Self {
        Self {
            canvas: false,
            individual: false,
            delta: DVec3::ZERO,
            degrees: DVec3::ZERO,
            factor: 1.,
        }
    }
}
impl Layer {
    /// Keep the source pixel at `from` under `to` as the crop changes.
    /// The points are local UVs in the full, untrimmed output rectangle. Using
    /// the inverse canvas transform accounts for aspect, roll and existing crop.
    pub fn reframe(&mut self, t: i32, from: glam::DVec2, to: glam::DVec2, ratio: f64) -> Result<()> {
        ensure!(
            self.camera_rect() && !self.locked,
            "Select an unlocked camera or camera feed"
        );
        ensure!(
            ratio.is_finite() && ratio > 0. && from.is_finite() && to.is_finite(),
            "Invalid camera framing"
        );
        let [u, v, z] = ["outU", "outV", "outSpan"].map(|k| self.rect_key(k));
        let channel = self.prop(z).context("This output has no zoom control")?;
        let span = channel.at(t);
        ensure!(
            span.is_finite()
                && span > 0.
                && channel.min.is_finite()
                && channel.max.is_finite()
                && channel.min <= channel.max,
            "Invalid zoom limits"
        );
        let next = (span * ratio).clamp(channel.min, channel.max);
        let dir = glam::DVec2::new(
            if self.v(self.rect_key("outFlip"), t, 0.) > 0.5 {
                -1.
            } else {
                1.
            },
            -1.,
        );
        let delta = ((from - 0.5) * span - (to - 0.5) * next) * dir;
        let moves = [(u, delta.x), (v, delta.y), (z, next - span)];
        for (key, d) in moves {
            if d.abs() < 1e-8 {
                continue;
            }
            let c = self.prop(key).with_context(|| format!("Missing {key}"))?;
            ensure!(!c.track.locked, "Unlock {} to reframe", c.label);
        }
        for (key, d) in moves {
            if d.abs() >= 1e-8 {
                self.set(key, t, self.v(key, t, 0.) + d)?;
            }
        }
        Ok(())
    }
    pub fn camera_rect(&self) -> bool {
        matches!(self.kind.as_str(), "feed" | "camera")
    }
    pub fn rect_key(&self, k: &'static str) -> &'static str {
        if self.kind != "feed" {
            return k;
        }
        match k {
            "outX" => "x",
            "outY" => "y",
            "outWidth" => "width",
            "outHeight" => "height",
            "outRz" => "rz",
            "outOpacity" => "opacity",
            "outClipLeft" => "clipLeft",
            "outClipRight" => "clipRight",
            "outClipTop" => "clipTop",
            "outClipBottom" => "clipBottom",
            "outSpan" => "span",
            "outFlip" => "flip",
            "outU" => "u",
            "outV" => "v",
            _ => k,
        }
    }
    fn position(&self, at: i32, canvas: bool, ratio: f64) -> DVec3 {
        if canvas && self.camera_rect() {
            DVec3::new(
                (self.v(self.rect_key("outX"), at, 0.5) - 0.5) * ratio * 2.,
                (self.v(self.rect_key("outY"), at, 0.5) - 0.5) * 2.,
                0.,
            )
        } else {
            DVec3::new(self.v("x", at, 0.), self.v("y", at, 0.), self.v("z", at, 0.))
        }
    }
    pub fn point_light(&self, t: i32) -> bool {
        matches!(self.kind.as_str(), "point" | "spot")
            && self.f("beam", t, if self.kind == "spot" { 1. } else { 0. }) < 0.5
    }
    pub fn aim_target_for(&self, from: &str, t: i32) -> bool {
        self.id != from && self.world() && self.prop("x").is_some() && t >= self.start && t < self.end()
    }
    pub fn aim_at(&mut self, at: i32, goal: glam::Vec3) -> Result<()> {
        self.editable()?;
        if self.kind == "camera" {
            for (k, x) in ["aimX", "aimY", "aimZ"].into_iter().zip(goal.to_array()) {
                self.set(k, at, x.into())?;
            }
        } else {
            ensure!(self.light(), "Select a light or camera");
            let dir = goal - self.xyz(at);
            ensure!(
                dir.is_finite() && dir.length_squared() > 1e-7,
                "Move the light away from the target first"
            );
            if self.kind != "directional" && self.point_light(at) {
                self.set("beam", at, 1.)?;
            }
            // Preserve full turns on animated lights. At the poles yaw is
            // undefined, so keep its last authored value.
            let horizontal = dir.x.hypot(dir.z);
            let pitch = (-dir.y).atan2(horizontal).to_degrees();
            let yaw = if horizontal < 1e-5 {
                self.f("ry", at, 0.)
            } else {
                dir.x.atan2(dir.z).to_degrees()
            };
            for (key, angle) in [("rx", pitch), ("ry", yaw)] {
                let old = self.v(key, at, 0.);
                let near = old + (f64::from(angle) - old + 180.).rem_euclid(360.) - 180.;
                let within = if near > 3600. {
                    near - 360.
                } else if near < -3600. {
                    near + 360.
                } else {
                    near
                };
                self.set(key, at, within)?;
            }
        }
        Ok(())
    }
    pub fn crop(&mut self, at: i32, bounds: [f64; 4]) -> Result<()> {
        ensure!(
            bounds[0] < bounds[2] && bounds[1] < bounds[3] && bounds.iter().all(|v| (0.0..=1.).contains(v)),
            "Use left, top, right, bottom in the range 0–1"
        );
        let keys = if self.kind == "camera" {
            ["outClipLeft", "outClipTop", "outClipRight", "outClipBottom"]
        } else {
            ["clipLeft", "clipTop", "clipRight", "clipBottom"]
        };
        for (k, x) in keys.into_iter().zip(bounds) {
            self.set(k, at, x)?;
        }
        Ok(())
    }
    pub fn adjust_layout(&mut self, at: i32, mode: &str, aspect: f64) -> Result<()> {
        ensure!(self.canvas(), "Select a 2D layer or camera");
        let camera = self.camera_rect();
        let mut set = |normal, output, value| {
            let key = if camera { self.rect_key(output) } else { normal };
            if self.prop(key).is_some() {
                self.set(key, at, value)?;
            }
            Ok::<(), anyhow::Error>(())
        };
        if matches!(mode, "fit" | "fill" | "center") {
            let middle = if camera { 0.5 } else { 0. };
            set("x", "outX", middle)?;
            set("y", "outY", middle)?;
        }
        if matches!(mode, "fit" | "fill" | "level") {
            if !camera {
                for k in ["rx", "ry", "z"] {
                    set(k, k, 0.)?;
                }
            }
            set("rz", "outRz", 0.)?;
        }
        if matches!(mode, "fit" | "fill") {
            let val = |k: &'static str, o, d| self.v(if camera { self.rect_key(o) } else { k }, at, d);
            let w = val("width", "outWidth", 1.)
                * (val("clipRight", "outClipRight", 1.) - val("clipLeft", "outClipLeft", 0.));
            let h = val("height", "outHeight", 1.)
                * (val("clipBottom", "outClipBottom", 1.) - val("clipTop", "outClipTop", 0.));
            ensure!(w > 0. && h > 0., "Empty crop");
            let (x, y) = if camera {
                (1. / w, 1. / h)
            } else {
                (2. * aspect / w, 2. / h)
            };
            let factor = if mode == "fit" { x.min(y) } else { x.max(y) };
            if camera {
                for key in ["outWidth", "outHeight"] {
                    let k = self.rect_key(key);
                    self.set(k, at, self.v(k, at, 1.) * factor)?;
                }
            } else {
                self.set("scale", at, factor)?;
            }
        }
        if matches!(mode, "flipX" | "flipY") {
            let k = if camera && mode == "flipX" {
                self.rect_key("outFlip")
            } else {
                mode
            };
            self.set(k, at, if self.v(k, at, 0.) > 0.5 { 0. } else { 1. })?;
        }
        Ok(())
    }
}
impl Source {
    /// One edit at the playhead, not a constraint on the target.
    pub fn point_at(&mut self, from: &str, target: &str, t: i32) -> Result<()> {
        let goal = self
            .layer(target)
            .filter(|r| r.aim_target_for(from, t))
            .context("Choose another 3D object at the current frame")?
            .xyz(t);
        let lamp = self.layer_mut(from)?;
        ensure!(
            t >= lamp.start && t < lamp.end(),
            "Move the playhead inside the layer first"
        );
        lamp.aim_at(t, goal)
    }
    pub fn camera_for<'a>(&'a self, l: &'a Layer, t: i32) -> Option<&'a str> {
        if l.kind == "feed"
            && !l.source.is_empty()
            && l.prop("source").is_none_or(|v| v.track.keys.is_empty())
        {
            return Some(&l.source);
        }
        let key = if l.kind == "feed" { "source" } else { "inCamera" };
        let slot = l.v(key, t, 0.).round() as usize;
        if slot == 0 {
            return None;
        }
        if let Some(id) = arr(&self.meta, "feeds").get(slot).and_then(|x| x.as_str()) {
            return self.layer(id).filter(|r| r.kind == "camera").map(|_| id);
        }
        self.layers
            .iter()
            .filter(|v| v.kind == "camera")
            .nth(slot - 1)
            .map(|r| r.id.as_str())
    }
    pub fn stack(&mut self, id: &str, camera: &str, anchor: &str, offset: i32, at: i32) -> Result<()> {
        self.layer(id).context("The layer is missing")?.editable()?;
        if !anchor.is_empty() {
            self.layer(anchor)
                .context("Choose a mesh in this Scene")?
                .editable()?;
        }
        self.bind_order();
        let slot = if camera.is_empty() {
            0
        } else {
            ensure!(
                self.layer(camera).is_some_and(|l| l.kind == "camera"),
                "Select a camera in this Scene"
            );
            arr(&self.meta, "feeds")
                .iter()
                .position(|id| id == camera)
                .context("Missing camera slot")?
        };
        let z = if !anchor.is_empty() {
            ensure!(slot > 0, "Choose a camera first");
            let top = self
                .layers
                .iter()
                .filter(|l| l.world() && l.id != anchor)
                .map(|l| l.f("renderLayer", at, 0.) as i32)
                .max()
                .unwrap_or(0);
            ensure!(top < 32, "No free layer above the existing meshes");
            self.layer_mut(anchor)?
                .set("renderLayer", at, f64::from(top + 1))?;
            top
        } else {
            offset
        };
        let l = self.layer_mut(id)?;
        let c = l.prop_mut("inCamera")?;
        c.max = c.max.max(slot as f64);
        c.set(at, slot as f64, false)?;
        l.set("afterLayer", at, f64::from(z))
    }
    pub fn transform(&mut self, ids: &[String], at: i32, aspect: f64, change: Change) -> Result<()> {
        let Change {
            canvas,
            individual,
            delta,
            degrees,
            factor,
        } = change;
        ensure!(
            aspect.is_finite()
                && aspect > 0.
                && factor.is_finite()
                && factor > 0.
                && delta.is_finite()
                && degrees.is_finite(),
            "Invalid transform"
        );
        ensure!(!ids.is_empty(), "Choose objects to transform");
        ensure!(
            !canvas || (delta.z == 0. && degrees.x == 0. && degrees.y == 0.),
            "Canvas uses X, Y and rotation Z"
        );
        let mut center = DVec3::ZERO;
        for id in ids {
            let l = self.layer(id).context("Unknown layer")?;
            l.editable()?;
            ensure!(
                if canvas { l.canvas() } else { l.world() },
                "Selected layers must use the same space"
            );
            center += l.position(at, canvas, aspect);
        }
        center /= ids.len() as f64;
        let rot = DQuat::from_euler(
            EulerRot::YXZ,
            degrees.y.to_radians(),
            degrees.x.to_radians(),
            degrees.z.to_radians(),
        );
        for id in ids {
            let row = self.layer_mut(id)?;
            let old = row.position(at, canvas, aspect);
            let pivot = if individual { old } else { center };
            let position = pivot + rot * (old - pivot) * factor + delta;
            let rect = canvas && row.camera_rect();
            let is_cam = row.kind == "camera";
            let mut update = |k: &str, x: f64| -> Result<()> {
                if row.prop(k).is_some() && (row.v(k, at, 0.) - x).abs() > 1e-9 {
                    row.set(k, at, x)?;
                }
                Ok(())
            };
            if rect {
                let names = if is_cam { ["outX", "outY"] } else { ["x", "y"] };
                update(names[0], position.x / (aspect * 2.) + 0.5)?;
                update(names[1], position.y / 2. + 0.5)?;
                for key in ["outWidth", "outHeight"] {
                    let k = row.rect_key(key);
                    if factor != 1. {
                        row.set(k, at, row.v(k, at, 1.) * factor)?;
                    }
                }
                if degrees.z != 0. {
                    let k = row.rect_key("outRz");
                    row.set(k, at, row.v(k, at, 0.) + degrees.z)?;
                }
            } else {
                for (k, x) in ["x", "y", "z"].into_iter().zip(position.to_array()) {
                    update(k, x)?;
                }
                if row.kind == "camera" {
                    let target = DVec3::new(
                        row.v("aimX", at, 0.),
                        row.v("aimY", at, 0.),
                        row.v("aimZ", at, 0.),
                    );
                    let goal = pivot + rot * (target - pivot) * factor + delta;
                    for (k, v) in ["aimX", "aimY", "aimZ"].into_iter().zip(goal.to_array()) {
                        if row.v(k, at, 0.) != v {
                            row.set(k, at, v)?;
                        }
                    }
                } else {
                    for (k, v) in ["rx", "ry", "rz"].into_iter().zip(degrees.to_array()) {
                        if v != 0. {
                            row.set(k, at, row.v(k, at, 0.) + v)?;
                        }
                    }
                    if factor != 1. && row.prop("scale").is_some() {
                        row.set("scale", at, row.v("scale", at, 1.) * factor)?;
                    }
                }
            }
        }
        Ok(())
    }
    /// Rebuild the camera menus without renumbering saved keyframes.
    /// Split a camera without breaking layers routed into it. Leave existing
    /// choices before the cut untouched and follow later routing keys by ID.
    pub(crate) fn split_routes(
        &mut self,
        tails: &std::collections::BTreeMap<String, String>,
        at: i32,
    ) -> Result<()> {
        if !self
            .layers
            .iter()
            .any(|l| l.kind == "camera" && tails.contains_key(&l.id))
        {
            return Ok(());
        }
        self.camera_choices();
        let feeds = arr(&self.meta, "feeds");
        let slot = |id: &str| feeds.iter().position(|v| v == id).map(|x| x as f64);
        let moved = |x: f64| {
            feeds
                .get(x.round() as usize)
                .and_then(|i| i.as_str())
                .and_then(|id| tails.get(id))
                .and_then(|id| slot(id))
        };
        for row in &mut self.layers {
            let feed = row.kind == "feed";
            let field = if feed { "source" } else { "inCamera" };
            let Some(p) = row.prop(field) else { continue };
            let current = if feed && p.track.keys.is_empty() {
                slot(&row.source).unwrap_or(p.at(at))
            } else {
                p.at(at)
            };
            let after = moved(current);
            if after.is_none()
                && !p
                    .track
                    .keys
                    .iter()
                    .any(|k| k.frame > at && moved(k.value).is_some())
            {
                continue;
            }
            ensure!(
                !row.locked && !p.track.locked,
                "Unlock {} to split its camera",
                row.name
            );
            let c = Arc::make_mut(row).prop_mut(field)?;
            let tr = &mut c.track;
            tr.hold = true;
            for k in tr.keys.iter_mut().filter(|k| k.frame > at) {
                if let Some(v) = moved(k.value) {
                    k.value = v;
                }
            }
            if let Some(target) = after {
                if tr.keys.first().is_none_or(|k| k.frame >= at) && at > 0 {
                    tr.set(0, current, true)?;
                }
                tr.set(at, target, true)?;
            }
        }
        Ok(())
    }
    pub fn camera_choices(&mut self) {
        self.bind_order();
        self.initialize_links();
        let labels = arr(&self.meta, "feeds")
            .iter()
            .enumerate()
            .map(|(i, v)| {
                if i == 0 {
                    "Canvas".to_string()
                } else {
                    v.as_str()
                        .and_then(|id| self.layer(id))
                        .map_or("Missing camera".to_string(), |l| l.name.clone())
                }
            })
            .collect::<Vec<_>>();
        for r in &mut self.layers {
            let k = if r.kind == "feed" { "source" } else { "inCamera" };
            let Some(c) = r.prop(k) else { continue };
            if c.choices().iter().zip(&labels).all(|(v, x)| v == x) && c.choices().len() == labels.len() {
                continue;
            }
            let Some(c) = Arc::make_mut(r).props.get_mut(k) else {
                continue;
            };
            c.max = (labels.len().saturating_sub(1) as f64).max(c.min);
            Arc::make_mut(&mut c.meta)["options"] = json!(labels);
        }
    }
}
