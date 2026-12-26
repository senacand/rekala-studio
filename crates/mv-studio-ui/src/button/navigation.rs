// SPDX-License-Identifier: MPL-2.0
//! Two presentations of the same library navigation tab. The host chooses
//! a density from the space reserved for this group, never from the caption.
use super::*;
use crate::metrics as m;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Navigation {
    Row,
    Stacked { size: f32 },
}
impl Navigation {
    pub fn for_width(width: f32) -> Self {
        if width >= 520. {
            Self::Row
        } else {
            Self::Stacked {
                size: if width < 236. {
                    10.
                } else if width < 298. {
                    11.
                } else {
                    m::COMPACT
                },
            }
        }
    }
}
impl Kit {
    pub fn navigation_tab(&self, ui: &Ui, r: Rect, mode: Navigation, button: Button<'_>) -> Response {
        let hit = control(ui, r, ("navigation", button.key), button.enabled);
        let selected = button.selected == Some(true);
        describe(
            &hit,
            egui::Role::Tab,
            button.name(),
            button.enabled,
            Some(selected),
        );
        let c = self.colors;
        let p = ui.painter();
        let ink = if !button.enabled || !ui.is_enabled() {
            c.weak
        } else if selected {
            c.teal
        } else {
            c.ink
        };
        if hit.hovered() && button.enabled {
            fill(p, r, c.hover)
        }
        if selected {
            underline(p, r.shrink2(vec2(6., 0.)).translate(Vec2::Y), c.teal)
        }
        match mode {
            Navigation::Row => {
                self.paint_caption(
                    p,
                    r,
                    button.icon,
                    button.title,
                    m::BODY,
                    Face {
                        ink,
                        ..button.face(c, false, false)
                    },
                );
            }
            Navigation::Stacked { size } => {
                self.icon(p, r.center_top() + vec2(0., 10.), button.icon, m::ICON, ink);
                center(
                    p,
                    area(
                        r,
                        0.,
                        if p.pixels_per_point() < 1. { 17. } else { 16. },
                        r.width(),
                        19.,
                    ),
                    button.title,
                    size,
                    ink,
                );
            }
        }
        focus_control(&hit, p, c);
        if !button.hint.is_empty() {
            hit.on_hover_text(button.hint)
        } else if matches!(mode,Navigation::Stacked {size} if measure(p,button.title,size)>r.width()) {
            hit.on_hover_text(button.title)
        } else {
            hit
        }
    }
}
