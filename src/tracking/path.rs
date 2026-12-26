// SPDX-License-Identifier: MPL-2.0
//! Convert original source UVs to canvas coordinates before stabilization or following.
use super::*;
use crate::{animation::Key, render::source_point};
use std::collections::BTreeSet;
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Method {
    Follow,
    Lock,
    Smooth,
    Center,
}
impl Method {
    pub fn parse(name: &str) -> Result<Self> {
        match name {
            "followVideo" => Ok(Self::Follow),
            "lockVideo" => Ok(Self::Lock),
            "smoothVideo" => Ok(Self::Smooth),
            "anchorEffect" => Ok(Self::Center),
            _ => bail!("Unknown tracking method"),
        }
    }
}
#[derive(Clone, Copy)]
pub struct Binding {
    pub x: &'static str,
    pub y: &'static str,
    normalized: bool,
    follow: bool,
}
impl Binding {
    const POSITION: Self = Self {
        x: "x",
        y: "y",
        normalized: false,
        follow: false,
    };
    pub fn effect(l: &Layer) -> Option<Self> {
        let b = match s(&l.meta, "effectType") {
            "pack_neonEcho" => Self {
                x: "param_irisX",
                y: "param_irisY",
                follow: true,
                ..Self::POSITION
            },
            "pack_heartBurst" | "pack_lockOn" => Self {
                x: "param_x",
                y: "param_y",
                follow: true,
                ..Self::POSITION
            },
            "pack_peephole" => Self {
                x: "param_x",
                y: "param_y",
                ..Self::POSITION
            },
            "kaleido" | "swirl" | "magnify" | "spinBlur" | "prism" | "speedLines" | "comic" | "pulse"
            | "squeeze" | "recursive" | "fold" | "warpSpeed" | "ovalMask" => Self {
                normalized: true,
                ..Self::POSITION
            },
            _ => return None,
        };
        (l.prop(b.x).is_some() && l.prop(b.y).is_some()).then_some(b)
    }
    pub fn animated(self, l: &Layer) -> bool {
        [self.x, self.y]
            .iter()
            .any(|k| l.prop(k).is_some_and(|p| !p.track.keys.is_empty()))
    }
    pub fn color(self, l: &Layer) -> bool {
        self.follow
            && l.prop("param_follow")
                .is_some_and(|p| !p.track.keys.is_empty() || p.track.initial != 0.)
    }
}
impl Scan {
    pub fn centers<'a>(&'a self, sc: &'a Source) -> impl Iterator<Item = (&'a Layer, Binding, &'a str)> + 'a {
        let t = self.scope.local(self.first);
        sc.layers.iter().filter_map(move |l| {
            if !l.effect() || l.locked || !l.visible(t) {
                return None;
            }
            let owner = sc.effect_owner(l, t);
            let parent = sc.layer(owner)?;
            if parent.locked || parent.kind != "output" && owner != self.group {
                return None;
            }
            Some((l.as_ref(), Binding::effect(l)?, owner))
        })
    }
    pub fn canvas_path(&self, l: &Layer) -> Result<Vec<Vec2>> {
        let samples = self.samples().context("Wait until tracking finishes")?;
        ensure!(
            samples.len() >= 2,
            "The feature disappeared. Choose one visible in at least two frames"
        );
        let a = self.scope.local(self.first);
        samples
            .iter()
            .enumerate()
            .map(|(i, v)| source_point(l, a + i as i32, v.uv))
            .collect()
    }
    pub fn apply(&self, e: &mut Editor, id: &str, method: Method, confirm: bool) -> Result<usize> {
        ensure!(
            self.project == e.project.id
                && self.revision == e.revision
                && Scope::current(e)?.path == self.scope.path,
            "Tracking result expired"
        );
        let sc = e.scene()?;
        let [w, h] = sc.dimensions(&e.project);
        let aspect = w as f32 / h.max(1) as f32;
        let src = sc.layer(&self.group).context("Video unavailable")?;
        let dst = sc.layer(id).context("Select a target in the current Scene")?;
        let a = self.scope.local(self.first);
        let b = self.scope.local(self.last());
        let center = method == Method::Center;
        let binding = if center {
            let (_, binding, owner) = self
                .centers(sc)
                .find(|(l, _, _)| l.id == id)
                .context("Select a supported effect on the source video or Scene Output")?;
            ensure!(
                (a..=b).all(|t| sc.effect_owner(dst, t) == owner),
                "The effect changes targets in this range"
            );
            binding
        } else {
            ensure!(
                dst.canvas()
                    && !dst.world()
                    && dst.prop("x").is_some()
                    && dst.prop("y").is_some()
                    && dst.start <= a
                    && dst.end() > b,
                "Select an editable canvas layer covering the measured interval"
            );
            ensure!(
                (id == self.group) == (method != Method::Follow),
                "Stabilize the source or choose another layer to follow the point"
            );
            Binding::POSITION
        };
        ensure!(
            confirm || !self.lost(),
            "Tracking stopped early. Review the last reliable frame and confirm to use this part"
        );
        let color = binding.color(dst);
        ensure!(
            !color || dst.prop("param_follow").is_some_and(|p| p.track.keys.is_empty()),
            "Set Follow color to a constant before tracking"
        );
        ensure!(confirm || !color, "Confirm to turn off Follow color");
        ensure!(
            confirm || !binding.animated(dst),
            "Confirm to combine with position keys or replace effect center keys in this interval"
        );
        let points = self.canvas_path(src)?;
        let mut keys = motion(&points, method);
        let channels = [binding.x, binding.y];
        for (i, pt) in keys.iter_mut().enumerate() {
            if binding.normalized {
                *pt = Vec2::new(0.5 + 0.5 * pt.x / aspect, 0.5 - 0.5 * pt.y)
            }
            for (axis, &name) in channels.iter().enumerate() {
                let p = dst.prop(name).context("Missing coordinates")?;
                ensure!(
                    !p.track.locked && p.track.extra.get("recording").is_none_or(Value::is_null),
                    "Unlock the target coordinate first"
                );
                let v = if center {
                    pt[axis] as f64
                } else {
                    pt[axis] as f64 + p.at(a + i as i32)
                };
                ensure!(
                    v.is_finite() && (p.max <= p.min || v >= p.min && v <= p.max),
                    "Tracked motion exceeds the target limits"
                );
                pt[axis] = v as f32;
            }
        }
        let indices = corners(
            &keys,
            if binding.normalized {
                0.001 / aspect.max(1.)
            } else {
                0.002
            },
        );
        e.edit("Apply motion tracking", |p, f, _| {
            let l = p.source_mut(&f.source)?.layer_mut(id)?;
            if color {
                l.set("param_follow", a, 0.)?
            }
            for (axis, &name) in channels.iter().enumerate() {
                let tr = &mut l.prop_mut(name)?.track;
                tr.keys.retain(|k| k.frame < a || k.frame > b);
                for &i in &indices {
                    let mut k = Key::new(a + i as i32, keys[i][axis] as f64);
                    if k.frame != b {
                        k.ease = "linear".into()
                    }
                    tr.keys.push(k);
                }
                tr.keys.sort_by_key(|k| k.frame);
            }
            f.select(vec![id.into()]);
            f.channel = binding.x.into();
            Ok(indices.len())
        })
    }
}
fn motion(path: &[Vec2], method: Method) -> Vec<Vec2> {
    path.iter()
        .enumerate()
        .map(|(i, &p)| match method {
            Method::Center => p,
            Method::Follow => p - path[0],
            Method::Lock => path[0] - p,
            Method::Smooth => {
                let mut total = Vec2::ZERO;
                let mut weight = 0.;
                for j in -12_i32..=12 {
                    let w = (13 - j.abs()) as f32;
                    total += path[(i as i32 + j).clamp(0, path.len() as i32 - 1) as usize] * w;
                    weight += w;
                }
                total / weight - p
            }
        })
        .collect()
}
/// Preserve time, even where an accelerating point travels in a straight line.
fn corners(points: &[Vec2], limit: f32) -> BTreeSet<usize> {
    let mut keep = BTreeSet::new();
    if points.is_empty() {
        return keep;
    }
    let mut stack = vec![(0, points.len() - 1)];
    keep.extend([0, points.len() - 1]);
    while let Some((a, b)) = stack.pop() {
        let mut high = limit * limit;
        let mut split = None;
        for i in a + 1..b {
            let dist = points[i].distance_squared(points[a].lerp(points[b], (i - a) as f32 / (b - a) as f32));
            if dist > high {
                high = dist;
                split = Some(i);
            }
        }
        if let Some(i) = split {
            keep.insert(i);
            stack.extend([(a, i), (i, b)]);
        }
    }
    keep
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn straight_motion_retains_a_pause() {
        let p = [Vec2::ZERO, Vec2::ZERO, Vec2::X, Vec2::X * 2.];
        assert_eq!(corners(&p, 0.001), BTreeSet::from([0, 1, 3]));
        assert_eq!(motion(&p, Method::Lock)[2], -Vec2::X);
        assert_eq!(motion(&p, Method::Follow)[2], Vec2::X);
    }
}
