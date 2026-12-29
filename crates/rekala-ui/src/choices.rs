// SPDX-License-Identifier: MPL-2.0
//! Check boxes, segmented values and switches.
use super::*;
use crate::metrics as m;

/// A property with two persistent states. Clicking returns an intent
/// to change it. Model writes and undo remain with the owner.
#[derive(Clone, Copy)]
#[must_use = "pass the switch to Kit::switch"]
pub struct Switch<'a> {
    key: egui::IdSalt,
    name: &'a str,
    on: bool,
    enabled: bool,
}

impl<'a> Switch<'a> {
    pub fn new(key: impl egui::AsIdSalt, name: &'a str, on: bool) -> Self {
        Self {
            key: egui::IdSalt::new(key),
            name,
            on,
            enabled: true,
        }
    }
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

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
            let button = Button::new((&key, v), name).choice(v == old).text_size(m::BODY);
            if self.button(ui, cell, button).clicked() {
                *value = v;
            }
        }
        *value != old
    }

    /// An on/off property with a stable name. The owner commits the edit
    /// (including undo, keyframes and secondary clicks).
    pub fn switch(&self, ui: &Ui, r: Rect, spec: Switch<'_>) -> Response {
        let enabled = spec.enabled && ui.is_enabled() && r.is_positive();
        let hit = control(ui, r, ("switch", spec.key), enabled);
        describe(&hit, egui::Role::Switch, spec.name, enabled, Some(spec.on));
        if r.is_positive() {
            let mut p = ui.painter().with_clip_rect(r);
            if !spec.enabled && ui.is_enabled() {
                p.multiply_opacity(0.55);
            }
            draw_switch(&p, r, self.colors, spec.on, hit.hovered() && enabled);
            focus_control(&hit, &p, self.colors);
        }
        hit
    }
}

fn draw_switch(p: &Painter, r: Rect, c: Palette, on: bool, hovered: bool) {
    let compact = r.height() < 23.;
    let max_height = if compact { 14. } else { 18. };
    let h = (r.height() - 2.)
        .min((r.width() - 2.) * 0.5)
        .clamp(0., max_height);
    if h < 6. {
        return;
    }
    let w = h * 2. - 2.;
    let show_label = r.width() >= w + 34.;
    let center = if show_label {
        r.right_center() - vec2(1. + w * 0.5, 0.)
    } else {
        r.center()
    };
    let rail = Rect::from_center_size(center, vec2(w, h));
    let tint = if on { c.teal } else { c.weak };
    if show_label {
        right(
            p,
            area(r, 0., 0., rail.left() - r.left() - 7., r.height()),
            if on { "ON" } else { "OFF" },
            11.,
            if on { tint } else { c.secondary },
        );
    }
    let radius = h * 0.5;
    let edge = if hovered { c.ink } else { tint };
    let fill = match (on, compact) {
        (true, false) => tint,
        (true, true) => c.active,
        _ => c.field,
    };
    p.rect(rail, radius, fill, Stroke::new(1., edge), StrokeKind::Inside);
    let thumb = center + vec2(if on { 1. } else { -1. }, 0.) * (w - h) * 0.5;
    p.circle_filled(thumb, radius - 2., if on && !compact { c.base } else { edge });
    if on && h >= 16. {
        let elbow = thumb + vec2(-1., 2.);
        let pen = Stroke::new(1.8, tint);
        p.line_segment([thumb - vec2(3.5, 0.5), elbow], pen);
        p.line_segment([elbow, thumb + vec2(3.5, -2.5)], pen);
    }
}
