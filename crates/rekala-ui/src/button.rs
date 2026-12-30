// SPDX-License-Identifier: MPL-2.0
//! Stateless buttons for measured toolbars and flowing forms. Use a stable
//! intent as the ID. Neither changing text nor a resize should steal a press.
use super::*;
use crate::metrics as m;
mod appearance;
mod navigation;
use appearance::{Face, Mark, Purpose};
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
    purpose: Purpose,
    enabled: bool,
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
            purpose: Purpose::Action,
            enabled: true,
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
    /// A persistent on/off tool. Keep the label stable in both states.
    pub fn toggle(mut self, on: bool) -> Self {
        self.purpose = Purpose::Toggle(on);
        self
    }
    /// One of several mutually exclusive values or tools.
    pub fn choice(mut self, current: bool) -> Self {
        self.purpose = Purpose::Choice(current);
        self
    }
    /// A command that opens details about a status, without changing it.
    pub fn status(mut self, show: bool) -> Self {
        self.purpose = if show { Purpose::Status } else { Purpose::Action };
        self
    }
    /// A pending action. Use status for ordinary states without a dot.
    pub fn notification(mut self) -> Self {
        self.purpose = Purpose::Notification;
        self
    }
    /// Navigation between peer panels. Only the current tab gets a baseline.
    pub fn tab(mut self, current: bool) -> Self {
        self.purpose = Purpose::Tab(current);
        self
    }
    pub fn menu(mut self, open: bool) -> Self {
        self.purpose = Purpose::Menu(open);
        self.flat().large()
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
}

impl Kit {
    /// The same surface and semantics for captions, illustrated choices and stacked tabs.
    fn button_surface(
        &self,
        ui: &Ui,
        r: Rect,
        scope: &'static str,
        mut button: Button<'_>,
    ) -> (Response, Face) {
        button.enabled &= ui.is_enabled() && r.is_positive();
        let hit = control(ui, r, (scope, button.key), button.enabled);
        let (role, state) = button.purpose.semantics();
        describe(&hit, role, button.name(), button.enabled, state);
        if let Purpose::Menu(open) | Purpose::MenuButton(open) = button.purpose {
            hit.ctx.accesskit_node_builder(hit.id, |node| {
                node.set_has_popup(egui::accesskit::HasPopup::Menu);
                node.set_expanded(open);
            });
        }
        let face = button.face(self.colors, hit.hovered(), hit.is_pointer_button_down_on());
        face.paint(ui.painter(), r, self.colors);
        (hit, face)
    }

    /// A mutually exclusive value with a custom illustration. Draw only the content
    /// inside the returned rectangle. The kit owns the frame, state and keyboard target.
    pub fn choice_tile(
        &self,
        ui: &Ui,
        r: Rect,
        key: impl egui::AsIdSalt,
        name: &str,
        current: bool,
    ) -> Response {
        let (hit, _) = self.button_surface(ui, r, "choice tile", Button::new(key, name).choice(current));
        focus_control(&hit, ui.painter(), self.colors);
        hit
    }

    /// A named command menu outside the menu bar. Keep the same hit target
    /// when the title changes or is truncated. Pass the root menu's opener ID.
    pub fn menu_trigger(&self, ui: &Ui, r: Rect, button: Button<'_>, opener: Option<egui::Id>) -> Response {
        let open = opener == Some(ui.make_persistent_id(("menu trigger", button.key)));
        let button = Button {
            purpose: Purpose::MenuButton(open),
            ..button
        };
        let (hit, face) = self.button_surface(ui, r, "menu trigger", button);
        let p = ui.painter();
        let size = button.size.unwrap_or(m::BODY);
        let room = area(r, 14., 0., (r.width() - 38.).max(0.), r.height());
        if room.width() > size {
            label(
                p,
                room,
                &ellipsis(p, button.title, size, room.width()),
                size,
                face.ink,
            );
        }
        let ink = if open {
            self.colors.teal
        } else {
            self.colors.secondary
        };
        self.icon(p, r.right_center() - vec2(13., 0.), Icon::Down, 14., ink);
        focus_control(&hit, p, self.colors);
        hit.on_hover_text(if button.hint.is_empty() {
            button.title
        } else {
            button.hint
        })
    }

    /// Draw a button in a precomputed rectangle. Does not advance the layout.
    pub fn button(&self, ui: &Ui, r: Rect, button: Button<'_>) -> Response {
        let (hit, face) = self.button_surface(ui, r, "button", button);
        let p = ui.painter();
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
            // A check and its caption read as one centred label. If the
            // cell is too narrow, keep the full name and the choice frame.
            if matches!(face.mark, Mark::Choice | Mark::Dot) {
                let width = measure(p, title, sz);
                let slot = if width + 30. <= r.width() { 20. } else { 16. };
                if width + slot + 5. <= r.width() {
                    let left = r.center().x - (width + slot) * 0.5;
                    let at = pos2(left + 6., r.center().y);
                    if face.mark == Mark::Choice {
                        self.icon(p, at, Icon::Check, 14., self.colors.teal);
                    } else {
                        p.circle_filled(at, 3., self.colors.edge);
                    }
                    label(
                        p,
                        rect(left + slot, r.top(), width + 2., r.height()),
                        title,
                        sz,
                        ink,
                    );
                    return false;
                }
            }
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
        let paint_icon = |center| {
            self.icon(p, center, icon, px, ink);
            if face.mark == Mark::Dot {
                let point = center + vec2(0.40, -0.40) * px;
                p.circle_filled(point, 4.5, face.bg);
                p.circle_filled(point, 3., self.colors.edge);
            }
        };
        let gap = if r.width() >= 86. { 6. } else { m::GAP };
        if title.is_empty() {
            paint_icon(r.center());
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
            paint_icon(r.center());
            return true;
        }
        let x = (r.center().x - (width + gap + px) * 0.5).round_ties_even();
        paint_icon(pos2(x + px * 0.5, r.center().y));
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
    fn only_the_current_tab_has_an_underline() {
        let button = Button::new("sample", "Sample");
        for light in [false, true] {
            let c = Palette::new(light);
            let cases = [
                (button, Mark::None),
                (button.flat(), Mark::None),
                (button.primary(), Mark::None),
                (button.menu(true), Mark::None),
                (button.tab(false), Mark::None),
                (button.tab(true), Mark::Underline),
                (button.toggle(false), Mark::None),
                (button.toggle(true), Mark::Toggle(c.toggle_rim)),
                (button.toggle(true).warning(), Mark::Toggle(c.amber)),
                (button.choice(true), Mark::Choice),
                (button.status(true), Mark::None),
                (button.notification(), Mark::Dot),
                (button.status(false), Mark::None),
            ];
            for (sample, mark) in cases {
                for (hover, press) in [(false, false), (true, false), (true, true)] {
                    assert_eq!(sample.face(c, hover, press).mark, mark);
                    assert_ne!(sample.enabled(false).face(c, hover, press).mark, Mark::Underline);
                }
            }
        }
    }

    fn contrast(foreground: Color, background: Color) -> f32 {
        let a = luminance(foreground);
        let b = luminance(background);
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn active_controls_have_visible_edges_even_on_hover() {
        for light in [false, true] {
            let c = Palette::new(light);
            let button = Button::new("sample", "Sample");
            for (variant, edge) in [
                (button.choice(true), c.choice_rim),
                (button.toggle(true), c.toggle_rim),
                (button.notification(), c.edge),
            ] {
                for (hovered, pressed) in [(false, false), (true, false), (true, true)] {
                    let face = variant.face(c, hovered, pressed);
                    assert!(contrast(edge, face.bg) >= 3., "Low contrast for {:?}", face.mark);
                }
            }
        }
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
                button.warning(),
                button.toggle(true),
                button.choice(true),
                button.status(true),
                button.notification(),
            ] {
                for (hovered, pressed) in [(false, false), (true, false), (true, true)] {
                    let face = variant.face(c, hovered, pressed);
                    for behind in [c.panel, c.bar, c.raised] {
                        let bg = if face.bg == Color::TRANSPARENT {
                            behind
                        } else {
                            face.bg
                        };
                        let ratio = contrast(face.ink, bg);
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
