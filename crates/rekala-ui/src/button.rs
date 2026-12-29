// SPDX-License-Identifier: MPL-2.0
//! Stateless buttons for measured toolbars and flowing forms. Use a stable
//! intent as the ID. Neither changing text nor a resize should steal a press.
use super::*;
use crate::metrics as m;
mod navigation;
pub use navigation::Navigation;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Style {
    Standard,
    Flat,
    Primary,
    Warning,
}

#[derive(Clone, Copy)]
#[must_use = "pass the button to Kit::button or Kit::add_button"]
pub struct Button<'a> {
    key: egui::IdSalt,
    title: &'a str,
    icon: Icon,
    hint: &'a str,
    style: Style,
    selected: Option<bool>,
    enabled: bool,
    role: egui::Role,
    size: Option<f32>,
    offset: Vec2,
}

impl<'a> Button<'a> {
    /// The key is scoped to the enclosing UI. In a list use (action, item_id).
    pub fn new(key: impl egui::AsIdSalt, title: &'a str) -> Self {
        Self {
            key: egui::IdSalt::new(key),
            title,
            icon: Icon::Blank,
            hint: "",
            style: Style::Standard,
            selected: None,
            enabled: true,
            role: egui::Role::Button,
            size: None,
            offset: Vec2::ZERO,
        }
    }
    pub fn icon_only(key: impl egui::AsIdSalt, icon: Icon, name: &'a str) -> Self {
        Self::new(key, "").icon(icon).hint(name).flat()
    }
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = icon;
        self
    }
    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = hint;
        self
    }
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
    pub fn flat(mut self) -> Self {
        self.style = Style::Flat;
        self
    }
    pub fn primary(mut self) -> Self {
        self.style = Style::Primary;
        self
    }
    /// Draw attention to a recoverable problem without giving it primary action emphasis.
    pub fn warning(mut self) -> Self {
        self.style = Style::Warning;
        self
    }
    pub fn selected(mut self, value: bool) -> Self {
        self.selected = Some(value);
        self
    }
    pub fn tab(mut self, value: bool) -> Self {
        self.role = egui::Role::Tab;
        self.selected(value)
    }
    pub fn menu(mut self, open: bool) -> Self {
        self.role = egui::Role::MenuItem;
        self.flat().large().selected(open)
    }
    pub fn text_size(mut self, size: f32) -> Self {
        self.size = Some(size);
        self
    }
    pub fn compact(self) -> Self {
        self.text_size(m::COMPACT)
    }
    pub fn large(self) -> Self {
        self.text_size(m::ACTION)
    }
    /// Optical adjustment to the contents only. The hit area never moves.
    pub fn offset(mut self, offset: Vec2) -> Self {
        self.offset = offset;
        self
    }

    fn name(self) -> &'a str {
        if !self.title.is_empty() {
            self.title
        } else if !self.hint.is_empty() {
            self.hint
        } else {
            self.icon.name()
        }
    }
    fn face(self, c: Palette, hovered: bool, pressed: bool) -> Face {
        let plain = |bg, ink| Face {
            bg,
            ink,
            marked: false,
            reverse: false,
        };
        if !self.enabled {
            let bg = if self.role == egui::Role::Tab {
                c.control.gamma_multiply(0.5)
            } else {
                Color::TRANSPARENT
            };
            return plain(bg, c.weak);
        }
        if self.selected == Some(true) {
            return Face {
                marked: true,
                ..plain(c.active, c.teal)
            };
        }
        if self.style == Style::Primary {
            let bg = if pressed {
                c.hot
            } else if hovered {
                c.accent_hover
            } else {
                c.accent
            };
            return Face {
                reverse: true,
                ..plain(bg, c.on_accent)
            };
        }
        if pressed {
            return plain(c.active, c.teal);
        }
        let bg = match (hovered, self.style) {
            (true, _) => c.hover,
            (_, Style::Flat) => Color::TRANSPARENT,
            _ => c.control,
        };
        plain(
            bg,
            if self.style == Style::Warning {
                c.amber
            } else {
                c.ink
            },
        )
    }
}

#[derive(Clone, Copy)]
struct Face {
    bg: Color,
    ink: Color,
    marked: bool,
    reverse: bool,
}

impl Kit {
    /// Draw a button in a precomputed rectangle. Does not advance the layout.
    pub fn button(&self, ui: &Ui, r: Rect, mut button: Button<'_>) -> Response {
        button.enabled &= ui.is_enabled() && r.is_positive();
        let hit = control(ui, r, ("button", button.key), button.enabled);
        describe(&hit, button.role, button.name(), button.enabled, button.selected);
        let face = button.face(self.colors, hit.hovered(), hit.is_pointer_button_down_on());
        let p = ui.painter();
        if face.bg != Color::TRANSPARENT {
            fill(p, r, face.bg);
        }
        if face.marked {
            underline(p, r, self.colors.edge);
        }
        let size = button
            .size
            .unwrap_or(if r.height() <= 25. { m::COMPACT } else { m::BODY });
        let collapsed = self.paint_caption(
            p,
            r.translate(button.offset),
            button.icon,
            button.title,
            size,
            face,
        );
        focus_control(&hit, p, self.colors);
        let hint = if button.hint.is_empty() && collapsed {
            button.title
        } else {
            button.hint
        };
        if hint.is_empty() {
            hit
        } else {
            hit.on_hover_text(hint)
        }
    }

    /// Draw a row of equal-width actions, with a typed result. Rendering
    /// always visits every cell, including the frame that receives a click.
    pub fn button_row<T, const N: usize>(
        &self,
        ui: &Ui,
        r: Rect,
        gap: f32,
        actions: [(Button<'_>, T); N],
    ) -> Option<T> {
        let mut picked = None;
        for ((button, action), (_, cell)) in actions.into_iter().zip(segments(r, &[(); N], gap, |_| 1.)) {
            if self.button(ui, cell, button).clicked() {
                picked = Some(action);
            }
        }
        picked
    }

    /// Add an intrinsically sized button to an egui row or column.
    pub fn add_button(&self, ui: &mut Ui, button: Button<'_>) -> Response {
        let size = button.size.unwrap_or(m::BODY);
        let icon = if button.icon.is_empty() {
            0.
        } else {
            m::ICON + m::GAP
        };
        let width = measure(ui.painter(), button.title, size) + icon + 20.;
        let rect = allocate(ui, width, m::CONTROL_HEIGHT);
        self.button(ui, rect, button)
    }

    /// Add a full-width action at the current layout position.
    pub fn wide_button(&self, ui: &mut Ui, button: Button<'_>) -> Response {
        let r = allocate(ui, ui.available_width(), m::CONTROL_HEIGHT);
        self.button(ui, r, button)
    }

    // A collapsed label still has a full accessible name and a tooltip.
    fn paint_caption(&self, p: &Painter, r: Rect, icon: Icon, title: &str, sz: f32, face: Face) -> bool {
        let ink = face.ink;
        if !r.is_positive() {
            return false;
        }
        if icon.is_empty() {
            let caption = typography::fit_caption(p, title, sz, r.width());
            let shortened = caption != title;
            let title = caption.as_ref();
            if face.reverse {
                self.button_ink.paint(p, r, Align2::CENTER_CENTER, title, sz, ink);
            } else {
                center(p, r, title, sz, ink)
            }
            return shortened;
        }
        let p = &p.with_clip_rect(r);
        let px = if r.height() >= 30. { m::LARGE_ICON } else { m::ICON };
        let gap = if r.width() >= 86. { 6. } else { m::GAP };
        if title.is_empty() {
            self.icon(p, r.center(), icon, px, ink);
            return false;
        }
        let measured = measure(p, title, sz);
        let available = (r.width() - gap - px - 5.).max(0.);
        let (width, sz) = if measured > available && measured - available < 5. {
            let adjusted = sz * (available / measured).max(0.94);
            (measure(p, title, adjusted), adjusted)
        } else {
            (measured, sz)
        };
        if width > available + 0.75 {
            self.icon(p, r.center(), icon, px, ink);
            return true;
        }
        let x = (r.center().x - (width + gap + px) * 0.5).round_ties_even();
        self.icon(p, pos2(x + px * 0.5, r.center().y), icon, px, ink);
        let bounds = rect(x + px + gap, r.top(), width + 3., r.height());
        if face.reverse {
            self.button_ink
                .paint(p, bounds, Align2::LEFT_CENTER, title, sz, ink);
        } else {
            label(p, bounds, title, sz, ink)
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(c: Color) -> f32 {
        let rgb = egui::Rgba::from(c);
        0.2126 * rgb.r() + 0.7152 * rgb.g() + 0.0722 * rgb.b()
    }

    #[test]
    fn enabled_labels_have_contrast_in_both_themes() {
        for light in [false, true] {
            let c = Palette::new(light);
            let button = Button::new("sample", "Sample");
            for variant in [
                button,
                button.primary(),
                button.flat(),
                button.tab(true),
                button.menu(true),
            ] {
                for (hovered, pressed) in [(false, false), (true, false), (true, true)] {
                    let face = variant.face(c, hovered, pressed);
                    for behind in [c.panel, c.bar, c.raised] {
                        let bg = if face.bg == Color::TRANSPARENT {
                            behind
                        } else {
                            face.bg
                        };
                        let a = luminance(face.ink);
                        let b = luminance(bg);
                        let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
                        assert!(
                            ratio >= 4.5,
                            "Button {:?} on {bg:?} has contrast {ratio}",
                            face.ink
                        );
                    }
                }
            }
        }
    }
}
