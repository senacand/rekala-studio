// SPDX-License-Identifier: MPL-2.0
//! A property has the same controls in the timeline and the Inspector.
//! The row borrows the displayed snapshot. Writes go through Editor.
use super::*;
mod amount;
mod controls;
mod labels;
use controls::Control;

impl Fields {
    fn begin_typing(&mut self, id: String, text: String) {
        self.edit = Some((id, text, true));
    }
}

struct Row<'a> {
    layer: &'a Layer,
    key: &'a str,
    prop: &'a Property,
    value: f64,
    frame: i32,
    small: bool,
    size: f32,
    name: Rect,
    rail: Option<Rect>,
    entry: Rect,
    keyframe: Rect,
}
impl<'a> Row<'a> {
    fn new(
        layer: &'a Layer,
        k: &'a str,
        frame: i32,
        r: Rect,
        small: bool,
        measure_label: impl FnOnce(&str) -> f32,
    ) -> Option<Self> {
        let prop = layer.prop(k)?;
        let w = r.width();
        let key_w = if small { 22. } else { 30. };
        let stretch = ((w - 256.).max(0.) * 0.68).floor();
        let field_w = if small {
            (w * 0.43).min(75.)
        } else if is_shape(k) {
            88.
        } else if w >= 256. {
            w - 145. - stretch
        } else {
            (w * 0.43).floor()
        };
        let keyframe = area(r, w - key_w, 0., key_w, r.height());
        let inset = if small { 1. } else { 0. };
        let mut entry = area(
            r,
            w - key_w - field_w - if small { 2. } else { 4. },
            inset,
            field_w,
            r.height() - inset * 2.,
        );
        let mut name = area(
            r,
            0.,
            0.,
            entry.left() - r.left() - if small { 3. } else { 1. },
            r.height(),
        );
        let mut rail = None;
        if !small && !layer.locked && !prop.track.locked && amount::adjustment(layer, k, prop) {
            let label = if prop.label == "Background opacity" {
                "BG opacity"
            } else {
                &prop.label
            };
            let cells = rekala_ui::AdjustmentLayout::for_label(
                Rect::from_min_max(r.min, entry.max),
                measure_label(label),
                57.,
            );
            if cells.rail.is_some() {
                name = cells.label;
                rail = cells.rail;
                entry = cells.number;
            }
        }
        let size = if small { 12. } else { 13. };

        Some(Self {
            layer,
            key: k,
            prop,
            frame,
            value: prop.at(frame),
            small,
            size,
            name,
            rail,
            entry,
            keyframe,
        })
    }
    fn id(&self) -> (&String, &str, bool) {
        (&self.layer.id, self.key, self.small)
    }
    fn edit_id(&self) -> String {
        format!("{}:{}:{}", self.layer.id, self.key, self.small)
    }
    fn locked(&self) -> bool {
        self.layer.locked || self.prop.track.locked
    }
    fn focus(&self, app: &mut App, reveal: bool) {
        if app.e.focus.primary() != self.layer.id {
            app.e.focus.select(vec![self.layer.id.clone()])
        }
        app.e.focus.channel = self.key.into();
        app.e.focus.keys.clear();
        if reveal {
            app.fields.reveal = Some((self.layer.id.clone(), self.key.into()));
        }
    }
    fn paint_text(&self, app: &mut App, ui: &mut Ui) {
        let (entry, size, prop) = (self.entry, self.size, self.prop);
        let full = area(
            entry,
            0.,
            0.,
            entry.width() + self.keyframe.width(),
            entry.height(),
        );
        let title = prop.track.text.replace(['\r', '\n', '|'], " ");
        let action = app.kit.button(
            ui,
            full,
            Button::new(
                ("edit-property", self.edit_id()),
                &ellipsis(ui.painter(), &title, size, full.width() - 12.),
            )
            .hint(&prop.track.text)
            .enabled(!self.locked()),
        );

        if action.clicked() {
            self.focus(app, true);
            app.panels.inspector = true;
            if self.layer.kind == "text" && self.key == "text" {
                app.fields.focus_text = true;
            }
        }
    }
    fn key_button(&self, app: &mut App, ui: &mut Ui, accent: Color) {
        let (l, k, small, keyframe) = (self.layer, self.key, self.small, self.keyframe);
        let c = app.kit.colors;
        let live = self.prop.track.key(self.frame);
        let keyed = !self.prop.track.keys.is_empty();
        let mut shape = egui::Mesh::default();
        let key_color = if live {
            if small { accent } else { c.ink }
        } else if ui.rect_contains_pointer(keyframe) {
            c.ink
        } else if keyed {
            accent
        } else if small {
            c.secondary
        } else {
            c.weak
        };
        // Center the static symbol on the same pixel grid as the field label.
        let anchor = pos2(keyframe.center().x - 0.5, keyframe.center().y.floor());
        key_square(&mut shape, anchor, if small { 8. } else { 11. }, key_color);
        if !live {
            key_square(&mut shape, anchor, if small { 5. } else { 6. }, c.panel);
        }
        ui.painter().add(shape);
        let dot = click(ui, keyframe, ("key", self.id())).on_hover_text(if live {
            "Remove keyframe"
        } else {
            "Add keyframe"
        });
        if dot.clicked() {
            let result = app.e.toggle(&l.id, k);
            if result.is_ok() {
                app.tracks.reveal_property(l, k);
                app.e.focus.channel = k.to_owned();
            }
            app.finish(result);
        }
        if dot.secondary_clicked() {
            app.e.focus.select(vec![l.id.clone()]);
            app.e.focus.channel = k.into();
            app.property_menu(keyframe.center())
        }
    }
    fn type_number(&self, app: &mut App, ui: &mut Ui, edit_id: String, mut text: String, first: bool) {
        let (l, k, entry) = (self.layer, self.key, self.entry);
        let res = inline_number(ui, entry, ("amount", self.id()), &mut text, first);
        if ui.input(|i| i.key_pressed(Key::Escape)) {
            return;
        }
        if !first && (res.lost_focus() || ui.input(|i| i.key_pressed(Key::Enter))) {
            match self.parse_input(&text) {
                Some(v) => app.value_op(l, k, v, false),
                _ => app.notify("Enter a number", true),
            }
        } else {
            app.fields.edit = Some((edit_id, text, false));
        }
    }
    fn scrub_number(&self, app: &mut App, ui: &Ui, res: &Response, txt: &str) {
        let (l, k, entry) = (self.layer, self.key, self.entry);
        let edit_id = self.edit_id();
        if res.drag_started_by(PointerButton::Primary) {
            app.e.begin_gesture(&format!("Adjust {txt}"));
            let origin = ui.input(|i| i.pointer.press_origin()).unwrap_or(entry.center());
            app.fields.scrub = Some(scrub::Scrub::begin(edit_id.clone(), origin));
        }
        if (res.dragged_by(PointerButton::Primary) || res.drag_stopped_by(PointerButton::Primary))
            && let Some(point) = res.interact_pointer_pos()
            && let Some(scrub) = app.fields.scrub.as_mut().filter(|s| s.id == edit_id)
        {
            let step = self.step();
            let delta = scrub.update(ui, point, app.prefs.wrap_values) * step;
            app.value_op(l, k, delta, true)
        }
    }
    fn paint_value(&self, app: &App, p: &Painter, res: &Response, control: &Control<'_>, accent: Color) {
        let (entry, prop, v, small, size) = (self.entry, self.prop, self.value, self.small, self.size);
        let c = app.kit.colors;
        let choice = control.is_choice();
        fill(p, entry, if res.hovered() { c.hover } else { c.control });

        let number = control.display(self);
        center(
            p,
            entry,
            &ellipsis(p, &number, size, entry.width() - 1.),
            size,
            c.ink,
        );
        if self.rail.is_none() && !choice && !small && prop.max > prop.min && (prop.max - prop.min) < 1e5 {
            let q = ((v - prop.min) / (prop.max - prop.min)).clamp(0., 1.) as f32;
            fill(
                p,
                area(entry, 0., entry.height() - 2., q * entry.width(), 2.),
                accent,
            );
        }
    }
    fn interact(&self, app: &mut App, ui: &mut Ui, accent: Color, txt: &str) {
        let (l, k, entry, v) = (self.layer, self.key, self.entry, self.value);
        if let Some(rail) = self.rail {
            self.slider(app, ui, rail, txt);
        }
        if app
            .fields
            .edit
            .as_ref()
            .is_some_and(|(id, _, _)| *id == self.edit_id())
            && let Some((id, text, first)) = app.fields.edit.take()
        {
            self.type_number(app, ui, id, text, first);
            return;
        }
        let control = Control::choose(self, app.e.active());
        let choice = control.is_choice();
        let res = if matches!(control, Control::Toggle) {
            app.kit.switch(ui, entry, Switch::new(self.id(), txt, v > 0.5))
        } else if choice && !self.small {
            let label = control.display(self);
            app.kit.dropdown(
                ui,
                entry,
                Dropdown::new(("property", self.id()), &label).hint(txt),
            )
        } else {
            let response = region(
                ui,
                entry,
                ("prop", self.id()),
                if choice {
                    Sense::click()
                } else {
                    Sense::click_and_drag()
                },
            )
            .on_hover_cursor(if choice {
                CursorIcon::PointingHand
            } else {
                CursorIcon::ResizeHorizontal
            });
            self.paint_value(app, ui.painter(), &response, &control, accent);
            response
        };
        let count = app
            .e
            .focus
            .keys
            .iter()
            .filter(|a| a.layer == l.id && a.property == k)
            .count();
        if count > 1 {
            fill(
                ui.painter(),
                area(entry, 0., 0., 2., entry.height()),
                app.kit.colors.edge,
            );
            let hint = if matches!(control, Control::Toggle) || choice {
                format!("{count} selected keys · Set the value for all selected keys")
            } else {
                format!("{count} selected keys · Drag to offset them together or click to set one value")
            };
            res.clone().on_hover_text(hint);
        }
        if choice && !res.secondary_clicked() {
            match control.inline(self, &app.kit, ui, &res) {
                controls::Choice::Custom => {
                    return app.fields.begin_typing(self.edit_id(), self.input_value());
                }
                controls::Choice::Value(value) => return app.value_op(l, k, value, false),
                controls::Choice::Pending => return,
                controls::Choice::Search => (),
            }
        }
        if res.clicked() {
            match control {
                Control::Toggle => app.value_op(l, k, if v > 0.5 { 0. } else { 1. }, false),
                Control::Options(_) | Control::Presets(_) | Control::Destinations(_) => {
                    let items = control.entries(self);
                    app.show_menu(txt, entry.left_bottom(), items);
                }
                Control::Number => app.fields.begin_typing(self.edit_id(), self.input_value()),
            }
        } else if res.secondary_clicked() {
            app.e.focus.select(vec![l.id.clone()]);
            app.e.focus.channel = k.into();
            app.property_menu(entry.center());
        } else if res.drag_started_by(PointerButton::Primary)
            || res.dragged_by(PointerButton::Primary)
            || res.drag_stopped_by(PointerButton::Primary)
        {
            self.scrub_number(app, ui, &res, txt);
        }
    }
}
impl App {
    pub(super) fn reveal_property_row(&mut self, ui: &mut Ui, r: Rect, l: &Layer, k: &str, viewport: Rect) {
        if self.fields.scroll.as_deref() == Some(k) {
            // Reveal a full row with the same alignment as the inspector
            // header. This also keeps the preceding property fully visible.
            let step = r.height() + ui.spacing().item_spacing.y;
            let rows = ((viewport.height() - 1.) / step).floor().max(1.);
            if r.top() < viewport.top() {
                ui.scroll_to_rect(r, Some(egui::Align::Min));
            } else if r.top() + (step - 1.) > viewport.bottom() {
                let mut target = r;
                target.min.y += ui.spacing().item_spacing.y - (rows - 1.) * step;
                ui.scroll_to_rect(target, Some(egui::Align::Min));
            }
            self.fields.scroll = None;
        }
        if ui.is_rect_visible(r) {
            self.property_row(ui, r, l, k, false);
        }
    }
    pub(in crate::desktop) fn property_row(&mut self, ui: &mut Ui, r: Rect, l: &Layer, k: &str, small: bool) {
        let Some(row) = Row::new(l, k, self.e.focus.time, r, small, |text| {
            measure(ui.painter(), text, 13.)
        }) else {
            return;
        };
        let (accent, title) = row.show_label(self, ui);
        if row.prop.kind == "text" {
            row.paint_text(self, ui);
            return;
        }
        if row.locked() {
            let control = Control::choose(&row, self.e.active());
            if matches!(control, Control::Toggle) {
                self.kit.switch(
                    ui,
                    row.entry,
                    Switch::new(row.id(), title, row.value > 0.5).enabled(false),
                );
                return;
            }
            center(
                ui.painter(),
                row.entry,
                &control.display(&row),
                row.size,
                self.kit.colors.weak,
            );
            return;
        }
        if k != "text" {
            row.key_button(self, ui, accent);
        }
        row.interact(self, ui, accent, title);
    }
    pub(super) fn value_op(&mut self, l: &Layer, k: &str, value: f64, diff: bool) {
        let result = self.e.change_selection_value(&l.id, k, value, diff);
        self.finish(result)
    }
}
