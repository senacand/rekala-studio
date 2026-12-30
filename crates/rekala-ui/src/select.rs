// SPDX-License-Identifier: MPL-2.0
//! Inline, single-choice menus. For a searchable dialog use List instead.
use super::*;
use egui::{Popup, PopupCloseBehavior};

/// A transient choice menu gets its own arrow, Enter and Escape events.
pub fn popup_open(ctx: &egui::Context) -> bool {
    Popup::is_any_open(ctx)
}

impl Kit {
    /// Return only a changed value. Stable option IDs are also the values.
    /// The iterator is consumed only while the popup is visible.
    pub fn select<T: Eq + egui::AsIdSalt, S: AsRef<str>>(
        &self,
        ui: &mut Ui,
        field: Dropdown<'_>,
        current: T,
        options: impl IntoIterator<Item = (T, S)>,
    ) -> Option<T> {
        let r = full_row(ui, metrics::CONTROL_HEIGHT);
        self.select_at(ui, r, field, current, options)
    }

    /// A short list in a measured row. Use the same IDs when the row moves.
    /// The trigger stays put while the popup adapts to the window edges.
    pub fn select_at<T: Eq + egui::AsIdSalt, S: AsRef<str>>(
        &self,
        ui: &mut Ui,
        rect: Rect,
        field: Dropdown<'_>,
        current: T,
        options: impl IntoIterator<Item = (T, S)>,
    ) -> Option<T> {
        let hit = self.dropdown(ui, rect, field);
        self.select_popup(ui, &hit, metrics::CHOICE_WIDTH, current, options)
    }

    /// Attach a choice menu to a compact trigger, such as a property row.
    /// The menu may be wider than the field to keep option labels legible.
    pub fn select_popup<T: Eq + egui::AsIdSalt, S: AsRef<str>>(
        &self,
        ui: &mut Ui,
        hit: &Response,
        minimum_width: f32,
        current: T,
        options: impl IntoIterator<Item = (T, S)>,
    ) -> Option<T> {
        self.select_details(
            ui,
            hit,
            minimum_width,
            current,
            options.into_iter().map(|(id, title)| (id, title, "")),
        )
    }

    /// A short list with a right-aligned secondary value. Keep the primary
    /// label readable even when the field has limited room for the detail.
    pub fn select_details<T: Eq + egui::AsIdSalt, S: AsRef<str>, D: AsRef<str>>(
        &self,
        ui: &mut Ui,
        hit: &Response,
        minimum_width: f32,
        current: T,
        options: impl IntoIterator<Item = (T, S, D)>,
    ) -> Option<T> {
        let popup = Popup::menu(hit)
            .width(hit.rect.width().max(minimum_width))
            .frame(egui::Frame::NONE)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside);
        let id = popup.get_id();
        if !hit.enabled() {
            Popup::close_id(ui.ctx(), id);
            return None;
        }
        let opened = hit.clicked();
        let result = popup.show(|ui| {
            // Area fades in by default. Draw the whole popup at the same
            // opacity from the first visible frame so the labels behind it
            // cannot bleed through. Preserve egui's hidden measuring pass.
            if !ui.is_sizing_pass() {
                ui.set_opacity(1.);
            }
            egui::Frame::popup(ui.style())
                .fill(self.colors.raised)
                .show(ui, |ui| self.select_body(ui, id, opened, current, options))
                .inner
        });
        if opened {
            hit.surrender_focus();
        }
        result.and_then(|r| r.inner)
    }

    fn select_body<T: Eq + egui::AsIdSalt, S: AsRef<str>, D: AsRef<str>>(
        &self,
        ui: &mut Ui,
        id: egui::Id,
        opened: bool,
        current: T,
        options: impl IntoIterator<Item = (T, S, D)>,
    ) -> Option<T> {
        let items: Vec<_> = options.into_iter().collect();
        if items.is_empty() {
            ui.weak("No choices");
            return None;
        }
        let selected = items
            .iter()
            .position(|(value, ..)| value == &current)
            .unwrap_or(0);
        let cursor_id = id.with("choice cursor");
        let mut cursor = if opened {
            selected
        } else {
            let previous = ui.data(|d| d.get_temp::<egui::IdSalt>(cursor_id));
            items
                .iter()
                .position(|(value, ..)| Some(egui::IdSalt::new(value)) == previous)
                .unwrap_or(selected)
        };
        let (navigation, accept) = if opened {
            (false, false)
        } else {
            ui.input(|i| {
                let before = cursor;
                cursor = cursor.saturating_sub(i.num_presses(Key::ArrowUp));
                cursor = (cursor + i.num_presses(Key::ArrowDown)).min(items.len() - 1);
                if i.key_pressed(Key::Home) {
                    cursor = 0;
                }
                if i.key_pressed(Key::End) {
                    cursor = items.len() - 1;
                }
                (cursor != before, i.key_pressed(Key::Enter))
            })
        };
        ui.spacing_mut().item_spacing.y = 0.;
        let mut picked = None;
        scroll_body("choices")
            .auto_shrink([false, true])
            .max_height(metrics::CONTROL_HEIGHT * metrics::INLINE_CHOICES as f32)
            .show(ui, |ui| {
                // Pointer and keyboard share one tentative selection. A
                // stationary pointer must not undo Arrow/Home/End navigation.
                if !navigation
                    && !opened
                    && !accept
                    && !ui.is_sizing_pass()
                    && let Some(pointer) = ui.input(|i| {
                        (i.pointer.delta() != Vec2::ZERO)
                            .then(|| i.pointer.hover_pos())
                            .flatten()
                    })
                    && ui.clip_rect().contains(pointer)
                    && ui.rect_contains_pointer(ui.max_rect())
                {
                    let row = (pointer.y - ui.cursor().top()) / metrics::CONTROL_HEIGHT;
                    if row >= 0. && row < items.len() as f32 {
                        cursor = row as usize;
                    }
                }
                for (index, (value, title, detail)) in items.into_iter().enumerate() {
                    let (title, detail) = (title.as_ref(), detail.as_ref());
                    let active = index == cursor;
                    let is_current = value == current;
                    let row = full_row(ui, metrics::CONTROL_HEIGHT);
                    if active {
                        ui.data_mut(|d| d.insert_temp(cursor_id, egui::IdSalt::new(&value)));
                        if opened || navigation {
                            ui.scroll_to_rect(row, None);
                        }
                    }
                    let hit = control(ui, row, ("option", &value), true);
                    let caption = if detail.is_empty() {
                        title.into()
                    } else {
                        std::borrow::Cow::Owned(format!("{title} · {detail}"))
                    };
                    describe(&hit, egui::Role::ListBoxOption, &caption, true, Some(is_current));
                    self.option_row(ui.painter(), &hit, title, detail, active, is_current);
                    let pressed = hit.on_hover_text(caption.as_ref()).clicked();
                    // egui can keep keyboard focus on a different row.
                    // Enter commits the cursor, never both rows.
                    let choose = if accept { active } else { pressed };
                    if choose {
                        ui.close();
                        if !is_current {
                            picked = Some(value);
                        }
                    }
                }
            });
        picked
    }

    fn option_row(
        &self,
        p: &Painter,
        hit: &Response,
        title: &str,
        detail: &str,
        active: bool,
        selected: bool,
    ) {
        let c = self.colors;
        let r = hit.rect;
        if active {
            fill(p, r, if hit.hovered() { c.hover } else { c.active });
        }
        if selected {
            self.icon(
                p,
                r.left_center() + vec2(14., 0.),
                Icon::Check,
                metrics::ICON,
                c.teal,
            );
        }
        let mut room = area(r, 28., 0., (r.width() - 36.).max(0.), r.height());
        if !detail.is_empty() {
            let available = room.width() - measure(p, title, metrics::BODY) - metrics::GROUP_GAP;
            if available >= 24. {
                right(
                    p,
                    room,
                    &ellipsis(p, detail, metrics::COMPACT, available),
                    metrics::COMPACT,
                    c.secondary,
                );
                room.max.x -= available.min(measure(p, detail, metrics::COMPACT)) + metrics::GROUP_GAP;
            }
        }
        label(
            p,
            room,
            &ellipsis(p, title, metrics::BODY, room.width()),
            metrics::BODY,
            if selected { c.teal } else { c.ink },
        );
        if active {
            focus_control(hit, p, c);
        }
    }
}
