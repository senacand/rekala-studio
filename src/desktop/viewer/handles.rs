// SPDX-License-Identifier: MPL-2.0
//! Handle geometry shared by overlay paint and pointer hit testing.
use super::*;
impl App {
    pub(super) fn handles_for(&self, item: &CanvasItem, r: Rect) -> Vec<(String, String, Pos2)> {
        let Some(row) = self
            .e
            .current()
            .filter(|l| l.id == item.id && self.canvas.pin_layer == l.id)
        else {
            return vec![];
        };
        row.pins()
            .iter()
            .map(|pin| {
                let at = glam::Vec2::new(
                    row.f(&pin.key("x"), self.e.focus.time, pin.u as f32),
                    row.f(&pin.key("y"), self.e.focus.time, pin.v as f32),
                );
                (pin.id.clone(), pin.name.clone(), to_screen(r, item.project(at)))
            })
            .collect()
    }
    fn draw_pose(&self, p: &Painter, canvas: Rect, view: Rect, item: &CanvasItem) {
        let Some(l) = self.e.current() else {
            return;
        };
        let c = self.kit.colors;
        if self.canvas.mesh {
            item.trace_pose(|a, b| {
                let pts = [a, b].map(|uv| to_screen(canvas, uv));
                if pts.iter().all(|&pt| view.contains(pt)) {
                    p.line_segment(pts, Stroke::new(1., egui::Color32::from_white_alpha(107)));
                }
            });
        }
        let pts = self.handles_for(item, canvas);
        let hover = p
            .ctx()
            .input(|i| i.pointer.hover_pos())
            .filter(|pt| view.contains(*pt))
            .and_then(|pt| {
                pts.iter()
                    .filter(|(_, _, at)| at.distance(pt) < 13.)
                    .min_by(|a, b| a.2.distance(pt).total_cmp(&b.2.distance(pt)))
                    .map(|x| x.0.as_str())
            });
        let dark = rgb(0x0a0f17);
        for (id, name, point) in &pts {
            let at = *point;
            if !view.expand(10.).contains(at) {
                continue;
            }
            let active = id == &self.canvas.pin;
            let hot = hover == Some(id.as_str());
            if active && let Some(pin) = l.pins().into_iter().find(|v| &v.id == id) {
                let origin = to_screen(canvas, item.project(glam::Vec2::new(pin.u as f32, pin.v as f32)));
                if view.expand(8.).contains(origin) && origin.distance(at) > 18. {
                    p.line_segment(
                        [origin, at],
                        Stroke::new(2., egui::Color32::from_black_alpha(127)),
                    );
                    p.line_segment([origin, at], Stroke::new(1., egui::Color32::WHITE));
                    self.kit.icon(p, origin, Icon::Circle, 12., egui::Color32::WHITE);
                }
            }
            let size = if active || hot { 9. } else { 8. };
            p.circle_filled(at, size, dark);
            p.circle_filled(
                at,
                size - 2.,
                if active {
                    c.amber
                } else if hot {
                    egui::Color32::WHITE
                } else {
                    c.teal
                },
            );
            p.circle_filled(at, size - 5.5, rgb(0x141c24));
            if view.width() > 116. && (hot || active && hover.is_none()) {
                let w = (measure(p, name, 12.) + 16.).min(165.).min(view.width() - 8.);
                let x = (at.x + 11.).clamp(view.left() + 4., view.right() - w - 4.);
                let y = if at.y < view.top() + 30. {
                    at.y + 10.
                } else {
                    at.y - 29.
                };
                let tag = rect(x, y, w, 21.);
                fill(p, tag, dark.gamma_multiply(0.92));
                center(
                    p,
                    tag,
                    &ellipsis(p, name, 12., w - 11.),
                    12.,
                    egui::Color32::WHITE,
                );
            }
        }
    }
    pub(super) fn paint_handles(&self, p: &Painter, r: Rect, view: Rect) {
        let (pointer, alt) = p.ctx().input(|i| (i.pointer.hover_pos(), i.modifiers.alt));
        let Some(scene) = self.e.active() else {
            return;
        };
        let Some(frame) = self.preview.frame() else { return };
        for item in frame
            .items
            .iter()
            .filter(|x| self.e.focus.selected.contains(&x.id))
        {
            if item.id == self.canvas.pin_layer {
                self.draw_pose(p, r, view, item);
                continue;
            }
            let Some(row) = scene.layer(&item.id) else {
                continue;
            };
            let selected = item.id == self.e.focus.primary() && !item.locked;
            let crop = self.canvas.cropping == item.id
                || matches!(&self.canvas.drag,Some(Drag::Crop(g)) if g.item.id==item.id)
                || (selected && alt && self.canvas.drag.is_none() && self.e.focus.selected.len() == 1);
            let Some(outline) = Outline::new(item, r, view, row, crop) else {
                continue;
            };
            let hot = if !selected {
                None
            } else {
                match &self.canvas.drag {
                    Some(Drag::Spin(_)) => Some(Control::Spin),
                    Some(Drag::Corner(i, _)) => Some(Control::Resize(*i)),
                    Some(Drag::Crop(g)) => Some(g.control),
                    None => pointer.and_then(|pos| outline.at(pos)),
                    _ => None,
                }
            };
            outline.paint(p, selected, item.id == self.canvas.reframe, hot);
        }
    }
    pub(super) fn canvas_hit(
        &self,
        r: Rect,
        view: Rect,
        pos: Pos2,
        mods: egui::Modifiers,
        dragging: bool,
        handles_only: bool,
    ) -> (Vec<String>, Option<Drag>) {
        if let Some(item) = self.framing_item(r, pos) {
            return (vec![item.id.clone()], Some(Drag::Reframe(item.clone(), pos)));
        }
        let mut owners = vec![];
        if let Some(frame) = self.preview.frame() {
            for item in frame.items.iter().rev().filter(|x| !x.locked) {
                if item.id == self.e.focus.primary()
                    && item.id != self.canvas.pin_layer
                    && !self.e.focus.playing
                    && let Some(row) = self.e.active().and_then(|s| s.layer(&item.id))
                    && let Some(outline) = Outline::new(
                        item,
                        r,
                        view,
                        row,
                        (mods.alt && self.e.focus.selected.len() == 1) || self.canvas.cropping == item.id,
                    )
                    && let Some(control) = outline.gesture(
                        item,
                        pos,
                        self.canvas.cropping == item.id && item.contains(to_unit(r, pos)),
                    )
                    && (dragging || !matches!(control, Drag::Body))
                {
                    return (vec![item.id.clone()], Some(control));
                }
                if !handles_only
                    && r.contains(pos)
                    && item.contains(to_unit(r, pos))
                    && !owners.contains(&item.id)
                {
                    owners.push(item.id.clone())
                }
            }
        }
        (owners, None)
    }
}
