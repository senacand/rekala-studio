// SPDX-License-Identifier: MPL-2.0
//! Compact font controls use the same edit/keyframe surface as any other channel.
use super::*;
impl App {
    pub(in crate::desktop) fn open_font_list(&mut self, l: &Layer) {
        let family = s(&l.meta, "fontFamily");
        let asset = s(&l.meta, "fontId");
        let default = rekala_studio::appearance::DEFAULT_FACE;
        let active = self.e.project.asset(asset).map_or_else(
            || if family.is_empty() { default } else { family },
            |x| s(x, "name"),
        );
        let mut items = vec![sheet::Choice::new(
            "Import font…",
            "Add",
            Icon::Import,
            false,
            Action::ImportFont,
        )];
        items.extend(
            self.e
                .project
                .assets
                .iter()
                .filter(|a| s(a, "kind") == "font")
                .map(|a| {
                    sheet::Choice::new(
                        s(a, "name"),
                        "Project",
                        Icon::Type,
                        asset == s(a, "id"),
                        Action::ProjectFont(s(a, "id").into()),
                    )
                }),
        );
        items.push(sheet::Choice::new(
            default,
            "Default",
            Icon::Type,
            asset.is_empty() && active == default,
            Action::SetFont(String::new()),
        ));
        items.extend(
            rekala_studio::appearance::installed_fonts()
                .iter()
                .filter(|name| name.as_str() != default)
                .map(|name| {
                    sheet::Choice::new(
                        name.as_str(),
                        "Device",
                        Icon::Type,
                        asset.is_empty() && active == name,
                        Action::SetFont(name.clone()),
                    )
                }),
        );
        self.dialogs
            .push(Dialog::Fonts(sheet::List::new("Font family", items).preview()));
    }
    pub(super) fn type_panel(&mut self, ui: &mut Ui, l: &Layer, room: f32) {
        let c = self.kit.colors;
        let now = self.e.focus.time;
        let bitmap = l.bitmap_font(&self.e.project);
        let controls = [
            "fontSize",
            "weight",
            "align",
            "capital",
            "wrap",
            "spacing",
            "leading",
            "arc",
            "wander",
            "letterSeed",
        ]
        .into_iter()
        .filter(|&key| {
            let selected = self.e.focus.channel == key && self.e.focus.selected.contains(&l.id);
            let hidden = if bitmap {
                matches!(key, "weight" | "wrap" | "fontSize" | "leading")
            } else {
                matches!(key, "wander" | "letterSeed")
            };
            l.prop(key).is_some() && (selected || !hidden)
        })
        .collect::<Vec<_>>();
        // Include the text, family and style buttons in the same row
        // calculation as the ordinary inspector fields.
        let slots = controls.len()
            + 2
            + usize::from(!bitmap)
            + if !bitmap && self.fields.format_switches {
                3
            } else {
                0
            };
        let step = row_stride(room, slots);
        let row = step - 4.;
        let button_height = step - 3.;
        let enabled = !l.locked && l.prop("text").is_some_and(|p| !p.track.locked);
        if self.fields.focus_text {
            self.fields.inline_text = l.id.clone();
        }
        if self.fields.inline_text == l.id && enabled {
            let mut text = l.caption().replace('|', "\n");
            let lines = text.lines().count().clamp(1, 4);
            let field = ui.add(
                caption_editor(&mut text)
                    .id_salt(("caption", &l.id))
                    .desired_rows(lines)
                    .desired_width(f32::INFINITY),
            );
            if self.fields.focus_text {
                field.request_focus();
                self.fields.focus_text = false;
            } else if !field.has_focus() {
                self.fields.inline_text.clear();
            }
            if field.changed() {
                self.action(Action::SetCaption(text))
            }
        } else {
            let line = full_row(ui, row);
            let name = l
                .caption()
                .replace("\r\n", "\n")
                .replace(['|', '\n', '\r'], " ↵ ");
            let title = if name.is_empty() {
                "Edit text…".to_owned()
            } else {
                ellipsis(ui.painter(), &name, 13., line.width() - 36.)
            };
            if self
                .kit
                .button(
                    ui,
                    area(line, -3., 0., line.width() + 3., button_height),
                    Button::new("edit-text", &title)
                        .icon(Icon::Edit)
                        .hint("Edit text")
                        .enabled(enabled),
                )
                .clicked()
            {
                self.action(Action::ChangeText);
            }
        }
        let line = full_row(ui, row);
        let r = area(line, 101., 0., line.width() - 112., button_height);
        label(ui.painter(), line, "Font family", 13., self.kit.colors.secondary);
        let family = s(&l.meta, "fontFamily");
        let asset = s(&l.meta, "fontId");
        let default = rekala_studio::appearance::DEFAULT_FACE;
        let active = self.e.project.asset(asset).map_or_else(
            || if family.is_empty() { default } else { family },
            |x| s(x, "name"),
        );
        let hit = click(ui, r, "choose typeface").on_hover_text("Choose a typeface");
        fill(ui.painter(), r, if hit.hovered() { c.hover } else { c.control });
        label(
            ui.painter(),
            area(r, 6., 0., r.width() - 30., r.height()),
            &ellipsis(ui.painter(), active, 13., r.width() - 32.),
            13.,
            c.ink,
        );
        self.kit.icon(
            ui.painter(),
            pos2(r.right() - 12., r.center().y),
            Icon::Down,
            14.,
            c.secondary,
        );
        if hit.clicked() {
            self.open_font_list(l);
        }

        if !bitmap {
            let line = full_row(ui, row);
            let button = line.width() / 5.;
            for (index, (title, k, tooltip)) in [
                ("B", "weight", "Bold"),
                ("I", "italic", "Italic"),
                ("U", "underline", "Underline"),
                ("S", "strike", "Strikethrough"),
            ]
            .into_iter()
            .enumerate()
            {
                let Some(prop) = l.prop(k) else { continue };
                let value = prop.at(now);
                let on = if k == "weight" { value >= 700. } else { value > 0.5 };
                let cell = area(line, index as f32 * button - 3., 0., button - 2., button_height);
                let enabled = !l.locked && !prop.track.locked;
                let res = self.kit.button(
                    ui,
                    cell,
                    Button::new(("typography", k), title)
                        .hint(tooltip)
                        .selected(on)
                        .enabled(enabled)
                        .large(),
                );
                if !prop.track.keys.is_empty() {
                    draw_diamond(
                        ui.painter(),
                        pos2(cell.right() - 7., cell.top() + 7.),
                        3.,
                        c.amber,
                        prop.track.key(now),
                    );
                }
                if res.clicked() && enabled {
                    self.e.focus.playing = false;
                    let new_value = match (k, on) {
                        ("weight", true) => 400.,
                        ("weight", false) => 700.,
                        (_, true) => 0.,
                        _ => 1.,
                    };
                    self.value_op(l, k, new_value, false);
                }
                if res.secondary_clicked() {
                    self.e.focus.channel = k.into();
                    self.e.focus.keys.clear();
                    self.property_menu(cell.left_bottom());
                }
            }
            if self
                .kit
                .button(
                    ui,
                    area(line, button * 4. - 3., 0., button, button_height),
                    Button::icon_only(
                        "switches",
                        Icon::Key,
                        "Show the individual switches and their keyframes",
                    )
                    .selected(self.fields.format_switches),
                )
                .clicked()
            {
                self.fields.format_switches = !self.fields.format_switches;
            }
            if self
                .fields
                .scroll
                .as_deref()
                .is_some_and(|k| matches!(k, "italic" | "underline" | "strike"))
            {
                self.fields.format_switches = true;
            }
            if self.fields.format_switches {
                for k in ["italic", "underline", "strike"] {
                    let r = full_row(ui, row);
                    self.property_in_view(ui, r, l, k);
                }
            }
        }
        for k in controls {
            let r = full_row(ui, row);
            self.property_in_view(ui, r, l, k);
        }
    }
    pub(super) fn browse_styles(&mut self, ui: &mut Ui) {
        let r = full_row(ui, 29.);
        let half = (r.width() - 4.) * 0.5;
        if self
            .kit
            .button(
                ui,
                area(r, 0., 0., half, 29.),
                Button::new("text-presets", "Presets")
                    .icon(Icon::Type)
                    .hint("Browse text styles")
                    .selected(self.browser.tab == Tab::Text)
                    .compact(),
            )
            .clicked()
        {
            self.browser.tab = Tab::Text;
            self.browser.captions = false;
            self.browser.query.clear();
            self.panels.library = true;
        }
        if self
            .kit
            .button(
                ui,
                area(r, half + 4., 0., half, 29.),
                Button::new("save-text", "Save style")
                    .icon(Icon::Save)
                    .hint("Save the current look")
                    .compact(),
            )
            .clicked()
        {
            self.dialogs.push(Dialog::Name(Naming::Style, "New style".into()));
        }
    }
}
