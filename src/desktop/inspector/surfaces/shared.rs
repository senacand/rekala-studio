// SPDX-License-Identifier: MPL-2.0
//! Asset Inspector. Sliders and color fields write the material once per
//! gesture. Animatable controls live on the instance tab.
use super::widgets::*;
use super::*;

impl App {
    pub(in crate::desktop::inspector) fn shared_material(
        &mut self,
        ui: &mut Ui,
        r: Rect,
        a: &Value,
        p: &Project,
    ) {
        let c = self.kit.colors;
        let block = area(r, 16., 50., r.width() - 18., (r.height() - 56.).max(0.));
        let w = r.width() - 32.;
        let mut panel = ui.new_child(egui::UiBuilder::new().max_rect(block));
        panel.set_clip_rect(block);
        let id = s(a, "id");
        let (uses, hint) = self.fields.users.lookup(&self.e.project, id);
        let name = s(a, "name");
        let mut y = 0.;
        let first = area(block, 0., y, w, 25.);
        label(
            panel.painter(),
            narrow(first, 30.),
            &ellipsis(panel.painter(), name, 15., w - 32.),
            15.,
            c.ink,
        );
        if self
            .kit
            .button(
                &panel,
                tail(first, 27.),
                Button::icon_only("rename-material", Icon::Edit, "Rename material"),
            )
            .clicked()
        {
            self.dialogs.push(Dialog::Name(
                Naming::LibraryItem("assets", id.into()),
                name.into(),
            ));
        }
        y += 27.;
        let usages = area(block, 0., y, w, 23.);
        let subtitle = match uses {
            0 => "No assignments yet".into(),
            1 => "Used in 1 slot".into(),
            n => format!("Edits affect all {n} slots"),
        };
        self.kit.icon(
            panel.painter(),
            usages.left_center() + vec2(7., 0.),
            Icon::Link,
            15.,
            c.teal,
        );
        left_caption(&panel, area(usages, 22., 0., w - 22., 23.), &subtitle, c.teal);
        region(&panel, usages, "material uses", Sense::hover()).on_hover_text(hint);
        y += 27.;
        let active = self
            .e
            .current()
            .filter(|l| l.material_target() && l.world() && l.kind != "output");
        let slot = active.and_then(|l| {
            let slots = p.slots(l).ok()?;
            slots
                .iter()
                .find(|slot| slot.id == self.fields.slot && l.slot_material(&slot.id) == id)
                .or_else(|| slots.iter().find(|slot| l.slot_material(&slot.id) == id))
                .cloned()
        });
        if let Some(l) = active
            && (slot.is_none() || (l.kind == "model" && p.slots(l).is_ok_and(|s| s.len() > 1)))
        {
            let caption = if slot.is_some() {
                "Assign to another slot…".into()
            } else {
                format!("Assign to {}…", l.name)
            };
            let row = area(block, 0., y, w, 27.);
            if self
                .kit
                .button(
                    &panel,
                    row,
                    Button::new(
                        "assign-material",
                        &ellipsis(panel.painter(), &caption, 12., w - 34.),
                    )
                    .icon(Icon::Link)
                    .hint(&caption)
                    .enabled(!l.locked)
                    .compact(),
                )
                .clicked()
            {
                let result = self.assign_material_menu(id, Some(row.left_bottom()));
                self.finish(result);
            }
            y += 33.;
        }
        let body = area(block, 0., y, block.width(), (block.height() - y).max(0.));
        ScrollPanel::new(("surface asset", id), body)
            .gutter(w)
            .gap(metrics::GAP)
            .show(&mut panel, |ui| {
                let result = self.surface_contents(ui, p, id, slot.as_ref());
                if let Err(err) = result {
                    self.surface_error(ui, &err);
                }
            });
    }
    fn surface_contents(&mut self, ui: &mut Ui, p: &Project, id: &str, slot: Option<&Slot>) -> Result<()> {
        let m = p.material(id)?;
        let schema = p.surface_schema(&m.shader)?;
        let c = self.kit.colors;
        let shader = p.surface_name(&m.shader);
        let (cap, field) = field_columns(full_row(ui, 28.), 0.292);
        left_caption(ui, cap, "Shader", c.secondary);
        if self
            .kit
            .dropdown(
                ui,
                field,
                Dropdown::new(("choose-shader", id), shader).hint("Choose a Surface Rekala Look"),
            )
            .clicked()
        {
            let mut options = vec![];
            let mut choice = |key: &str, tip: &str, group| {
                let title = p.surface_name(key);
                options.push(
                    Entry::new(
                        if key == m.shader {
                            Icon::Check
                        } else {
                            Icon::Sphere
                        },
                        title,
                        Op::Shared(id.into(), json!({"shader":key})).action(),
                    )
                    .badge(group)
                    .help(tip),
                );
            };
            for (key, name, _) in surface::BUILTINS {
                choice(key, name, "Built-in");
            }
            for a in &p.assets {
                if b(a, "gpu") && s(a, "scriptType") == "surface" {
                    choice(s(a, "id"), s(a, "path"), "Project");
                }
            }
            options.push(Entry::new(Icon::Import, "Import Rekala Look…", Action::Import));
            self.show_menu("Surface Rekala Look", field.left_bottom(), options);
        }
        if let Some(action) = drop_action(ui, field, c.teal, |action| {
            if let Action::Asset(key, AssetAction::Surface) = action {
                Some(Op::Shared(id.into(), json!({"shader":key})).action())
            } else {
                None
            }
        }) {
            self.action(action);
        }
        if !schema.textures.is_empty() {
            head(ui, &c, "Textures", "");
            for map in &schema.textures {
                self.texture_input(
                    ui,
                    &Destination::Asset(id),
                    map,
                    m.texture(map),
                    m.textures.contains_key(&map.id),
                );
            }
        }
        if !schema.parameters.is_empty() {
            head(ui, &c, "Properties", "");
            for input in &schema.parameters {
                self.shared_input(ui, id, &m, input, slot)?;
            }
        }
        if schema.textures.is_empty() && schema.parameters.is_empty() {
            ui.add_space(8.);
            prompt(ui, c.secondary, "This shader has no adjustable inputs.");
        }
        if !m.retained.is_empty() {
            ui.add_space(6.);
            prompt(
                ui,
                c.secondary,
                "Settings for other shaders are stored with this material.",
            );
        }
        ui.add_space(10.);
        Ok(())
    }

    fn shared_input(
        &mut self,
        ui: &mut Ui,
        id: &str,
        m: &Material,
        input: &Input,
        slot: Option<&Slot>,
    ) -> Result<()> {
        let c = self.kit.colors;
        let explicit = m.values.contains_key(&input.id);
        let value = slot.map_or_else(
            || m.values.get(&input.id).unwrap_or(&input.default),
            |s| m.value(s, input),
        );
        let field = &input.id;
        let patch = |v: Value| Op::Shared(id.into(), json!({"values":{(field):v}})).action();
        let row = full_row(ui, 26.);
        let (name, entry) = field_columns(narrow(row, 26.), 0.495);
        let mut tooltip = item_help(&input.label, field, &input.description);
        let inherited = !explicit
            && matches!(
                input.role.as_str(),
                "baseColorFactor"
                    | "emissiveFactor"
                    | "metallicFactor"
                    | "roughnessFactor"
                    | "normalScale"
                    | "occlusionStrength"
            );
        if inherited {
            tooltip
                .push_str("\nUses each model’s original value when available. Editing sets a shared value.");
        }
        left_caption(ui, name, &input.label, if explicit { c.ink } else { c.secondary });
        region(ui, name, ("shared parameter", field), Sense::hover()).on_hover_text(&tooltip);
        let reset = tail(row, 24.);
        if explicit {
            if self
                .kit
                .button(
                    ui,
                    reset,
                    Button::icon_only(
                        ("reset-material", field),
                        Icon::Reset,
                        "Return to the model or shader default",
                    ),
                )
                .clicked()
            {
                self.action(patch(Value::Null));
            }
        } else if inherited {
            self.kit
                .icon(ui.painter(), reset.center(), Icon::World, 14., c.secondary);
            region(ui, reset, ("inherited", field), Sense::hover())
                .on_hover_text("Uses each model’s value when available");
        }
        let class = input.kind.as_str();
        if class == "color" {
            let [r, g, b] =
                [0, 1, 2].map(|i| (value[i].as_f64().unwrap_or(0.).clamp(0., 1.) * 255.).round() as u8);
            let hit = click(ui, entry, ("material color", field))
                .on_hover_text("Choose a color or sample the picture");
            fill(
                ui.painter(),
                entry,
                if hit.hovered() { c.hover } else { c.control },
            );
            let chip = area(entry, 5., 5., 19., 16.);
            fill(ui.painter(), chip, Color::from_rgb(r, g, b));
            border(ui.painter(), chip, c.secondary);
            left_caption(
                ui,
                area(entry, 30., 0., entry.width() - 30., entry.height()),
                &format!("#{r:02X}{g:02X}{b:02X}"),
                c.ink,
            );
            if hit.clicked() {
                self.e.focus.playing = false;
                let palette = dialogs::palette::PaletteEdit::material(
                    &self.e,
                    id,
                    field,
                    &input.label,
                    [r, g, b],
                    value[3].as_f64(),
                );
                self.dialogs.push(Dialog::Palette(Box::new(palette)));
            }
            if input.len() == 4 {
                let (label, cell) = field_columns(narrow(full_row(ui, 26.), 26.), 0.495);
                left_caption(ui, label, "Alpha", c.secondary);
                self.surface_number(ui, cell, id, input, value, 3)?;
            }
        } else if !input.options.is_empty() {
            let selected = input.scalar(value, 0)? as usize;
            let text = input.options.get(selected).context("Invalid selection")?;
            if self
                .kit
                .dropdown(
                    ui,
                    entry,
                    Dropdown::new(("material-choice", id, field), text).hint(&tooltip),
                )
                .clicked()
            {
                let entries = input
                    .options
                    .iter()
                    .enumerate()
                    .map(|(i, label)| {
                        Entry::new(
                            if i == selected { Icon::Check } else { Icon::Blank },
                            label,
                            patch(json!(i)),
                        )
                    })
                    .collect();
                self.show_menu(&input.label, entry.left_bottom(), entries);
            }
        } else if class == "toggle" {
            let enabled = input.scalar(value, 0)? > 0.5;
            if self
                .kit
                .button(
                    ui,
                    entry,
                    Button::new(("flag", field), if enabled { "On" } else { "Off" })
                        .hint(&tooltip)
                        .selected(enabled)
                        .compact(),
                )
                .clicked()
            {
                self.action(patch(json!(!enabled)));
            }
        } else {
            self.surface_number(ui, entry, id, input, value, 0)?;
        }
        Ok(())
    }
    fn surface_number(
        &mut self,
        ui: &mut Ui,
        r: Rect,
        id: &str,
        input: &Input,
        value: &Value,
        index: usize,
    ) -> Result<()> {
        let c = self.kit.colors;
        let tag = format!("surface/{id}/{}", input.component(index));
        let x = input.scalar(value, index)?;
        let patch = |value: &Value, amount: f64| {
            let mut v = value.clone();
            let y = if input.kind == "integer" {
                amount.round()
            } else {
                amount
            }
            .clamp(input.min, input.max);
            if input.len() > 1 {
                v[index] = json!(y);
            } else {
                v = json!(y);
            }
            json!({"values":{(&input.id):v}})
        };
        if self.fields.edit.as_ref().is_some_and(|(k, _, _)| k == &tag) {
            if let Some((_, mut text, first)) = self.fields.edit.take() {
                let res = text_box(ui, r, ("amount", &tag), &mut text, "");
                if first {
                    res.request_focus();
                }
                if ui.input(|i| i.key_pressed(Key::Escape)) {
                    return Ok(());
                }
                if !first && (res.lost_focus() || ui.input(|i| i.key_pressed(Key::Enter))) {
                    if let Ok(y) = text.trim().replace(',', ".").parse::<f64>()
                        && y.is_finite()
                    {
                        self.action(Op::Shared(id.into(), patch(value, y)).action());
                    } else {
                        self.notify("Enter a number", true);
                    }
                } else {
                    self.fields.edit = Some((tag, text, false));
                }
            }
            return Ok(());
        }
        let res = region(ui, r, ("material number", &tag), Sense::click_and_drag())
            .on_hover_cursor(CursorIcon::ResizeHorizontal)
            .on_hover_text("Drag to adjust · Click to type");
        fill(ui.painter(), r, if res.hovered() { c.hover } else { c.control });
        center(ui.painter(), r, &value_str(x), 12., c.ink);
        let span = input.max - input.min;
        if span > 0. && span < 1e5 {
            fill(
                ui.painter(),
                area(
                    r,
                    0.,
                    r.height() - 2.,
                    ((x - input.min) / span) as f32 * r.width(),
                    2.,
                ),
                c.edge,
            );
        }
        if res.drag_started_by(PointerButton::Primary) {
            self.e.begin_gesture(&format!("Adjust {}", input.label));
            let origin = ui.input(|i| i.pointer.press_origin()).unwrap_or(r.center());
            self.fields.scrub = Some(scrub::Scrub::begin(tag.clone(), origin));
            self.fields.start_value = x;
        }
        if (res.dragged_by(PointerButton::Primary) || res.drag_stopped_by(PointerButton::Primary))
            && let Some(point) = res.interact_pointer_pos()
            && let Some(scrub) = self.fields.scrub.as_mut().filter(|a| a.id == tag)
        {
            let y = self.fields.start_value + scrub.update(ui, point, self.prefs.wrap_values) * input.step;
            let data = patch(value, y);
            let result = self.e.gesture(|p, _| p.edit_material(id, &data));
            self.finish(result);
        } else if res.clicked() {
            self.fields.edit = Some((tag, value_str(x), true));
        }
        Ok(())
    }
}
