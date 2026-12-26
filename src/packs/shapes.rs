// SPDX-License-Identifier: MPL-2.0
//! Mesh generators shared by the gallery, scene, picking and output. Only
//! geometry is cached. Every instance's pose is evaluated at the requested tick.
use crate::geometry::{Geometry, Mesh, Vertex};
use Vec3 as V;
use Vec4 as C;
use anyhow::{Result, bail, ensure};
use glam::{Vec3, Vec4, vec3};
use std::{
    f32::consts::{PI, TAU},
    mem,
};
fn ink(hex: u32) -> C {
    vec3(
        (hex >> 16 & 255) as f32,
        (hex >> 8 & 255) as f32,
        (hex & 255) as f32,
    )
    .extend(255.)
        / 255.
}
fn gold() -> C {
    ink(0xffc166)
}
fn cream() -> C {
    ink(0xfff0d0)
}
fn red() -> C {
    ink(0xe52d55)
}
fn rose() -> C {
    ink(0xff6791)
}
fn spin(a: f32) -> V {
    vec3(a.cos(), 0., a.sin())
}
fn ring(a: f32) -> V {
    vec3(a.cos(), a.sin(), 0.)
}
fn heart(a: f32) -> V {
    vec3(
        a.sin().powi(3),
        (13. * a.cos() - 5. * (2. * a).cos() - 2. * (3. * a).cos() - (4. * a).cos() + 2.5) / 16.,
        0.,
    )
}
#[derive(Default)]
struct Builder {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
    parts: Vec<Mesh>,
}
impl Builder {
    fn add(&mut self, p: V, n: V, c: C, u: f32, v: f32) {
        self.vertices.push(Vertex {
            p: p.into(),
            normal: n.into(),
            uv: [u, v],
            color: c.into(),
        });
    }
    fn face(&mut self, a: V, b: V, c: V, color: C) {
        let Some(n) = (b - a).cross(c - a).try_normalize() else {
            return;
        };
        let i = self.vertices.len() as u32;
        self.add(a, n, color, 0.5, 0.);
        self.add(b, n, color, 1., 1.);
        self.add(c, n, color, 0., 1.);
        self.indices.extend([i, i + 1, i + 2]);
    }
    fn quad(&mut self, a: V, b: V, c: V, d: V, color: C) {
        let Some(n) = (b - a).cross(c - a).try_normalize() else {
            self.face(c, d, a, color);
            return;
        };
        let i = self.vertices.len() as u32;
        self.add(a, n, color, 0., 0.);
        self.add(b, n, color, 1., 0.);
        self.add(c, n, color, 1., 1.);
        self.add(d, n, color, 0., 1.);
        self.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }
    fn grid(&mut self, cols: u32, rows: u32, sample: impl Fn(f32, f32) -> (V, V, C)) {
        let first = self.vertices.len() as u32;
        for y in 0..=rows {
            for x in 0..=cols {
                let u = x as f32 / cols as f32;
                let v = y as f32 / rows as f32;
                let (p, n, c) = sample(u, v);
                self.add(p, n, c, u, v);
                if y < rows && x < cols {
                    let a = first + y * (cols + 1) + x;
                    let b = a + cols + 1;
                    self.indices.extend([a, a + 1, b, b, a + 1, b + 1])
                }
            }
        }
    }
    fn ball(&mut self, p: V, r: f32, color: C, res: u32) {
        self.grid(res, res / 2, |u, v| {
            let n = spin(u * TAU) * (v * PI).sin() + V::Y * (v * PI).cos();
            (
                p + n * r,
                n,
                (color * 0.76).lerp(color, 0.53 + 0.47 * n.y).with_w(1.),
            )
        })
    }
    fn tube(&mut self, path: impl Fn(f32) -> V, axis: V, count: u32, r: f32, color: C, facets: u32) {
        self.grid(count, facets, |u, v| {
            let tangent = (path(u + 0.0007) - path(u - 0.0007)).normalize_or_zero();
            let side = axis.cross(tangent).normalize_or(V::Y);
            let n = axis * (v * TAU).cos() + side * (v * TAU).sin();
            (path(u) + n * r, n, color)
        })
    }
    fn rim(&mut self, r: f32, y: f32, w: f32, color: C) {
        self.tube(|t| spin(t * TAU) * r + V::Y * y, V::Y, 80, w, color, 9);
    }
    fn profile(&mut self, a: f32, ya: f32, b: f32, yb: f32, color: C) {
        self.grid(80, 1, |u, v| {
            let d = spin(u * TAU);
            let n = (d * (yb - ya) + V::Y * (a - b)).normalize_or_zero();
            (d * (a + (b - a) * v) + V::Y * (ya + (yb - ya) * v), n, color)
        })
    }
    fn pie(&mut self, inner: (f32, f32), outer: (f32, f32), arc: (f32, f32), color: C, n: i32) {
        let dir = |i: i32| spin(arc.0 + (arc.1 - arc.0) * i as f32 / n as f32);
        for i in 0..n {
            let a = dir(i);
            let b = dir(i + 1);
            self.quad(
                a * inner.0 + V::Y * inner.1,
                b * inner.0 + V::Y * inner.1,
                b * outer.0 + V::Y * outer.1,
                a * outer.0 + V::Y * outer.1,
                color,
            );
        }
    }
    fn block(&mut self, p: V, size: V, color: C) {
        let x = V::X * size.x * 0.5;
        let y = V::Y * size.y * 0.5;
        let z = V::Z * size.z * 0.5;
        for (n, a, b) in [(z, x, y), (x, y, z), (y, z, x)] {
            self.quad(p + n + a + b, p + n - a + b, p + n - a - b, p + n + a - b, color);
            self.quad(p - n - a + b, p - n + a + b, p - n + a - b, p - n - a - b, color);
        }
    }
    fn piece(&mut self, name: &str) -> Result<&mut Mesh> {
        let mut part = Mesh::new(mem::take(&mut self.vertices), mem::take(&mut self.indices))?;
        part.label = name.into();
        part.slot = self.parts.len();
        self.parts.push(part);
        self.parts
            .last_mut()
            .ok_or_else(|| anyhow::anyhow!("Couldn't assemble {name}"))
    }
    fn glider(&mut self) -> Result<()> {
        let nose = vec3(0., 0.02, 1.12);
        let tail = vec3(0., 0.02, -0.68);
        let keel = vec3(0., -0.19, -0.79);
        self.face(nose, tail, keel, ink(0x85bfd2));
        self.tube(|t| keel.lerp(nose, t), V::X, 1, 0.009, ink(0x176981), 9);
        self.piece("Keel")?;
        for sign in [-1., 1.] {
            let corner = vec3(sign * 0.91, 0.02, -0.95);
            let tip = vec3(sign * 0.82, 0.12, -0.65);
            self.face(
                tail,
                nose,
                corner,
                ink(if sign < 0. { 0xe2fbff } else { 0xfdf7ea }),
            );
            self.face(corner, nose, tip, ink(0x62d5ef));
            for (a, b, w, c) in [
                (nose, corner, 0.008, 0x1799b9),
                (corner, tail, 0.006, 0x3ab8d2),
                (nose, tail, 0.004, 0x59bfd8),
                (nose, tip, 0.006, 0x9df5ff),
            ] {
                self.tube(|t| a.lerp(b, t), V::Y, 1, w, ink(c), 6);
            }
            self.piece("Paper wing")?;
        }
        Ok(())
    }
    fn phone(&mut self) -> Result<()> {
        let oval = |i: u32, w: f32, h: f32, r: f32, z: f32| {
            let i = i % 44;
            let corner = i / 11;
            let a = (corner as f32 + (i % 11) as f32 * 0.1) * PI * 0.5;
            vec3(
                if corner == 0 || corner == 3 { w - r } else { r - w },
                if corner < 2 { h - r } else { r - h },
                z,
            ) + ring(a) * r
        };
        let rim = |i, v: f32, z| oval(i, 0.614 + v, 1.056 + v, 0.127 + v, z);
        let graphite = ink(0x262638);
        for i in 0..44 {
            let (a, b) = (rim(i, 0., -0.051), rim(i + 1, 0., -0.051));
            let (c, d) = (rim(i, 0.013, -0.037), rim(i + 1, 0.013, -0.037));
            let (e, f) = (rim(i, 0.013, 0.033), rim(i + 1, 0.013, 0.033));
            let (g, h) = (rim(i, 0., 0.048), rim(i + 1, 0., 0.048));
            self.face(V::Z * -0.051, b, a, ink(0x090c15));
            self.quad(a, b, d, c, ink(0x536686));
            self.quad(c, d, f, e, graphite);
            self.quad(e, f, h, g, ink(0x475774));
            self.face(V::Z * 0.048, g, h, graphite);
        }
        for y in [0.34, 0.59] {
            self.block(vec3(-0.628, y, 0.), vec3(0.021, 0.186, 0.048), ink(0x798299));
        }
        self.block(vec3(0.626, 0.35, 0.), vec3(0.022, 0.31, 0.048), ink(0x798299));
        for y in [0.845, 0.635] {
            self.ball(vec3(0.4, y, 0.033), 0.082, ink(0x152341), 24)
        }
        self.piece("Handset")?;
        self.add(V::Z * -0.054, -V::Z, C::ONE, 0.5, 0.5);
        for i in 0..44 {
            let p = oval(i, 0.5625, 1., 0.096, -0.054);
            self.add(p, -V::Z, C::ONE, p.x / 1.125 + 0.5, 0.5 - p.y * 0.5);
            self.indices.extend([0, 1 + (i + 1) % 44, i + 1]);
        }
        let screen = self.piece("Display")?;
        screen.unlit = true;
        screen.tint = [0.094, 0.159, 0.237, 1.];
        self.block(vec3(0., 0.935, -0.058), vec3(0.21, 0.05, 0.006), ink(0x10111b));
        for x in [-0.105, 0.105] {
            self.ball(vec3(x, 0.935, -0.055), 0.025, ink(0x10111b), 12)
        }
        self.ball(vec3(0.076, 0.935, -0.063), 0.012, ink(0x305478), 12);
        self.piece("Lens")?;
        Ok(())
    }
    fn rain(&mut self) -> Result<image::RgbaImage> {
        let tex = image::RgbaImage::from_fn(32, 128, |x, y| {
            let u = (x as f32 + 0.5) / 16. - 1.;
            let v = (y as f32 + 0.5) / 128.;
            let head = (-((v - 0.77) * 14.).powi(2)).exp();
            let line = (PI * v).sin() * (0.38 + 0.59 * v);
            let alpha = (-u * u * (13. - 7. * head)).exp() * (line + 0.58 * head);
            image::Rgba([0.82 + 0.18 * head, 0.91 + 0.09 * head, 1., alpha].map(|v| (v * 255.).round() as u8))
        });
        let mut rng = 7413u32;
        let mut random = || {
            rng ^= rng << 13;
            rng ^= rng >> 17;
            rng ^= rng << 5;
            rng as f32 / u32::MAX as f32
        };
        for _ in 0..7 {
            for _ in 0..23 {
                let p = spin(random() * TAU) * random().sqrt() + V::Y * ((random() - 0.5) * 0.32);
                let up = V::Y * (0.036 + 0.102 * random());
                let side = spin(TAU * random()) * (0.0023 + 0.0024 * random());
                self.quad(
                    p + up - side,
                    p + up + side,
                    p - up + side,
                    p - up - side,
                    ink(0x9bbbd6).lerp(C::ONE, random()),
                );
            }
            let part = self.piece("Rain")?;
            part.image = Some(0);
            part.unlit = true;
            part.transparent = true;
        }
        Ok(tex)
    }
}

impl Builder {
    fn jewel(&mut self) {
        let facets = [0xf13a74, 0xff92a8, 0xb41450, 0xff4969, 0xfbd3b9].map(ink);
        for i in 0..9 {
            let a = i as f32 * TAU / 9.;
            let b = a + TAU / 9.;
            let (rim, next) = (spin(a) * 0.138, spin(b) * 0.138);
            let (top, tip) = (
                spin(a + 0.11) * 0.078 + V::Y * 0.096,
                spin(b + 0.11) * 0.078 + V::Y * 0.096,
            );
            self.face(rim, next, -V::Y * 0.22, facets[i % 5]);
            self.face(rim, top, tip, facets[(i + 2) % 5]);
            self.face(rim, tip, next, facets[(i + 1) % 5]);
            self.face(top, V::Y * 0.096, tip, facets[4]);
        }
        self.rim(0.138, 0., 0.006, gold());
        self.ball(V::Y * 0.118, 0.028, gold(), 12);
    }
    fn ribbon(&mut self) {
        self.grid(132, 10, |u, v| {
            let a = u * 1.23 * TAU;
            let angle = 2.4 * a - 0.65;
            let n = spin(a);
            let across = V::Y * angle.cos() + n * angle.sin();
            let face = n * angle.cos() - V::Y * angle.sin();
            let width = (v - 0.5) * 0.21 * (PI * u).sin().max(0.001).powf(0.19);
            let p = n + V::Y * (u - 0.5) + across * width + face * (0.012 * (v * PI).sin());
            let color = if !(0.05..=0.95).contains(&v) {
                gold()
            } else {
                ink(0xb51152).lerp(rose(), 0.5 + 0.5 * (v * TAU).cos())
            };
            (p, (face + across * ((v - 0.5) * 0.35)).normalize_or_zero(), color)
        });
    }
    fn card(&mut self) {
        let mut boundary = vec![];
        for i in 0..4 {
            let start = vec3(
                if i == 0 || i == 3 { 0.272 } else { -0.272 },
                if i < 2 { 0.418 } else { -0.418 },
                0.,
            );
            for j in 0..=8 {
                boundary.push(start + ring((i as f32 + j as f32 / 8.) * 0.5 * PI) * 0.04);
            }
        }
        let z = V::Z * 0.0125;
        for (&p, &q) in boundary.iter().zip(boundary.iter().cycle().skip(1)) {
            self.face(-z, p - z, q - z, ink(0xfff6e8));
            self.face(z, q + z, p + z, ink(0x761031));
            self.quad(p - z, p + z, q + z, q - z, ink(0xd59f83));
        }
        for (w, h, z, t, c) in [
            (0.281, 0.427, -0.0135, 0.006, gold()),
            (0.28, 0.425, 0.0135, 0.015, cream()),
            (0.249, 0.395, 0.0135, 0.007, gold()),
        ] {
            for j in [-1., 1.] {
                self.block(vec3(w * j, 0., z), vec3(t, 2. * h, 0.001), c);
                self.block(vec3(0., h * j, z), vec3(2. * w, t, 0.001), c);
            }
        }
        for i in [-1., 0., 1.] {
            let s = vec3(0.219 * i, -0.35 * i, -0.014);
            let k = if i == 0. { 0.183 } else { 0.042 };
            for j in 0..48 {
                let a = j as f32 * TAU / 48.;
                self.face(s, s + heart(a) * k, s + heart(a + TAU / 48.) * k, red());
            }
            self.tube(
                |t| ring(t * TAU) * (0.15 + 0.022 * (t * TAU * 6.).cos()) + vec3(0., 0.21 * i, 0.018),
                V::Z,
                42,
                0.008,
                gold(),
                5,
            );
        }
    }
    fn token(&mut self) {
        self.profile(0.91, -0.145, 0.974, -0.105, gold());
        self.profile(0.974, -0.105, 0.974, 0.105, ink(0xad2043));
        self.profile(0.974, 0.105, 0.91, 0.145, gold());
        for j in [-1., 1.] {
            let y = j * 0.145;
            self.profile(0.91, y, 0.705, y, ink(0xd42d52));
            self.rim(0.721, y, 0.018, gold());
            self.profile(0.704, y, 0.001, y, ink(0x4b1134));
            self.rim(0.658, y, 0.008, cream());
            for i in 0..12 {
                let a = i as f32 * TAU / 12.;
                self.pie((0.779, y * 1.01), (0.91, y * 1.01), (a, a + 0.182), cream(), 5);
                if j > 0. {
                    self.pie((0.977, -0.108), (0.977, 0.108), (a, a + 0.182), cream(), 5);
                }
            }
            let mark = |a| {
                let q = heart(a);
                vec3(q.x * 0.468, y * 1.025, q.y * 0.468 * j)
            };
            for i in 0..80 {
                let angle = i as f32 * TAU / 80.;
                self.face(V::Y * (y * 1.025), mark(angle), mark(angle + TAU / 80.), rose());
            }
        }
    }
    fn wheel(&mut self) -> Result<()> {
        let dark = ink(0x291334);
        self.profile(0.001, -0.13, 0.98, -0.13, dark);
        self.profile(0.98, -0.13, 1.06, 0.072, ink(0x632332));
        self.rim(1.06, 0.073, 0.048, gold());
        self.profile(1.057, 0.064, 0.915, -0.015, ink(0x52182d));
        self.rim(0.94, 0., 0.016, cream());
        self.piece("Brass rim")?;
        for i in 0..32 {
            let a = i as f32 * TAU / 32.;
            let color = if i == 0 {
                ink(0x21a197)
            } else if i % 2 == 0 {
                dark
            } else {
                red()
            };
            self.pie((0.55, -0.017), (0.92, -0.017), (a, a + TAU / 32.), color, 5);
            self.pie((0.554, -0.015), (0.915, -0.015), (a, a + 0.007), gold(), 1);
            self.ball(spin(a + 0.098) * 0.83 + V::Y * 0.005, 0.023, cream(), 8);
        }
        self.profile(0.55, -0.02, 0.306, 0.105, ink(0x822141));
        self.rim(0.546, 0., 0.021, gold());
        self.profile(0.31, 0.105, 0.04, 0.11, gold());
        self.rim(0.311, 0.104, 0.016, cream());
        self.profile(0.063, 0.1, 0.043, 0.294, gold());
        for i in 0..4 {
            let v = spin(0.5 * PI * i as f32);
            self.tube(|t| V::Y * 0.209 + v * t * 0.212, V::Y, 2, 0.027, cream(), 9);
            self.ball(V::Y * 0.209 + v * 0.214, 0.049, gold(), 12);
        }
        self.ball(V::Y * 0.31, 0.083, cream(), 16);
        Ok(())
    }
    fn arch(&mut self) {
        for i in 0..3 {
            let r = 1.14 + 0.135 * i as f32;
            let offset = vec3(0., 0.036, 0.006 * i as f32);
            let (w, c) = if i == 1 {
                (0.116, ink(0x882341))
            } else {
                (0.042, gold())
            };
            self.tube(|t| ring(t * PI) * r + offset, -V::Z, 72, w, c, 14);
            for j in [-1., 1.] {
                self.tube(|t| vec3(r * j, -1.38 * t, 0.) + offset, -V::Z, 1, w, c, 14);
            }
        }
        for i in 0..23 {
            self.ball(
                ring(PI * (i as f32 + 0.5) / 23.) * 1.28 + vec3(0., 0.036, -0.1),
                0.043,
                cream(),
                12,
            )
        }
        for j in [-1., 1.] {
            for i in 0..7 {
                self.ball(
                    vec3(j * 1.28, -0.09 - i as f32 * 0.173, -0.11),
                    0.043,
                    cream(),
                    12,
                )
            }
            self.block(vec3(1.28 * j, -1.42, 0.), vec3(0.47, 0.14, 0.32), gold());
        }
    }
}
pub fn build(kind: &str) -> Result<Geometry> {
    let mut b = Builder::default();
    let mut images = std::collections::HashMap::new();
    match kind {
        "pack_glider" => b.glider()?,
        "pack_phone" => b.phone()?,
        "pack_chain" => b.tube(
            |t| ring(t * TAU) * vec3(0.094, 0.056, 1.),
            V::Z,
            40,
            0.014,
            gold(),
            12,
        ),
        "pack_rain" => {
            images.insert(0, b.rain()?);
        }
        "pack_heartLight" => {
            b.tube(|t| heart(t * TAU), -V::Z, 132, 0.056, red(), 14);
            b.tube(
                |t| heart(t * TAU) - V::Z * 0.05,
                -V::Z,
                132,
                0.021,
                ink(0xffdeca),
                9,
            );
            b.tube(|t| heart(t * TAU) * 1.11, -V::Z, 132, 0.011, gold(), 9);
        }
        "pack_pearls" => {
            b.ball(V::ZERO, 0.093, ink(0xffefdc), 28);
            b.tube(|t| ring(t * TAU) * 0.093, -V::Z, 32, 0.006, ink(0xffb682), 6);
        }
        "pack_gemOrbit" => b.jewel(),
        "pack_ribbons" => b.ribbon(),
        "pack_cardFlight" => b.card(),
        "pack_meter" => {
            b.block(V::Y * 0.44, vec3(0.85, 0.88, 0.84), ink(0xff6093));
            b.block(V::Y * 0.963, vec3(0.85, 0.074, 0.84), cream());
        }
        "pack_footlights" => {
            b.ball(V::ZERO, 0.073, ink(0xffffd6), 24);
            b.tube(|t| ring(t * TAU) * 0.08, -V::Z, 26, 0.016, gold(), 9);
            b.tube(
                |t| ring(t * TAU) * 0.084 + V::Z * 0.058,
                -V::Z,
                26,
                0.021,
                ink(0x5b293f),
                9,
            );
        }
        "pack_token" => b.token(),
        "pack_wheel" => b.wheel()?,
        "pack_arcade" => b.arch(),
        _ => bail!("Unknown collection mesh {kind}"),
    }
    if !b.vertices.is_empty() {
        b.piece(kind)?;
    }
    ensure!(!b.parts.is_empty(), "This object has no geometry");
    Ok(Geometry {
        rig: Default::default(),
        parts: b.parts,
        images,
    })
}
