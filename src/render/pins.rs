// SPDX-License-Identifier: MPL-2.0
//! Weighted rigid moving least squares for artwork. The lookup grid and coverage
//! are reused during scrubs. Picking and GPU draws see exactly the same triangles.
use super::*;
use crate::{
    geometry::{Geometry, Mesh, Vertex},
    puppet::Pin,
};
use glam::{Vec2, Vec3};
#[derive(Default)]
pub(super) struct Library(HashMap<String, Arc<Grid>>);
struct Grid {
    columns: usize,
    pins: Vec<Pin>,
    aspect: f32,
    size: Vec2,
    uv: Vec<Vec2>,
    faces: Vec<[usize; 3]>,
    metric: Vec<Vec2>,
    dist: Vec<f32>,
    weights: Vec<f32>,
    covered: Option<Vec<bool>>,
}
#[derive(Clone, Copy)]
struct Handle {
    start: Vec2,
    goal: Vec2,
    reach: f32,
    rotate: Vec2,
    stiff: f32,
    z: f32,
}
pub(super) struct Pose {
    grid: Arc<Grid>,
    points: Vec<Vec2>,
    order: Vec<usize>,
}
fn axis(n: f32, pins: &[Pin], x: bool) -> Vec<f32> {
    let count = n.round().clamp(24., 64.) as u32;
    let mut values = (0..=count).map(|i| i as f32 / count as f32).collect::<Vec<_>>();
    values.extend(pins.iter().map(|p| if x { p.u as f32 } else { p.v as f32 }));
    values.sort_by(f32::total_cmp);
    values.dedup();
    values
}
fn distances(index: usize, w: usize, metric: &[Vec2], solid: &[bool]) -> Vec<f32> {
    let mut cost = vec![1e8; metric.len()];
    cost[index] = 0.;
    for pass in 0..6 {
        let flip = pass % 2 == 1;
        for i in 0..metric.len() {
            let j = if flip { metric.len() - 1 - i } else { i };
            let mut relax = |k: usize| {
                let k = if flip { metric.len() - 1 - k } else { k };
                let step = if solid[j] || solid[k] { 1. } else { 12. };
                let c = cost[k] + step * metric[j].distance(metric[k]);
                if c < cost[j] {
                    cost[j] = c;
                }
            };
            if i % w != 0 {
                relax(i - 1)
            }
            if i < w {
                continue;
            }
            relax(i - w);
            if i % w != 0 {
                relax(i - w - 1)
            }
            if i % w + 1 < w {
                relax(i - w + 1)
            }
        }
    }
    cost
}
impl Grid {
    fn new(pins: Vec<Pin>, aspect: f32, image: Option<&image::RgbaImage>) -> Self {
        let r = aspect.clamp(1. / 64., 64.);
        let size = Vec2::new(r.max(1.), (1. / r).max(1.));
        let xs = axis(42. * r, &pins, true);
        let ys = axis(42. / r, &pins, false);
        let w = xs.len();
        let count = w * ys.len();
        let mut uv = Vec::with_capacity(count);
        let mut faces = Vec::with_capacity(2 * count);
        for (j, &y) in ys.iter().enumerate() {
            for (i, &x) in xs.iter().enumerate() {
                let a = j * w + i;
                uv.push(Vec2::new(x, y));
                if i > 0 && j > 0 {
                    faces.extend([[a - w - 1, a - w, a], [a, a - 1, a - w - 1]]);
                }
            }
        }
        let metric = uv.iter().map(|v| *v * size).collect::<Vec<_>>();
        let covered = image.map(|im| {
            uv.iter()
                .map(|p| {
                    let x = ((p.x * im.width() as f32) as u32).min(im.width().saturating_sub(1));
                    let y = ((p.y * im.height() as f32) as u32).min(im.height().saturating_sub(1));
                    im.get_pixel_checked(x, y).is_some_and(|px| px[3] > 24)
                })
                .collect::<Vec<_>>()
        });
        let mut dist = vec![0.; count * pins.len()];
        let mut weights = dist.clone();
        for (i, p) in pins.iter().enumerate() {
            let at = Vec2::new(p.u as f32, p.v as f32);
            let start = at * size;
            let mask = covered.as_ref().and_then(|solid| {
                let index = uv.iter().position(|a| *a == at)?;
                (solid[index] && solid.iter().any(|s| !*s)).then(|| distances(index, w, &metric, solid))
            });
            for (j, v) in metric.iter().enumerate() {
                let d = v
                    .distance_squared(start)
                    .max(mask.as_ref().map_or(0., |m| m[j] * m[j]));
                let k = j * pins.len() + i;
                dist[k] = d;
                weights[k] = 1. / (d * d.sqrt()).max(1e-12);
            }
        }
        Self {
            columns: w,
            pins,
            aspect,
            size,
            uv,
            faces,
            metric,
            dist,
            weights,
            covered,
        }
    }
    fn pose(self: &Arc<Self>, layer: &Layer, t: i32) -> Option<Arc<Pose>> {
        let mix = layer.f("puppetMix", t, 1.).clamp(0., 1.);
        let handles = self
            .pins
            .iter()
            .map(|p| {
                let v = |key: &str, d| layer.f(&p.key(key), t, d);
                let (sin, cos) = v("angle", 0.).to_radians().sin_cos();
                let u = p.u as f32;
                let w = p.v as f32;
                Handle {
                    start: Vec2::new(u, w) * self.size,
                    goal: Vec2::new(v("x", u), v("y", w)) * self.size,
                    reach: v("radius", 0.25).powi(2).max(0.0001),
                    rotate: Vec2::new(cos, sin) * v("scale", 1.),
                    stiff: v("stiff", 0.),
                    z: v("depth", 0.),
                }
            })
            .collect::<Vec<_>>();
        if mix <= 0. || handles.iter().all(|h| h.goal == h.start && h.rotate == Vec2::X) {
            return None;
        }
        let mut points = Vec::with_capacity(self.metric.len());
        let mut depths = Vec::with_capacity(points.capacity());
        for (i, v) in self.metric.iter().enumerate() {
            let offset = i * handles.len();
            let mut sum = 0.;
            let mut origin = Vec2::ZERO;
            let mut goal = Vec2::ZERO;
            let mut z = 0.;
            for (j, h) in handles.iter().enumerate() {
                let weight = self.weights[offset + j] * h.reach;
                sum += weight;
                origin += h.start * weight;
                goal += h.goal * weight;
                z += h.z * weight;
            }
            let inv = 1. / sum.max(1e-20);
            origin *= inv;
            goal *= inv;
            depths.push(z * inv);
            let mut basis = Vec2::ZERO;
            let mut turn = Vec2::ZERO;
            let mut rigid = 0.;
            let mut local = Vec2::ZERO;
            for (j, h) in handles.iter().enumerate() {
                let d = self.dist[offset + j];
                let w = self.weights[offset + j] * h.reach * inv;
                let a = h.start - origin;
                let b = h.goal - goal;
                basis += Vec2::new(a.dot(b), a.perp_dot(b)) * w;
                let arm = *v - h.start;
                let rotated = h.rotate.rotate(arm);
                let fall = if handles.len() == 1 {
                    1.
                } else {
                    h.reach / (h.reach + d)
                };
                turn += (rotated - arm) * w * fall;
                let x = ((d / h.reach - 0.55) / 1.15).clamp(0., 1.);
                let lock = h.stiff * w * (1. - x * x * (3. - 2. * x));
                rigid += lock;
                local += (h.goal + rotated) * lock;
            }
            let rotation = if handles.len() > 1 && basis.length_squared() > 1e-24 {
                basis.normalize()
            } else {
                Vec2::X
            };
            let moved = goal + rotation.rotate(*v - origin) + turn;
            points.push(v.lerp(moved * (1. - rigid) + local, mix) / self.size);
        }
        let mut order = (0..self.faces.len()).collect::<Vec<_>>();
        if handles.iter().any(|h| h.z != 0.) {
            let score = |i: usize| {
                let [a, b, c] = self.faces[i];
                depths[a] + depths[b] + depths[c]
            };
            order.sort_by(|&a, &b| score(a).total_cmp(&score(b)));
        }
        Some(Arc::new(Pose {
            grid: self.clone(),
            points,
            order,
        }))
    }
}
impl Pose {
    /// A sparse set of real GPU mesh edges in artwork coordinates. Do not
    /// expose the internal grid, copy the texture, or tessellate a second pose.
    pub(super) fn trace(&self, mut segment: impl FnMut(Vec2, Vec2)) {
        let w = self.grid.columns;
        let h = self.points.len() / w;
        // The visible grid starts on the boundary of the source image.
        // Preserve the sample spacing of a lattice with a one-cell skirt.
        let dx = ((w + 2) / 12).max(1);
        let dy = ((h + 2) / 10).max(1);
        let last = h - 1;
        let right = w - 1;
        let mut show = |a: usize, b: usize| {
            let mid = (a % w + b % w) / 2 + ((a / w + b / w) / 2) * w;
            if self
                .grid
                .covered
                .as_ref()
                .is_some_and(|solid| !solid[a] && !solid[b] && !solid[mid])
            {
                return;
            }
            segment(self.points[a], self.points[b]);
        };
        for y in (0..last + dy).step_by(dy) {
            for x in (0..right + dx).step_by(dx) {
                let a = y.min(last) * w + x.min(right);
                if x < right {
                    show(a, a + (right - x).min(dx));
                }
                if y < last {
                    show(a, a + (last - y).min(dy) * w);
                }
            }
        }
    }
    pub fn vertices(&self) -> Vec<[f32; 4]> {
        self.order
            .iter()
            .flat_map(|&k| {
                self.grid.faces[k].map(|i| {
                    [
                        self.points[i].x,
                        self.points[i].y,
                        self.grid.uv[i].x,
                        self.grid.uv[i].y,
                    ]
                })
            })
            .collect()
    }
    pub fn rest_at(&self, p: Vec2) -> Option<Vec2> {
        for &i in self.order.iter().rev() {
            let [a, b, c] = self.grid.faces[i];
            let v = self.points[a];
            let x = self.points[b] - v;
            let y = self.points[c] - v;
            let d = x.perp_dot(y);
            if d.abs() < 1e-9 {
                continue;
            }
            let s = (p - v).perp_dot(y) / d;
            let t = x.perp_dot(p - v) / d;
            if s < -0.0001 || t < -0.0001 || s + t > 1.0001 {
                continue;
            }
            if self
                .grid
                .covered
                .as_ref()
                .is_some_and(|m| !m[a] && !m[b] && !m[c])
            {
                continue;
            }
            return Some(self.grid.uv[a] * (1. - s - t) + self.grid.uv[b] * s + self.grid.uv[c] * t);
        }
        None
    }
    pub fn plane(&self) -> Result<Geometry> {
        let data = self
            .points
            .iter()
            .zip(&self.grid.uv)
            .map(|(p, uv)| Vertex {
                p: [p.x - 0.5, 0.5 - p.y, 0.],
                normal: Vec3::NEG_Z.into(),
                uv: uv.to_array(),
                color: [1.; 4],
            })
            .collect();
        let indices = self
            .order
            .iter()
            .flat_map(|&k| self.grid.faces[k].map(|i| i as u32))
            .collect();
        let mesh = Mesh::new(data, indices)?;
        Ok(Geometry {
            rig: Default::default(),
            images: Default::default(),
            parts: vec![mesh],
        })
    }
}
impl Renderer {
    pub(super) fn pose_for(&mut self, v: &View<'_>, r: &Layer, aspect: f32) -> Result<Option<Arc<Pose>>> {
        if arr(&r.meta, "pins").is_empty() || r.f("puppetMix", v.tick, 1.) <= 0. {
            return Ok(None);
        }
        let pins = r.pins();
        if pins.is_empty() {
            return Ok(None);
        }
        if let Some(g) = self.grids.0.get(&r.id)
            && g.pins == pins
            && g.aspect == aspect
        {
            return Ok(g.pose(r, v.tick));
        }
        let image = if matches!(r.kind.as_str(), "image" | "imagePlane") {
            Some(crate::media::decode_image(&self.media_path(v, r)?, 256)?)
        } else {
            None
        };
        let grid = Arc::new(Grid::new(pins, aspect, image.as_ref()));
        if self.grids.0.len() >= 48 {
            self.grids.0.clear();
        }
        self.grids.0.insert(r.id.clone(), grid.clone());
        Ok(grid.pose(r, v.tick))
    }
}
