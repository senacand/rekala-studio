// SPDX-License-Identifier: MPL-2.0
//! Crop manipulations operate on the rectangle at mouse-down. Re-projecting
//! against each new preview frame feeds the previous trim back into the drag.
use super::*;

pub(super) fn edge_at(points: &[Pos2; 8], p: Pos2) -> Option<usize> {
    (0..8)
        .step_by(2)
        .map(|i| {
            let a = points[i];
            let edge = points[(i + 2) % 8] - a;
            let t = ((p - a).dot(edge) / edge.length_sq().max(0.001)).clamp(0., 1.);
            (i + 1, (p - a - t * edge).length_sq())
        })
        .filter(|(_, d)| *d < 36.)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|v| v.0)
}

fn bounds(control: Control, initial: [f32; 4], delta: glam::Vec2) -> [f32; 4] {
    let [l, t, r, b] = initial;
    if let Control::Resize(i) = control {
        // Handle numbers start at the top left and alternate corner, side.
        let mut rect = initial;
        if matches!(i, 0 | 6 | 7) {
            rect[0] = (l + delta.x).clamp(0., (r - 0.005).max(0.))
        }
        if matches!(i, 2..=4) {
            rect[2] = (r + delta.x).clamp((l + 0.005).min(1.), 1.)
        }
        if i <= 2 {
            rect[1] = (t + delta.y).clamp(0., (b - 0.005).max(0.))
        }
        if matches!(i, 4..=6) {
            rect[3] = (b + delta.y).clamp((t + 0.005).min(1.), 1.)
        }
        rect
    } else {
        let dx = delta.x.max(-l).min(1. - r);
        let dy = delta.y.max(-t).min(1. - b);
        [l + dx, t + dy, r + dx, b + dy]
    }
}

#[derive(Clone)]
pub(super) struct Gesture {
    pub item: CanvasItem,
    pub control: Control,
    previous: Pos2,
    travel: glam::Vec2,
}
impl Gesture {
    pub fn start(item: &CanvasItem, control: Control, p: Pos2) -> Self {
        Self {
            item: item.clone(),
            control,
            previous: p,
            travel: glam::Vec2::ZERO,
        }
    }
    pub fn advance(&mut self, canvas: Rect, p: Pos2, fine: bool) {
        let uv = |point| self.item.unproject(to_unit(canvas, point));
        if let Some(a) = uv(self.previous)
            && let Some(b) = uv(p)
        {
            let next = self.travel + (b - a) * if fine { 0.25 } else { 1. };
            if next.is_finite() {
                self.travel = next;
            }
        }
        self.previous = p;
    }
    pub fn apply(&self, project: &mut Project, focus: &Focus) -> Result<()> {
        let row = project.source_mut(&focus.source)?.layer_mut(&self.item.id)?;
        let t = focus.time;
        let area = bounds(self.control, self.item.crop, self.travel);
        let fields = if row.camera_rect() {
            ["outClipLeft", "outClipTop", "outClipRight", "outClipBottom"]
        } else {
            ["clipLeft", "clipTop", "clipRight", "clipBottom"]
        };
        for (i, k) in fields.into_iter().enumerate() {
            if (area[i] - self.item.crop[i]).abs() > 0.000001 {
                row.set(row.rect_key(k), t, area[i].into())?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pan_crop_keeps_its_size_and_stays_inside_source() {
        let initial = [0.25, 0.125, 0.75, 0.625];
        let next = bounds(Control::Move, initial, glam::vec2(0.75, -1.));
        assert_eq!(next, [0.5, 0., 1., 0.5]);
    }
    #[test]
    fn dragging_side_leaves_other_edges_unchanged_and_cannot_invert() {
        let result = bounds(Control::Resize(7), [0., 0., 1., 1.], glam::vec2(2., 2.));
        assert_eq!(result, [0.995, 0., 1., 1.]);
    }
    #[test]
    fn hit_anywhere_along_a_rotated_side_but_not_beyond_it() {
        let mut pts = [Pos2::ZERO; 8];
        pts[0] = pos2(35., 130.);
        pts[2] = pos2(235., 30.);
        pts[4] = pos2(305., 170.);
        pts[6] = pos2(105., 270.);
        assert_eq!(edge_at(&pts, pos2(75., 108.)), Some(1));
        assert_eq!(edge_at(&pts, pos2(259., 18.)), None);
    }
}
