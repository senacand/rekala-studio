// SPDX-License-Identifier: MPL-2.0
//! Check boxes, segmented values and switches.
use super::*;
use crate::metrics as m;

impl Kit {
    pub fn checkbox(
        &self,
        ui: &Ui,
        r: Rect,
        key: impl egui::AsIdSalt,
        title: &str,
        value: &mut bool,
    ) -> Response {
        let mut hit = control(ui, r, ("check", key), true);
        if hit.clicked() {
            *value = !*value;
            hit.mark_changed();
        }
        describe(&hit, egui::Role::CheckBox, title, true, Some(*value));
        let p = ui.painter();
        let c = self.colors;
        let face = Rect::from_center_size(r.left_center() + vec2(9., 0.), Vec2::splat(m::ICON));
        if *value {
            fill(p, face, c.teal);
            self.icon(p, face.center(), Icon::Check, 15., c.bar);
        } else {
            border(p, face, if hit.hovered() { c.teal } else { c.weak });
        }
        let caption = area(r, 27., 0., r.width() - 27., r.height());
        let text = ellipsis(p, title, m::ACTION, caption.width());
        label(
            p,
            caption,
            &text,
            m::ACTION,
            if hit.hovered() { c.teal } else { c.ink },
        );
        focus_control(&hit, p, c);
        if text == title {
            hit
        } else {
            hit.on_hover_text(title)
        }
    }

    pub fn add_checkbox(
        &self,
        ui: &mut Ui,
        key: impl egui::AsIdSalt,
        title: &str,
        value: &mut bool,
    ) -> Response {
        let width = measure(ui.painter(), title, m::ACTION) + 30.;
        let r = allocate(ui, width, 24.);
        self.checkbox(ui, r, key, title, value)
    }

    /// Each choice has its own keyboard target. The caller supplies value
    /// ordering and owns the edit.
    pub fn segmented<T: Copy + PartialEq + egui::AsIdSalt>(
        &self,
        ui: &Ui,
        r: Rect,
        key: impl egui::AsIdSalt,
        options: &[(T, &str)],
        value: &mut T,
    ) -> bool {
        let old = *value;
        for ((v, name), cell) in segments(r, options, 2., |_| 1.) {
            let button = Button::new((&key, v), name)
                .selected(v == *value)
                .text_size(m::BODY);
            if self.button(ui, cell, button).clicked() {
                *value = v;
            }
        }
        *value != old
    }
}
/// A labeled, two-state switch. The caller owns the hit area and action.
pub fn draw_toggle(p: &Painter, entry: Rect, c: Palette, on: bool, hovered: bool) {
    let tint = if on { c.teal } else { c.weak };
    let toggle = Rect::from_center_size(pos2(entry.right() - 18., entry.center().y), vec2(34., 18.));
    right(
        p,
        area(entry, 0., 0., entry.width() - 42., entry.height()),
        if on { "ON" } else { "OFF" },
        11.,
        if on { tint } else { c.ink },
    );
    if hovered {
        switch_shape(p, toggle.expand(1.), c.ink);
    }
    switch_shape(p, toggle, tint);
    let thumb = toggle.center() + vec2(if on { 8. } else { -8. }, 0.);
    switch_shape(
        p,
        Rect::from_center_size(thumb, Vec2::splat(14.)),
        if on { c.base } else { c.ink },
    );
    if on {
        let elbow = thumb + vec2(-1., 2.);
        let pen = Stroke::new(2., tint);
        p.line_segment([thumb - vec2(3., 0.), elbow], pen);
        p.line_segment([elbow, thumb + vec2(3., -2.)], pen);
    }
}

fn switch_shape(p: &Painter, bounds: Rect, color: Color) {
    for (dx, dy) in [(4., 0.), (2., 1.), (1., 2.), (0., 4.)] {
        fill(p, bounds.shrink2(vec2(dx, dy)), color);
    }
}
