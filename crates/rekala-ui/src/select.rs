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
    pub fn select<'a, T: Eq + egui::AsIdSalt>(
        &self,
        ui: &mut Ui,
        field: Dropdown<'_>,
        current: T,
        options: impl IntoIterator<Item = (T, &'a str)>,
    ) -> Option<T> {
        let r = full_row(ui, metrics::CONTROL_HEIGHT);
        let hit = self.dropdown(ui, r, field);
        let popup = Popup::menu(&hit)
            .width(r.width())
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

    fn select_body<'a, T: Eq + egui::AsIdSalt>(
        &self,
        ui: &mut Ui,
        id: egui::Id,
        opened: bool,
        current: T,
        options: impl IntoIterator<Item = (T, &'a str)>,
    ) -> Option<T> {
        let items: Vec<_> = options.into_iter().collect();
        if items.is_empty() {
            ui.weak("No choices");
            return None;
        }
        let selected = items.iter().position(|(value, _)| value == &current).unwrap_or(0);
        let cursor_id = id.with("choice cursor");
        let mut cursor = if opened {
            selected
        } else {
            let previous = ui.data(|d| d.get_temp::<egui::IdSalt>(cursor_id));
            items
                .iter()
                .position(|(value, _)| Some(egui::IdSalt::new(value)) == previous)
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
            .max_height(metrics::CONTROL_HEIGHT * 10.)
            .show(ui, |ui| {
                for (index, (value, title)) in items.into_iter().enumerate() {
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
                    describe(&hit, egui::Role::ListBoxOption, title, true, Some(is_current));
                    self.option_row(ui.painter(), &hit, title, active, is_current);
                    let pressed = hit.on_hover_text(title).clicked();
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

    fn option_row(&self, p: &Painter, hit: &Response, title: &str, active: bool, selected: bool) {
        let c = self.colors;
        let r = hit.rect;
        if hit.hovered() || active {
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
        let room = area(r, 28., 0., (r.width() - 36.).max(0.), r.height());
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
