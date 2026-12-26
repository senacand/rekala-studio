// SPDX-License-Identifier: MPL-2.0
//! Apply a canvas transformation from the drag's start snapshot.
use super::*;
pub(super) fn change_2d(
    p: &mut Project,
    f: &Focus,
    mode: &Drag,
    r: Rect,
    mut d: Vec2,
    pos: Pos2,
    modifiers: egui::Modifiers,
) -> Result<()> {
    if let Drag::Crop(edit) = mode {
        return edit.apply(p, f);
    }
    let (constrain, snap) = (modifiers.shift, modifiers.command);
    if let Drag::Reframe(item, origin) = mode {
        let uv = |pt| {
            item.unproject(to_unit(r, pt))
                .context("Output is too small")
                .map(|v| v.as_dvec2())
        };
        let row = p.source_mut(&f.source)?.layer_mut(&item.id)?;
        row.reframe(f.time, uv(*origin)?, uv(*origin + d)?, 1.)?;
        return Ok(());
    }
    if let Drag::Pin(pin, item, origin) = mode {
        if constrain {
            if d.x.abs() > d.y.abs() {
                d.y = 0.;
            } else {
                d.x = 0.;
            }
        }
        let uv = item
            .unproject(to_unit(r, *origin + d))
            .context("Pin outside workspace")?;
        let row = p.source_mut(&f.source)?.layer_mut(&item.id)?;
        row.change_pin("key", pin, "", Some(uv.as_dvec2().to_array()), f.time)?;
        return Ok(());
    }
    if constrain && matches!(mode, Drag::Body) {
        if d.x.abs() > d.y.abs() { d.y = 0. } else { d.x = 0. }
    }
    let sc = p.source_mut(&f.source)?;
    for id in &f.selected {
        let row = sc.layer_mut(id)?;
        if row.locked || !row.canvas() {
            continue;
        }
        let out = matches!(row.kind.as_str(), "camera" | "feed");
        let t = f.time;
        let mut bump = |k, step: f32| -> Result<()> {
            if step.abs() < 1e-7 {
                return Ok(());
            }
            let k = row.rect_key(k);
            let v = row.v(k, t, 0.) + f64::from(step);
            row.set(k, t, if snap { (v * 20.).round() / 20. } else { v })
        };
        match mode {
            Drag::Body => {
                if out {
                    bump("outX", d.x / r.width())?;
                    bump("outY", -d.y / r.height())?
                } else {
                    bump("x", d.x * 2. / r.height())?;
                    bump("y", -d.y * 2. / r.height())?
                }
            }
            Drag::Spin(turn) => {
                let k = row.rect_key(if out { "outRz" } else { "rz" });
                if row.prop(k).is_some() {
                    row.set(k, t, turn.angle(row.v(k, t, 0.), constrain))?;
                }
            }
            Drag::Corner(i, item) => {
                if !out {
                    let key = match *i % 4 {
                        1 => "height",
                        3 => "width",
                        _ => "scale",
                    };
                    if row.prop(key).is_none() {
                        continue;
                    }
                    let base = item.matrix.project_point3(Vec3::ZERO);
                    let pivot = pos2(
                        r.center().x + base.x * r.width() * 0.5,
                        r.center().y - base.y * r.height() * 0.5,
                    );
                    let start = if *i % 2 == 0 {
                        pos - d
                    } else {
                        control_points(item, r)[*i]
                    };
                    let axis = start - pivot;
                    if axis.length_sq() > 0.0001 {
                        let ratio = if *i % 2 == 0 {
                            (axis + d).length() / axis.length()
                        } else {
                            1. + d.dot(axis) / axis.length_sq()
                        };
                        row.set(key, t, row.v(key, t, 1.) * f64::from(ratio.max(0.001)))?;
                    }
                    continue;
                }
                let Some(uv) = item.uv(to_unit(r, pos)) else {
                    continue;
                };
                let [left, top, right, bottom] = item.crop;
                let lx = matches!(i, 0 | 6 | 7);
                let rx = matches!(i, 2..=4);
                let ty = *i < 3;
                let by = matches!(i, 4..=6);
                {
                    let sx = if lx {
                        right - uv.x
                    } else if rx {
                        uv.x - left
                    } else {
                        right - left
                    };
                    let sy = if ty {
                        bottom - uv.y
                    } else if by {
                        uv.y - top
                    } else {
                        bottom - top
                    };
                    let mut ratio = vec2(
                        (sx / (right - left).max(0.0001)).max(0.003),
                        (sy / (bottom - top).max(0.0001)).max(0.003),
                    );
                    if (lx || rx) && (ty || by) && (out == constrain) {
                        ratio = Vec2::splat(if (ratio.x - 1.).abs() > (ratio.y - 1.).abs() {
                            ratio.x
                        } else {
                            ratio.y
                        })
                    }
                    let pts = control_points(item, r);
                    // Anchor the opposite *visible* corner, even with a rotated, asymmetrical crop.
                    let adjust = (pts[2] - pts[0]) / (right - left).max(0.0001)
                        * (ratio.x - 1.)
                        * (0.5 - if lx { right } else { left })
                        + (pts[6] - pts[0]) / (bottom - top).max(0.0001)
                            * (ratio.y - 1.)
                            * (0.5 - if ty { bottom } else { top });
                    if out {
                        bump("outX", adjust.x / r.width())?;
                        bump("outY", -adjust.y / r.height())?
                    } else {
                        bump("x", adjust.x * 2. / r.height())?;
                        bump("y", -adjust.y * 2. / r.height())?
                    }
                    let (kw, kh) = if out {
                        (row.rect_key("outWidth"), row.rect_key("outHeight"))
                    } else {
                        ("width", "height")
                    };
                    if (ratio.x - 1.).abs() > 1e-7 {
                        row.set(kw, t, row.v(kw, t, 1.) * f64::from(ratio.x))?;
                    }
                    if (ratio.y - 1.).abs() > 1e-7 {
                        row.set(kh, t, row.v(kh, t, 1.) * f64::from(ratio.y))?;
                    }
                }
            }
            _ => (),
        }
    }
    Ok(())
}
