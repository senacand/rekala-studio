// SPDX-License-Identifier: MPL-2.0
//! Shared command layout for pointer interaction, keyboard shortcuts and MCP.
mod controls;
pub mod guide_image;
pub mod guides;
pub mod inspector;
mod workspace;
pub use controls::{CacheAction, CacheBudget, PropertyView, TrackFilter, TrackView};
pub use workspace::{LibraryTab, TOOL_KEYS, tool_for, tool_key};

use crate::{
    editor::{Editor, Workspace},
    geometry::Lens,
    model::{Layer, arr, n, s},
};
use anyhow::{Result, ensure};
use glam::Vec3;
use serde_json::Value;

#[derive(PartialEq, Eq, Clone, Copy, Default)]
pub enum Transform {
    #[default]
    Move,
    Rotate,
    Scale,
    Aim,
    Lens,
    Direction,
    Adjust,
}
impl Transform {
    pub fn id(self) -> &'static str {
        match self {
            Self::Move => "move",
            Self::Scale => "scale",
            Self::Rotate => "rotate",
            Self::Aim => "aim",
            Self::Lens => "lens",
            Self::Direction => "direction",
            Self::Adjust => "adjust",
        }
    }
}

/// Shared stable IDs and labels for the toolbar, preferences and MCP.
pub const GUIDE_NAMES: [(&str, &str); 14] = [
    ("safe", "Safe margins"),
    ("thirds", "Rule of thirds"),
    ("center", "Center lines"),
    ("golden", "Golden ratio"),
    ("tiktok", "TikTok"),
    ("reels", "Instagram Reels"),
    ("shorts", "YouTube Shorts"),
    ("combined", "All platforms"),
    ("grid", "Grid"),
    ("action", "Action safe"),
    ("square", "Square"),
    ("portrait", "Portrait 4:5"),
    ("vertical", "Vertical 9:16"),
    ("cinema", "Cinema 2.39:1"),
];
pub fn guide_label(name: &str) -> &'static str {
    let name = match name {
        "Title safe" => "safe",
        "Center cross" => "center",
        "Reels" => "reels",
        "Shorts" => "shorts",
        "Combined" => "combined",
        other => other,
    };
    GUIDE_NAMES
        .iter()
        .find(|(id, label)| *id == name || *label == name)
        .map_or("Safe margins", |v| v.1)
}
pub fn guide_code(name: &str) -> &str {
    GUIDE_NAMES.iter().find(|v| v.1 == name).map_or(name, |v| v.0)
}

/// A keyboard slot shared by the desktop, shortcut help and MCP.
/// Presentation (glyph, layout, selection style) belongs to the UI.
#[derive(Clone, Copy)]
pub struct Tool {
    pub mode: Transform,
    pub hint: &'static str,
}
impl Tool {
    pub const fn new(mode: Transform, hint: &'static str) -> Self {
        Self { mode, hint }
    }
}

const MOVE: Tool = Tool::new(Transform::Move, "Move");
const DEFAULT: &[Tool] = &[
    MOVE,
    Tool::new(Transform::Rotate, "Rotate"),
    Tool::new(
        Transform::Scale,
        "Scale along local axes or drag the center to scale uniformly",
    ),
];
const CAMERA: &[Tool] = &[
    MOVE,
    Tool::new(Transform::Aim, "Aim the camera"),
    Tool::new(Transform::Lens, "Camera field of view"),
];
const AIM: Tool = Tool::new(Transform::Direction, "Aim with the target handle");
const SUN: &[Tool] = &[MOVE, AIM, Tool::new(Transform::Adjust, "Intensity")];
const SPOT: &[Tool] = &[
    MOVE,
    AIM,
    Tool::new(Transform::Adjust, "Range, intensity and beam"),
];
const POINT: &[Tool] = &[
    MOVE,
    Tool::new(Transform::Direction, "Drag the target to switch to Spot"),
    Tool::new(Transform::Adjust, "Intensity and range"),
];
const CUSTOM: &[Tool] = &[
    DEFAULT[0],
    DEFAULT[1],
    DEFAULT[2],
    Tool::new(Transform::Adjust, "Object controls"),
];
/// F1 can be opened before there is a selection. Use the general-purpose tools then.
pub fn default_tool_hint(slot: usize) -> &'static str {
    CUSTOM.get(slot).map_or("Object tool", |tool| tool.hint)
}
pub fn adjustment_keys(l: &Layer, t: i32) -> Vec<&str> {
    if l.kind == "directional" {
        vec!["intensity"]
    } else if l.light() {
        if l.f("beam", t, if l.kind == "spot" { 1. } else { 0. }) > 0.5 {
            vec!["radius", "intensity", "coneAngle", "coneSoft"]
        } else {
            vec!["intensity", "radius"]
        }
    } else {
        l.order
            .iter()
            .filter_map(|k| {
                l.prop(k)
                    .filter(|p| matches!(s(&p.meta, "handle"), "slider" | "radius" | "x" | "y" | "z"))
                    .map(|_| k.as_str())
            })
            .collect()
    }
}
pub fn layout(e: &Editor) -> &'static [Tool] {
    let Some(l) = e
        .current()
        .filter(|l| l.world() && e.focus.workspace == Workspace::World)
    else {
        return &[];
    };
    match l.kind.as_str() {
        "camera" => CAMERA,
        "directional" => SUN,
        "point" | "spot" => {
            if l.f("beam", e.focus.time, if l.kind == "spot" { 1. } else { 0. }) > 0.5 {
                SPOT
            } else {
                POINT
            }
        }
        _ if !adjustment_keys(l, e.focus.time).is_empty() => CUSTOM,
        _ => DEFAULT,
    }
}
pub fn shortcuts(e: &Editor) -> Vec<String> {
    TOOL_KEYS
        .iter()
        .zip(layout(e))
        .map(|(key, tool)| format!("{key} {}", tool.hint))
        .collect()
}
/// A review camera and an interactive 3D view accept the same pose.
pub fn input_pose(a: &Value) -> Result<Lens> {
    let point = |k: &str| -> Result<Vec3> {
        let v = arr(a, k);
        ensure!(v.len() == 3, "Specify both eye and aim as [x,y,z]");
        let xyz: Vec3 = serde_json::from_value(a[k].clone())?;
        ensure!(
            xyz.is_finite() && xyz.abs().max_element() < 1e6,
            "Invalid coordinates"
        );
        Ok(xyz)
    };
    let eye = point("eye")?;
    let target = point("aim")?;
    ensure!(eye.distance_squared(target) > 1e-9, "Eye and aim must differ");
    Ok(Lens {
        eye,
        target,
        fov: n(a, "fov", 45.).clamp(1., 170.) as f32,
        roll: n(a, "roll", 0.) as f32,
        ..Default::default()
    })
}

/// Projecting an axis gives a fractional linear map in perspective.
/// The first result is world units per logical pixel at the grab point.
/// The second tracks the change of camera-space depth per world unit.
pub fn axis_gain(lens: Lens, origin: glam::Vec3, vector: glam::Vec3, height: f32) -> (f32, f32) {
    let from_lens = origin - lens.eye;
    let depth = from_lens.dot(lens.forward()).max(0.0001);
    let z = vector.dot(lens.forward()) / depth;
    let projected = (vector - from_lens * z)
        .length()
        .max(0.18 * vector.length())
        .max(1e-8);
    let per_px = depth * 2. * (lens.fov.to_radians() * 0.5).tan() / height.max(1.);
    (per_px / projected, z)
}
pub fn axis_distance(pixels: f32, gain: f32, z: f32) -> f32 {
    let d = pixels * gain;
    d / (1. - d * z).max(0.12)
}
#[cfg(test)]
mod axis_tests {
    use super::*;
    use anyhow::Context;
    use glam::Vec3;
    #[test]
    fn dragging_an_oblique_axis_follows_the_cursor() -> Result<()> {
        let camera = Lens {
            eye: Vec3::new(-2., 1., -4.),
            target: Vec3::ZERO,
            ..Default::default()
        };
        let at = Vec3::new(1., 0.25, 0.2);
        for axis in [Vec3::X, Vec3::Y * 0.52, Vec3::Z * 2.] {
            let (gain, z) = axis_gain(camera, at, axis, 800.);
            let a = camera.project(1., at).context("pivot")?;
            for d in [-0.4f32, 0.04, 0.5] {
                let b = camera.project(1., at + axis * d).context("tip")?;
                let dragged = axis_distance(a.distance(b) * 800. * d.signum(), gain, z);
                assert!((dragged - d).abs() < 0.0001, "{axis}, {d} projected to {dragged}");
            }
        }
        Ok(())
    }
    #[test]
    fn end_on_does_not_divide_by_zero() {
        let lens = Lens::default();
        let (gain, z) = axis_gain(lens, lens.target, lens.forward(), 300.);
        for x in [-1000., 0., 1000.] {
            assert!(axis_distance(x, gain, z).is_finite());
        }
    }
}
