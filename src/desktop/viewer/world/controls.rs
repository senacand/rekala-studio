// SPDX-License-Identifier: MPL-2.0
//! Project a declared control into the editor camera. Interaction continues to
//! use the underlying property, so undo, constraints and keys follow the inspector.
use super::*;

pub(super) fn draw(
    p: &Painter,
    r: Rect,
    c: Palette,
    lens: Lens,
    row: &Layer,
    t: i32,
    center: Pos2,
) -> Vec<Gizmo> {
    let mut handles: Vec<Gizmo> = vec![];
    let mut labels = vec![];
    let origin = row.xyz(t);
    let local = rotation(row, t);
    let project = |point| lens.project(r.aspect_ratio(), point).map(|pt| to_screen(r, pt));
    let mut sliders = vec![];
    for (i, key) in viewport::adjustment_keys(row, t).into_iter().take(12).enumerate() {
        let Some(prop) = row.prop(key) else { continue };
        let handle = if row.light() {
            "slider"
        } else {
            s(&prop.meta, "handle")
        };
        let value = prop.at(t) as f32;
        let tint = if prop.track.locked { c.weak } else { c.teal };
        let axis = match handle {
            "x" | "radius" => Some((Vec3::X, "sizeX")),
            "y" => Some((Vec3::Y, "sizeY")),
            "z" => Some((Vec3::Z, "sizeZ")),
            _ => None,
        };
        if let Some((unit, k)) = axis {
            let len = row.f("scale", t, 1.) * row.f(k, t, 1.) * value;
            let offset = local * unit * len;
            if handle == "radius" {
                let up = local * Vec3::Y * len;
                let mut prev = project(origin + offset);
                for sample in 1..=64 {
                    let (sin, cos) = (std::f32::consts::TAU * sample as f32 / 64.).sin_cos();
                    let next = project(origin + offset * cos + up * sin);
                    if let (Some(a), Some(b)) = (prev, next) {
                        line(p, a, b, tint)
                    }
                    prev = next;
                }
            }
            if let Some(tip) = project(origin + offset)
                && r.shrink(11.).contains(tip)
                && tip.distance(center) > 18.
                && labels
                    .iter()
                    .all(|(other, _): &(Pos2, String)| other.distance(tip) > 17.)
            {
                line(p, center, tip, tint);
                let cap = Rect::from_center_size(tip, vec2(12., 12.));
                fill(p, cap.expand(2.), c.panel);
                fill(p, cap, tint);
                labels.push((tip, format!("{}   {value:.2}", prop.label)));
                if !prop.track.locked {
                    let v = local * unit * (len / value);
                    let (units, depth_gain) = viewport::axis_gain(lens, origin + offset, v, r.height());
                    handles.push(Gizmo {
                        joint: None,
                        mode: Transform::Adjust,
                        axis: Some(i),
                        direction: (tip - center).normalized() * value.signum(),
                        center,
                        tip,
                        units,
                        depth_gain,
                        path: vec![tip],
                    });
                }
                continue;
            }
        }
        sliders.push((i, key, prop, tint));
    }
    // A control on the optical axis, off screen or at zero still has to be accessible.
    let width = 176f32.min(r.width() - 16.).max(48.);
    let rows = ((r.height() - 12.) / 34.).floor().max(1.) as usize;
    let count = sliders.len().min(rows);
    let cols = sliders.len().div_ceil(rows);
    let total = (width + 6.) * cols as f32;
    let top = (center.y - 14.)
        .min(r.bottom() - count as f32 * 34. - 6.)
        .max(r.top() + 5.);
    let mut left = (center.x + 28.).min(r.right() - total - 6.).max(r.left() + 6.);
    let area = Rect::from_min_size(pos2(left, top), vec2(total, count as f32 * 34.));
    if labels.iter().any(|(pt, _)| area.expand(9.).contains(*pt)) || left < center.x {
        left = (center.x - total - 22.).max(r.left() + 6.);
    }
    for (index, (i, key, prop, tint)) in sliders.into_iter().enumerate() {
        let x = left + (index / rows) as f32 * (width + 6.);
        let y = top + (index % rows) as f32 * 34.;
        let bounds = Rect::from_min_size(pos2(x, y), vec2(width, 32.));
        fill(p, bounds, c.panel);
        label(
            p,
            Rect::from_min_size(pos2(x + 7., y), vec2(width - 66., 17.)),
            &prop.label,
            12.,
            c.ink,
        );
        let value = prop.at(t);
        right(
            p,
            Rect::from_min_size(pos2(x + width - 65., y), vec2(58., 17.)),
            &format!("{value:.2}"),
            12.,
            tint,
        );
        let span = (prop.max - prop.min).max(0.0001);
        let frac = ((value - prop.min) / span).clamp(0., 1.) as f32;
        let start = pos2(x + 10., y + 23.);
        let end = pos2(x + width - 10., y + 23.);
        let thumb = start.lerp(end, frac);
        line(p, start, end, c.weak);
        line(p, start, thumb, tint);
        p.circle_filled(thumb, 4.5, tint);
        if !prop.track.locked {
            let gain = span.min(match key {
                "intensity" => 8.,
                "radius" if row.light() => 20.,
                _ => span,
            });
            handles.push(Gizmo {
                joint: None,
                mode: Transform::Adjust,
                axis: Some(i),
                direction: Vec2::X,
                center: start,
                tip: end,
                depth_gain: 0.,
                units: gain as f32 / (width - 20.),
                path: vec![],
            });
        }
    }
    if let Some(hover) = p.ctx().pointer_hover_pos()
        && let Some((tip, text)) = labels.iter().find(|(pt, _)| pt.distance(hover) < 12.)
    {
        let w = (text.chars().count() as f32 * 7.5 + 16.).min(264.);
        let b = Rect::from_min_size(
            pos2((tip.x + 12.).min(r.right() - w), (tip.y - 27.).max(r.top())),
            vec2(w, 23.),
        );
        fill(p, b, c.panel);
        label(p, b.shrink2(vec2(6., 0.)), text, 12., c.ink);
    }
    handles
}
