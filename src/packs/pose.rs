// SPDX-License-Identifier: MPL-2.0
//! Per-piece transformations are pure functions of project time. Seeking
//! backwards produces exactly the same pose and never advances a simulation.
use crate::model::Layer;
use glam::{EulerRot, Mat4, Quat, Vec3, Vec4, vec3, vec4};
use std::f32::consts::TAU;
pub struct Piece {
    pub index: usize,
    pub transform: Mat4,
    pub tint: Vec4,
}
fn euler(x: f32, y: f32, z: f32) -> Quat {
    Quat::from_euler(EulerRot::YXZ, y.to_radians(), x.to_radians(), z.to_radians())
}
fn arc_length(t: f32, r: f32, b: f32) -> f32 {
    if b < 0.0001 {
        return r * t;
    }
    let v = t * b;
    0.5 * (t * r.hypot(v) + r * r / b * (v / r).asinh())
}
pub fn at(row: &Layer, t: i32, variants: usize) -> Vec<Piece> {
    let key = row.kind.as_str();
    if !key.starts_with("pack_") {
        return (0..variants)
            .map(|index| Piece {
                index,
                transform: Mat4::IDENTITY,
                tint: Vec4::ONE,
            })
            .collect();
    }
    let get = |k| row.f(k, t, 0.);
    let count = if matches!(key, "pack_glider" | "pack_phone" | "pack_wheel") {
        variants
    } else {
        row.f("count", t, 1.).round().clamp(1., 64.) as usize
    };
    let tilt = get("tilt");
    let radius = row.f("radius", t, 1.).max(0.0001);
    let size = row.f("size", t, 1.);
    let lift = get("lift");
    let arc = get("arc");
    let fold = get("fold");
    let span = row.f("span", t, 1.);
    let shift = get("spacing");
    let ratio = row.f("ratio", t, 1.);
    let wind = get("wind");
    let level = get("level");
    let seconds = t as f32 / 60.;
    let clock = get("speed") * seconds + get("phase");
    let angle = get("turn") + seconds * get("spin");
    let bow = 2. * lift.hypot(span);
    let extent = arc_length(1., radius, bow);
    let rotate = euler(tilt, 0., 0.);
    (0..count)
        .map(|i| {
            let mut index = 0;
            let mut tint = Vec4::ONE;
            let f = i as f32;
            let u = if count <= 1 {
                0.5
            } else {
                f / (count as f32 - 1. + arc / 360.).max(0.001)
            };
            let theta = (angle + (u - 0.5) * arc).to_radians();
            let mut rot = rotate;
            let mut pos = Vec3::ZERO;
            let mut scale = Vec3::ONE;
            match key {
                "pack_glider" => {
                    index = i;
                    rot = euler(-12., angle, tilt)
                        * euler(
                            0.,
                            0.,
                            match i {
                                0 => 0.,
                                1 => -fold,
                                _ => fold,
                            },
                        );
                }
                "pack_phone" => {
                    index = i;
                    rot = euler(tilt, angle, fold);
                }
                "pack_chain" => {
                    let target = (u * 2. - 1.) * extent;
                    let mut x = u * 2. - 1.;
                    for _ in 0..5 {
                        x = (x - (arc_length(x, radius, bow) - target) / radius.hypot(bow * x))
                            .clamp(-1., 1.);
                    }
                    pos = vec3(radius * x, lift * (x * x - 0.5), span * (0.5 - x * x));
                    let axis = vec3(radius, 2. * lift * x, -2. * span * x).normalize_or(Vec3::X);
                    rot = Quat::from_rotation_arc(Vec3::X, axis) * euler(f * 90. + angle, 0., 0.);
                    scale *= size * (2. * extent / (count - 1).max(1) as f32) / 0.139;
                }
                "pack_rain" => {
                    index = i % variants.max(1);
                    let salt = (f + 1.) * 0.618_034;
                    let d = salt.fract();
                    let k = (salt * 3.471).fract();
                    let travel = (clock * (0.85 + 0.69 * d) + k).rem_euclid(1.);
                    pos = vec3(wind * span * (travel - 0.5), (0.5 - travel) * span, 0.);
                    scale = vec3(
                        radius * (0.62 + 0.4 * k),
                        row.f("length", t, 1.) * (0.5 + 0.5 * d),
                        radius,
                    );
                    let g = (travel.min(1. - travel) * 11.).clamp(0., 1.);
                    tint.w = (0.43 + 0.47 * k) * g * g * (3. - 2. * g);
                    let mut transform = Mat4::from_scale(scale) * Mat4::from_rotation_y(salt * TAU);
                    transform.y_axis.x = -wind * scale.y;
                    transform.w_axis = pos.extend(1.);
                    return Piece {
                        index,
                        transform,
                        tint,
                    };
                }
                "pack_heartLight" => {
                    pos = rotate * (Vec3::Z * (shift * f));
                    scale *= ratio.powi(i as i32);
                    rot *= euler(0., 0., angle);
                }
                "pack_pearls" | "pack_gemOrbit" | "pack_cardFlight" => {
                    if count > 1 {
                        pos = rotate
                            * vec3(
                                theta.sin() * radius,
                                (theta * 3.).sin() * lift,
                                theta.cos() * radius * 0.716,
                            );
                    }
                    rot *= if key == "pack_cardFlight" {
                        euler(fold, 24. * theta.sin(), -25. * theta.sin())
                    } else {
                        euler(0., f * 47. + angle * 2., 0.)
                    };
                    scale *= size * (1. + 0.086 * (theta * 3.).cos());
                }
                "pack_ribbons" => {
                    rot *= euler(0., angle + 360. * f / count as f32, 0.);
                    scale = vec3(radius, span, radius);
                    if i % 2 == 1 {
                        tint = vec4(1., 0.68, 0.78, 1.);
                    }
                }
                "pack_meter" => {
                    let step = TAU * clock;
                    let v = 0.5 + 0.27 * (step + 1.65 * f).sin() + 0.23 * (step * 1.23 - 0.69 * f).sin();
                    let h = 0.045 + level * (1.2 - 0.5 * (u * 2. - 1.).abs()) * (1. + (v - 1.) * lift);
                    scale = vec3(radius * 1.92 / count as f32, h, 0.21);
                    pos = vec3((u * 2. - 1.) * radius, -0.53, 0.);
                    tint = vec4(1., 0.49 + 0.5 * v, 0.81 + 0.19 * v, 1.);
                }
                "pack_footlights" => {
                    pos = rotate * vec3(theta.sin(), theta.cos(), 0.) * radius;
                    tint = vec4(0.49, 0.22, 0.31, 1.).lerp(
                        Vec4::ONE,
                        1. - lift * (0.5 + 0.5 * (f * 0.97 - clock * TAU).sin()),
                    );
                    scale *= size;
                }
                "pack_token" => rot = euler(tilt, angle, 0.) * euler(-90., 0., 0.),
                "pack_wheel" => {
                    index = i;
                    if i == 1 {
                        rot *= euler(0., angle, 0.);
                    }
                }
                "pack_arcade" => {
                    pos = rotate * (Vec3::Z * (shift * f));
                    rot *= euler(0., 0., angle);
                }
                _ => (),
            }
            Piece {
                index,
                transform: Mat4::from_scale_rotation_translation(scale, rot, pos),
                tint,
            }
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Catalog, s};
    #[test]
    fn every_builtin_has_finite_seekable_poses() -> anyhow::Result<()> {
        let lib = Catalog::load()?;
        for item in lib.all("packs").iter().filter(|x| s(x, "kind") == "mesh") {
            let k = s(item, "id");
            let row = lib.pack_object(k, "", 600)?;
            let geo = super::super::shapes::build(k)?;
            for time in [0, 503, 21, 210] {
                let pieces = at(&row, time, geo.parts.len());
                assert!(!pieces.is_empty());
                for piece in pieces {
                    assert!(
                        piece.index < geo.parts.len()
                            && piece.transform.is_finite()
                            && piece.tint.is_finite()
                    );
                }
            }
        }
        Ok(())
    }
}
