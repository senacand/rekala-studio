// SPDX-License-Identifier: MPL-2.0
//! Searchable choice lists. The caller supplies the items and owns navigation.
use super::*;
#[derive(Clone)]
pub struct Choice<T> {
    title: String,
    secondary: String,
    icon: Icon,
    tag: String,
    selected: bool,
    value: T,
    category: &'static str,
}
impl<T> Choice<T> {
    pub fn new(
        title: impl Into<String>,
        secondary: impl Into<String>,
        icon: Icon,
        selected: bool,
        value: T,
    ) -> Self {
        let title = title.into();
        let secondary = secondary.into();
        let tag = format!("{title} {secondary}").to_lowercase();
        Self {
            title,
            secondary,
            tag,
            icon,
            selected,
            value,
            category: "",
        }
    }
    pub fn category(mut self, category: &'static str) -> Self {
        self.category = category;
        self.tag.push(' ');
        self.tag.push_str(&category.to_lowercase());
        self
    }
}

/// Searchable single-selection panel. It owns only presentation state. The
/// model changes when the caller accepts a returned value.
#[derive(Clone)]
pub struct List<T> {
    pub title: &'static str,
    heading: String,
    rows: Vec<Choice<T>>,
    visible: Vec<usize>,
    query: String,
    cursor: usize,
    last_drawn: Option<u64>,
    hint: &'static str,
    columns: (f32, f32),
    preview: bool,
}

impl<T: Clone> List<T> {
    pub fn new(title: &'static str, rows: Vec<Choice<T>>) -> Self {
        let cursor = rows.iter().position(|item| item.selected).unwrap_or(0);
        let visible = (0..rows.len()).collect();
        Self {
            title,
            heading: title.to_owned(),
            rows,
            visible,
            query: String::new(),
            cursor,
            last_drawn: None,
            hint: "Search",
            columns: (108., 221.),
            preview: false,
        }
    }
    pub fn heading(mut self, text: String) -> Self {
        self.heading = text;
        self
    }
    pub fn search_hint(mut self, hint: &'static str) -> Self {
        self.hint = hint;
        self
    }
    /// Widths reserved for the category and title. Detail uses the rest.
    pub fn columns(mut self, category: f32, title: f32) -> Self {
        let left = 38. + category.clamp(28., 160.);
        self.columns = (left, title.clamp(60., 456. - left));
        self
    }
    /// Reserve the accent color for the leading icon in a custom preview.
    pub fn preview(mut self) -> Self {
        self.preview = true;
        self
    }

    pub fn height(&self) -> f32 {
        (self.rows.len().clamp(3, 11) * 42 + 163) as f32
    }
    pub fn height_in(&self, screen: f32) -> f32 {
        self.height()
            .min(163. + ((screen - 188.) / 42.).floor().max(3.) * 42.)
    }
    pub fn panel(&mut self, ui: &mut Ui, kit: &Kit, back: &mut bool) -> Option<T> {
        self.draw(
            ui,
            kit,
            back,
            self.hint,
            "Up / down to choose     Enter to select     Esc to cancel",
            |_, _, _| false,
        )
    }
    fn filter(&mut self) {
        let query = self.query.to_lowercase();
        self.visible.clear();
        self.visible.extend(
            self.rows
                .iter()
                .enumerate()
                .filter(|(_, i)| i.tag.contains(&query))
                .map(|(idx, _)| idx),
        );
        self.cursor = 0;
    }
    fn navigate(&mut self, steps: isize) {
        if !self.visible.is_empty() {
            self.cursor = (self.cursor as isize + steps).rem_euclid(self.visible.len() as isize) as usize;
        }
    }
    fn current(&self) -> Option<T> {
        self.visible
            .get(self.cursor)
            .and_then(|&i| self.rows.get(i))
            .map(|item| item.value.clone())
    }
    pub fn draw(
        &mut self,
        ui: &mut Ui,
        kit: &Kit,
        back: &mut bool,
        hint: &str,
        footer: &str,
        mut custom: impl FnMut(&Painter, Rect, &T) -> bool,
    ) -> Option<T> {
        let p = ui.painter().clone();
        let c = kit.colors;
        let r = ui
            .allocate_exact_size(
                vec2(574., self.height_in(ui.ctx().content_rect().height())),
                Sense::hover(),
            )
            .0;
        let left = metrics::FORM_INSET;
        label(
            &p,
            area(r, left, 13., 474., 31.),
            &ellipsis(&p, &self.heading, metrics::TITLE, 474.),
            metrics::TITLE,
            c.ink,
        );
        if kit
            .button(
                ui,
                area(r, r.width() - 54., 11., 30., 34.),
                Button::icon_only("picker-close", Icon::Close, "Back · Esc"),
            )
            .clicked()
        {
            *back = true;
        }
        let line = area(r, left, 56., r.width() - left * 2., 36.);
        // A child dialog can temporarily replace this list and take focus.
        // Restore the search target on return, keeping its query and cursor.
        // While visible, respect Tab and explicit focus on individual rows.
        let frame = ui.ctx().cumulative_frame_nr();
        let returning = self
            .last_drawn
            .replace(frame)
            .is_none_or(|last| frame.saturating_sub(last) > 1);
        let edit = kit
            .input(
                ui,
                line,
                &mut self.query,
                TextField::search("picker", hint, SearchLayout::Picker).focus(returning),
            )
            .editor;
        let mut follow = returning;
        if edit.changed() {
            self.filter();
            follow = true;
        }
        let mut picked = None;
        if !returning && edit.has_focus() {
            let (steps, enter) = ui.input(|input| {
                (
                    input.num_presses(Key::ArrowDown) as isize - input.num_presses(Key::ArrowUp) as isize,
                    input.key_pressed(Key::Enter),
                )
            });
            if steps != 0 {
                // The first arrow immediately after requesting focus can
                // also queue egui's automatic spatial focus navigation.
                // Moving the highlight must leave the keyboard in search.
                ui.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
                self.navigate(steps);
                follow = true;
            }
            if enter {
                picked = self.current();
            }
        }
        let body = area(r, 12., 103., r.width() - 24., r.height() - 163.);
        let mut sub = ui.new_child(egui::UiBuilder::new().max_rect(body));
        sub.spacing_mut().item_spacing = Vec2::ZERO;
        if self.visible.is_empty() {
            center(&p, body, "No matches", metrics::BODY, c.secondary);
        }
        scroll_body(("sheet", self.title)).show(&mut sub, |ui| {
            for (i, &index) in self.visible.iter().enumerate() {
                let Some(item) = self.rows.get(index) else {
                    continue;
                };
                let row = allocate(ui, ui.available_width(), 42.);
                let here = self.cursor == i;
                if follow && here {
                    ui.scroll_to_rect(row, None);
                }
                if !ui.is_rect_visible(row.shrink(0.2)) {
                    continue;
                }
                let hit = click(ui, row, (self.title, index));
                describe(
                    &hit,
                    egui::Role::ListBoxOption,
                    &item.title,
                    true,
                    Some(item.selected),
                );
                self.paint_row(kit, &hit, item, here, &mut custom, ui);
                if hit.on_hover_text(&item.title).clicked() {
                    picked = Some(item.value.clone());
                }
            }
        });
        label(
            &p,
            area(r, left, r.height() - 45., 518., 30.),
            footer,
            metrics::COMPACT,
            c.secondary,
        );
        picked
    }

    fn paint_row(
        &self,
        kit: &Kit,
        hit: &Response,
        item: &Choice<T>,
        here: bool,
        custom: &mut impl FnMut(&Painter, Rect, &T) -> bool,
        ui: &Ui,
    ) {
        let c = kit.colors;
        let r = hit.rect;
        let p = ui.painter();

        if here || hit.hovered() {
            fill(p, r.shrink2(vec2(0., 1.)), if here { c.active } else { c.hover })
        }

        let color = if item.selected && !self.preview {
            c.teal
        } else {
            c.ink
        };
        kit.icon(
            p,
            r.left_center() + vec2(20., 0.),
            if item.selected { Icon::Check } else { item.icon },
            18.,
            if self.preview || !item.category.is_empty() {
                c.teal
            } else {
                color
            },
        );
        if !item.category.is_empty() {
            label(
                p,
                area(r, 38., 0., (self.columns.0 - 41.).max(0.), 42.),
                &ellipsis(p, item.category, 12., (self.columns.0 - 44.).max(0.)),
                12.,
                c.teal,
            );
            let (left, size) = self.columns;
            label(
                p,
                area(r, left, 0., size, 42.),
                &ellipsis(p, &item.title, 14., size - 4.),
                14.,
                color,
            );
            let w = r.width() - left - 18. - size;
            label(
                p,
                area(r, left + 6. + size, 0., w, 42.),
                &ellipsis(p, &item.secondary, 13., w),
                13.,
                c.secondary,
            );
        } else if custom(p, r, &item.value) {
            label(p, area(r, 40., 0., 58., 42.), &item.secondary, 12., c.teal);
            label(
                p,
                area(r, 96., 0., 210., 42.),
                &ellipsis(p, &item.title, 14., 205.),
                14.,
                color,
            );
        } else {
            let available = (r.width() - 59. - measure(p, &item.secondary, 12.5)).max(198.);
            label(
                p,
                area(r, 40., 0., available, 42.),
                &ellipsis(p, &item.title, 14., available),
                14.,
                color,
            );
            right(
                p,
                r.shrink2(vec2(12., 0.)),
                &ellipsis(p, &item.secondary, 12.5, r.width() - available - 58.),
                12.5,
                c.secondary,
            );
        }

        focus_control(hit, p, c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn search_tracks_original_rows_and_skips_empty_choices() {
        let mut picker = List::new(
            "Any title",
            vec![
                Choice::new("First", "alpha", Icon::Plus, false, 1),
                Choice::new("Second", "beta", Icon::Clock, true, 2),
            ],
        );
        assert_eq!(picker.current(), Some(2));
        picker.query = "BeTa".into();
        picker.filter();
        assert_eq!(picker.current(), Some(2));
        picker.query = "missing".into();
        picker.filter();
        picker.navigate(-20);
        assert_eq!(picker.current(), None);
        picker.query.clear();
        picker.filter();
        picker.navigate(-3);
        assert_eq!(picker.current(), Some(2));
    }
}
