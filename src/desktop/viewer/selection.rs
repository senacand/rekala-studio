// SPDX-License-Identifier: MPL-2.0
//! One set of screen-space positions for drawing, hit tests and resize cursors.
//! Coordinates stay in viewer points so zoom and the output resolution do not
//! change the grab area.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Control {
    Spin,
    Resize(usize),
    Move,
}

pub(super) struct Outline {
    points: [Pos2; 8],
    center: Pos2,
    pivot: Pos2,
    spin: Option<Pos2>,
    allowed: [bool; 8],
    panel: bool,
    movable: bool,
    crop: bool,
    cut: [bool; 4],
}

fn spin_position(pts: &[Pos2; 8], viewport: Rect, panel: bool) -> Option<Pos2> {
    let edge = pts[1];
    let dir = edge - pts[5];
    if dir.length_sq() <= 0.001 {
        return None;
    }
    let up = dir.normalized();
    let outside = edge + up * 25.;
    let inner = viewport.shrink(10.);
    if inner.contains(outside) {
        return Some(outside);
    }
    let reach = if panel {
        22_f32.min(dir.length() * 0.25)
    } else {
        22.
    };
    let inside = edge - up * reach;
    inner.contains(inside).then_some(inside)
}

pub(super) fn safe_line(p: &Painter, a: Pos2, b: Pos2, ink: Color, width: f32) {
    if !a.is_finite() || !b.is_finite() {
        return;
    }
    p.line_segment([a, b], Stroke::new(width + 1.5, rgb(0x191b20)));
    p.line_segment([a, b], Stroke::new(width, ink));
}
fn glyph(p: &Painter, at: Pos2, size: f32, hot: bool, diamond: bool) {
    let n = if hot { 11. } else { size };
    for (side, tint) in [
        (n + 4., rgb(0x191b20)),
        (n, if hot { rgb(0x78e2d8) } else { rgb(0xf4f4f5) }),
    ] {
        if diamond {
            let radius = side * std::f32::consts::FRAC_1_SQRT_2;
            let v = [-Vec2::Y, Vec2::X, Vec2::Y, -Vec2::X].map(|d| at + d * radius);
            p.add(egui::Shape::convex_polygon(v.to_vec(), tint, Stroke::NONE));
        } else {
            fill(p, Rect::from_center_size(at, Vec2::splat(side)), tint);
        }
    }
}
impl Outline {
    pub(super) fn new(item: &CanvasItem, canvas: Rect, view: Rect, row: &Layer, crop: bool) -> Option<Self> {
        let points = control_points(item, canvas);
        if points.iter().any(|p| !p.is_finite()) {
            return None;
        }
        let across = points[2] - points[0];
        let down = points[6] - points[0];
        let area = (across.x * down.y - across.y * down.x).abs();
        if area < 1. || !area.is_finite() {
            return None;
        }
        let panel = matches!(row.kind.as_str(), "camera" | "feed");
        let inner = view.shrink(if panel { 8. } else { 10. });
        let allowed = std::array::from_fn(|i| {
            if !inner.contains(points[i]) {
                return false;
            }
            if crop {
                return true;
            }
            if i % 2 == 0 {
                return panel || row.prop("scale").is_some();
            }
            let axis = if i % 4 == 1 { "height" } else { "width" };
            !panel && row.prop(axis).is_some() && points[i - 1].distance(points[(i + 1) % 8]) >= 49.
        });
        let middle = points[0].lerp(points[4], 0.5);
        let center = middle.lerp(points[2].lerp(points[6], 0.5), 0.5);
        let unit = item.matrix.project_point3(Vec3::ZERO);
        let pivot = if unit.is_finite() {
            pos2(
                canvas.center().x + unit.x * canvas.width() * 0.5,
                canvas.center().y - unit.y * canvas.height() * 0.5,
            )
        } else {
            center
        };
        let can_turn = if panel {
            row.prop(row.rect_key("outRz")).is_some()
        } else {
            row.prop("rz").is_some()
        };
        let spin = if !crop && can_turn {
            spin_position(&points, view, panel)
        } else {
            None
        };
        let movable = inner.contains(center) && (panel || area > 800.);
        let [left, top, right, bottom] = item.crop;
        Some(Self {
            points,
            center,
            pivot,
            spin,
            allowed,
            panel,
            movable,
            crop,
            cut: [top > 0.00001, right < 0.99999, bottom < 0.99999, left > 0.00001],
        })
    }
    pub(super) fn at(&self, pos: Pos2) -> Option<Control> {
        let rotate = self
            .spin
            .is_some_and(|pt| pt.distance(pos) < if self.panel { 12. } else { 11. });
        if !self.panel && rotate {
            return Some(Control::Spin);
        }
        for parity in [0, 1] {
            let radius = if self.panel && parity == 0 { 13. } else { 11. };
            if let Some((i, _)) = (parity..8)
                .step_by(2)
                .filter(|&i| self.allowed[i])
                .map(|i| (i, self.points[i].distance(pos)))
                .filter(|(_, d)| *d < radius)
                .min_by(|a, b| a.1.total_cmp(&b.1))
            {
                return Some(Control::Resize(i));
            }
        }
        if self.crop {
            return crop::edge_at(&self.points, pos).map(Control::Resize);
        }
        if rotate {
            return Some(Control::Spin);
        }
        if !self.crop && self.movable && pos.distance(self.center) < 10. {
            return Some(Control::Move);
        }
        None
    }
    pub(super) fn gesture(&self, item: &CanvasItem, pos: Pos2, slide: bool) -> Option<Drag> {
        let hit = self
            .at(pos)
            .or_else(|| (self.crop && slide).then_some(Control::Move))?;
        if self.crop {
            return Some(Drag::Crop(crop::Gesture::start(item, hit, pos)));
        }
        match hit {
            Control::Resize(i) => Some(Drag::Corner(i, item.clone())),
            Control::Spin => Some(Drag::Spin(Turn::start(self.pivot, pos))),
            Control::Move => Some(Drag::Body),
        }
    }
    pub(super) fn paint(&self, p: &Painter, handles: bool, reframe: bool, hot: Option<Control>) {
        let white = rgb(0xf4f4f5);
        let cyan = rgb(0x78e2d8);
        let stroke = if reframe || hot == Some(Control::Move) {
            white
        } else {
            cyan
        };
        let pts = &self.points;
        for (i, cut) in self.cut.iter().enumerate() {
            safe_line(
                p,
                pts[2 * i],
                pts[(2 * i + 2) % 8],
                if *cut { rgb(0x6beba0) } else { stroke },
                if *cut { 2. } else { 1.5 },
            );
        }
        if !handles {
            return;
        }
        if reframe {
            for s in [Stroke::new(3., rgb(0x191b20)), Stroke::new(1.5, cyan)] {
                p.circle_stroke(self.center, 9., s);
                for dir in [Vec2::X, Vec2::Y] {
                    p.line_segment([self.center - dir * 14., self.center + dir * 14.], s);
                }
            }
            return;
        }
        if self.crop {
            for i in (0..8).step_by(2) {
                let a = pts[i];
                let b = pts[(i + 2) % 8];
                let prev = pts[(i + 6) % 8];
                let reach = 17_f32.min(b.distance(a) * 0.22).min(prev.distance(a) * 0.22);
                let c = if hot == Some(Control::Resize(i)) {
                    cyan
                } else {
                    white
                };
                for stop in [prev, b] {
                    safe_line(p, a, a + (stop - a).normalized() * reach, c, 3.);
                }
                let arm = (b - a).normalized() * reach * 0.6;
                let mid = pts[i + 1];
                safe_line(
                    p,
                    mid - arm,
                    mid + arm,
                    if hot == Some(Control::Resize(i + 1)) {
                        cyan
                    } else {
                        white
                    },
                    3.,
                );
                safe_line(
                    p,
                    a.lerp(b, 1. / 3.),
                    prev.lerp(pts[(i + 4) % 8], 1. / 3.),
                    white.gamma_multiply(0.5),
                    1.,
                );
            }
            return;
        }
        if let Some(spin) = self.spin {
            safe_line(p, pts[1], spin, stroke, 1.5);
            glyph(p, spin, 8., hot == Some(Control::Spin), true);
        }
        for (i, pt) in pts.iter().enumerate() {
            if self.allowed[i] {
                glyph(
                    p,
                    *pt,
                    if i % 2 == 0 { 8. } else { 6. },
                    hot == Some(Control::Resize(i)),
                    false,
                );
            }
        }
        if self.movable {
            glyph(p, self.center, 8., hot == Some(Control::Move), false);
        }
    }
}
pub(super) fn resize_cursor(delta: Vec2) -> CursorIcon {
    if delta.x.abs() > delta.y.abs() * 2.414214 {
        CursorIcon::ResizeHorizontal
    } else if delta.y.abs() > delta.x.abs() * 2.414214 {
        CursorIcon::ResizeVertical
    } else if delta.x * delta.y >= 0. {
        CursorIcon::ResizeNwSe
    } else {
        CursorIcon::ResizeNeSw
    }
}

/// Accumulate short signed arcs so crossing the discontinuity at ±180°
/// doesn't add or remove a revolution in the keyframe value.
#[derive(Clone, Copy)]
pub(super) struct Turn {
    pivot: Pos2,
    last: Pos2,
    degrees: f32,
    pub(super) snap: bool,
}
impl Turn {
    fn start(pivot: Pos2, at: Pos2) -> Self {
        Self {
            pivot,
            last: at,
            degrees: 0.,
            snap: false,
        }
    }
    pub(super) fn update(&mut self, at: Pos2, snap: bool, slow: bool) {
        let a = self.last - self.pivot;
        let b = at - self.pivot;
        if a.length_sq() > 0.01 && b.length_sq() > 0.01 {
            self.degrees +=
                (a.y * b.x - a.x * b.y).atan2(a.dot(b)).to_degrees() * if slow { 0.25 } else { 1. };
        }
        self.snap = snap && !slow;
        self.last = at;
    }
    pub(super) fn angle(&self, start: f64, constrain: bool) -> f64 {
        let angle = start + f64::from(self.degrees);
        let aim = (angle / 45.).round() * 45.;
        if constrain {
            (angle / 15.).round() * 15.
        } else if self.snap && (angle - aim).abs() < 2. {
            aim
        } else {
            angle
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keep_rotation_outside_until_obstructed() {
        let mut points = [pos2(200., 200.); 8];
        points[5] = pos2(200., 340.);
        let frame = Rect::from_min_max(Pos2::ZERO, pos2(400., 400.));
        assert_eq!(spin_position(&points, frame, false), Some(pos2(200., 175.)));
        points[1] = pos2(200., 20.);
        assert_eq!(spin_position(&points, frame, false), Some(pos2(200., 42.)));
        points[5] = pos2(200., 48.);
        assert_eq!(spin_position(&points, frame, true), Some(pos2(200., 27.)));
    }
    #[test]
    fn rotation_accumulates_across_wrap_and_snaps_absolute_values() {
        let mut t = Turn::start(Pos2::ZERO, pos2(-50., 1.));
        t.update(pos2(-50., -1.), true, false);
        assert!(t.angle(0., false).abs() < 3.);
        assert_eq!(t.angle(8., true), 0.);
        assert_eq!(t.angle(1., false), 0.);
        for p in [pos2(0., -50.), pos2(50., 0.), pos2(0., 50.), pos2(-50., 1.)] {
            t.update(p, false, false);
        }
        assert!((t.angle(0., false) + 360.).abs() < 0.01);
        assert_eq!(resize_cursor(vec2(70., 1.)), CursorIcon::ResizeHorizontal);
    }
}
