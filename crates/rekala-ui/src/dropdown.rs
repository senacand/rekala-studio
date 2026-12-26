// SPDX-License-Identifier: MPL-2.0
//! Read-only choice trigger. The owner decides whether to open a popup,
//! a searchable picker or another window.
use super::*;
use crate::metrics as m;

#[derive(Clone, Copy)]
#[must_use]
pub struct Dropdown<'a> {
    key: egui::IdSalt,
    text: &'a str,
    hint: &'a str,
    icon: Icon,
    field: bool,
    leading: f32,
}
impl<'a> Dropdown<'a> {
    pub fn new(key: impl egui::AsIdSalt, text: &'a str) -> Self {
        Self {
            key: egui::IdSalt::new(key),
            text,
            hint: text,
            icon: Icon::Blank,
            field: false,
            leading: 0.,
        }
    }
    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = hint;
        self
    }
    /// Reserve part of the control for a caller-drawn thumbnail or swatch.
    pub fn leading_space(mut self, width: f32) -> Self {
        self.leading = width.max(0.);
        self
    }
    pub fn field(mut self, icon: Icon) -> Self {
        self.field = true;
        self.icon = icon;
        self
    }
}
impl Kit {
    pub fn dropdown(&self, ui: &Ui, r: Rect, desc: Dropdown<'_>) -> Response {
        let hit = control(ui, r, ("dropdown", desc.key), true);
        let c = self.colors;
        let p = ui.painter();
        describe(&hit, egui::Role::ComboBox, desc.text, true, None);
        let (inset, px, bg) = if desc.field {
            (37., m::ACTION, c.field)
        } else {
            (8., m::COMPACT, c.control)
        };
        fill(p, r, if hit.hovered() { c.hover } else { bg });
        if !desc.icon.is_empty() {
            self.icon(
                p,
                r.left_center() + vec2(19., 0.),
                desc.icon,
                m::ICON,
                c.secondary,
            );
        }
        let inset = inset + desc.leading;
        let room = area(
            r,
            inset,
            0.,
            r.width() - inset - if desc.field { 31. } else { 25. },
            r.height(),
        );
        label(p, room, &ellipsis(p, desc.text, px, room.width()), px, c.ink);
        self.icon(
            p,
            r.right_center() - vec2(if desc.field { 16. } else { 15. }, 0.),
            Icon::Down,
            m::ICON,
            c.secondary,
        );
        focus_control(&hit, p, c);
        hit.on_hover_text(desc.hint)
    }
}
