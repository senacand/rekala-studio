// SPDX-License-Identifier: MPL-2.0
//! Camera and light markers are laid out once per painted frame. Picking uses
//! that exact layout, including the displaced handles of co-located cameras.
use super::*;

pub(super) struct Mark<'a> {
    pub row: &'a Layer,
    origin: Pos2,
    icon: Rect,
}
impl Mark<'_> {
    pub fn hit(&self, point: Pos2) -> bool {
        self.icon.expand(2.).contains(point)
    }
    pub fn moved(&self) -> bool {
        self.origin.distance(self.icon.center()) > 1.
    }
}
fn location(origin: Pos2, view: Rect, avoid: Rect, taken: &[Mark<'_>]) -> Option<Pos2> {
    let bounds = view.shrink(16.);
    (0..=32)
        .map(|n| {
            if n == 0 {
                return origin;
            }
            let a = ((n - 1) % 8) as f32 + 0.5;
            let radius = 45. * (((n - 1) / 8 + 1) as f32);
            origin + Vec2::angled(a * std::f32::consts::FRAC_PI_4) * radius
        })
        .find(|&p| {
            bounds.contains(p)
                && !avoid.contains(p)
                && taken.iter().all(|m| m.icon.center().distance_sq(p) >= 34. * 34.)
        })
}

pub(super) fn layout<'a>(
    scene: &'a Source,
    lens: Lens,
    view: Rect,
    t: i32,
    selected: &[String],
) -> Vec<Mark<'a>> {
    let cameras = outputs::active_cameras(scene, t);
    let avoid = outputs::strip_bounds(view, cameras.len()).map_or(Rect::NOTHING, |r| r.expand(16.));
    let mut marks = Vec::new();
    for row in cameras.iter().copied().chain(
        scene
            .layers
            .iter()
            .filter(|l| {
                l.kind == "camera" && selected.contains(&l.id) && !cameras.iter().any(|v| v.id == l.id)
            })
            .map(Arc::as_ref),
    ) {
        let Some(eye) = lens.project(view.aspect_ratio(), row.xyz(t)) else {
            continue;
        };
        let origin = to_screen(view, eye);
        if view.contains(origin)
            && let Some(at) = location(origin, view, avoid, &marks)
        {
            marks.push(Mark {
                row,
                origin,
                icon: Rect::from_center_size(at, vec2(28., 22.)),
            });
        }
    }
    for row in scene
        .layers
        .iter()
        .filter(|l| l.light() && (l.visible(t) || selected.contains(&l.id)))
    {
        let Some(pt) = lens.project(view.aspect_ratio(), row.xyz(t)) else {
            continue;
        };
        let origin = to_screen(view, pt);
        if view.shrink(13.).contains(origin) {
            marks.push(Mark {
                row,
                origin,
                icon: Rect::from_center_size(origin, Vec2::splat(26.)),
            });
        }
    }
    marks
}

fn camera(p: &Painter, at: Pos2, tint: Color) {
    let (x, y) = (at.x.round(), at.y.round());
    fill(p, rect(x - 11., y - 6., 15., 12.), tint);
    fill(p, rect(x - 8., y - 8., 7., 2.), tint);
    for offset in [0., 1., 2.] {
        fill(
            p,
            rect(x + 5. + 2. * offset, y - 3. - offset, 2., 6. + 2. * offset),
            tint,
        );
    }
    fill(p, rect(x - 9., y - 4., 3., 3.), rgb(0x191b20));
}
fn light(row: &Layer, t: i32, eye: Vec3, tint: Color, wire: &dyn Fn(Vec3, Vec3, Color)) {
    let at = row.xyz(t);
    let ring = |center: Vec3, u: Vec3, v: Vec3, ink| {
        let mut last = center + u;
        for j in 1..=48 {
            let (s, c) = (j as f32 * std::f32::consts::PI / 24.).sin_cos();
            let next = center + c * u + s * v;
            wire(last, next, ink);
            last = next;
        }
    };
    if row.point_light(t) {
        let size = row.f("radius", t, 1.).max(0.);
        let [x, y, z] = [Vec3::X, Vec3::Y, Vec3::Z].map(|d| size * d);
        for (u, v) in [(x, y), (y, z), (z, x)] {
            ring(at, u, v, tint.linear_multiply(0.52));
        }
        return;
    }
    let rot = rotation(row, t);
    let (u, v, d) = (rot * Vec3::X, rot * Vec3::Y, rot * Vec3::Z);
    let sides = [u, -u, v, -v];
    if row.kind == "directional" {
        let distance = (at.distance(eye) * 0.26).max(0.2);
        let end = at + d * distance;
        wire(at, end, tint);
        ring(at, u * distance * 0.17, v * distance * 0.17, tint);
        for side in sides {
            let offset = side * distance * 0.16;
            wire(at + offset, end + offset, tint);
            wire(end, end + offset * 0.45 - d * distance * 0.13, tint);
        }
    } else {
        // Range is measured from the light to the cone rim, not to a
        // tangent plane. The inner ring marks the start of angular falloff.
        let distance = row.f("radius", t, 1.).max(0.);
        let outer = row.f("coneAngle", t, 45.).to_radians() * 0.5;
        let soft = row.f("coneSoft", t, 0.);
        wire(at, at + d * distance, tint);
        let cone = |angle: f32, ink| {
            let center = at + d * (distance * angle.cos());
            let radius = distance * angle.sin();
            ring(center, u * radius, v * radius, ink);
            for side in sides {
                wire(at, center + side * radius, ink);
            }
        };
        cone(outer, tint);
        if (0.01..0.99).contains(&soft) {
            cone(outer * (1. - soft), tint.linear_multiply(0.46));
        }
    }
}
pub(super) fn draw(
    app: &App,
    p: &Painter,
    marks: &[Mark<'_>],
    t: i32,
    eye: Vec3,
    path: &dyn Fn(Vec3, Vec3, Color),
) {
    let pointer = p.ctx().pointer_hover_pos();
    let label = rgb(0xf4f4f5);
    let handle = rgb(0x78e2d8);
    for mark in marks {
        let row = mark.row;
        let selected = app.e.focus.selected.contains(&row.id);
        let hot = pointer.is_some_and(|pt| mark.hit(pt));
        let tint = if selected || hot {
            handle
        } else if row.locked {
            Color::GRAY
        } else if row.light() {
            rgb(0xffd15e)
        } else {
            label
        };
        if mark.moved() {
            line(p, mark.origin, mark.icon.center(), label);
        }
        if row.light() && (selected || hot) {
            light(row, t, eye, tint, path);
        }
        fill(p, mark.icon, rgb(0x191b20));
        if row.light() {
            let icon = if row.kind == "directional" {
                Icon::Sun
            } else if row.point_light(t) {
                Icon::Bulb
            } else {
                Icon::Lens
            };
            app.kit.icon(p, mark.icon.center(), icon, 19., tint);
        } else {
            camera(p, mark.icon.center(), tint)
        }
        if selected {
            p.rect_stroke(mark.icon, 0, Stroke::new(1.5, tint), StrokeKind::Inside);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overlapping_cameras_keep_distinct_pick_targets() -> Result<()> {
        let mut e = Editor::empty(Arc::new(Catalog::load()?));
        e.file = Some("test.mvstudio".into());
        e.add_source("Studio", false, 180)?;
        for i in 0..9 {
            e.add("camera", &format!("Camera {i}"), "", "", 0)?;
        }
        let sc = e.scene()?;
        let point = sc
            .layers
            .iter()
            .find(|v| v.kind == "camera")
            .context("Camera missing")?
            .xyz(0);
        let lens = Lens {
            eye: point - Vec3::Z * 4.,
            target: point,
            ..Lens::default()
        };
        let marks = layout(sc, lens, rect(200., 91., 840., 426.), 0, &[]);
        assert_eq!(marks.len(), 9);
        assert_eq!(marks.iter().filter(|m| m.moved()).count(), 8);
        for mark in &marks {
            let hits: Vec<_> = marks
                .iter()
                .filter(|m| m.hit(mark.icon.center()))
                .map(|m| &m.row.id)
                .collect();
            assert_eq!(hits, vec![&mark.row.id]);
        }
        Ok(())
    }
    #[test]
    fn icon_avoids_tabs_and_edges() {
        let view = rect(0., 0., 300., 264.);
        let tabs = rect(0., 0., 300., 53.);
        for p in [pos2(0., 0.), pos2(299., 263.), pos2(50., 18.)] {
            assert!(
                location(p, view, tabs, &[])
                    .is_some_and(|c| view.shrink(16.).contains(c) && !tabs.contains(c))
            );
        }
    }
}
