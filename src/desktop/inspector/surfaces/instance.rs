// SPDX-License-Identifier: MPL-2.0
//! The model Inspector only writes instance data. Opening its material
//! switches to the separate asset Inspector before any shared edit.
use super::widgets::*;
use super::*;

/// An Inspector view borrows one slot from the current snapshot. Any command
/// leaving this frame carries the stable target instead of the borrowed slot.
struct Instance<'a> {
    layer: &'a Layer,
    slot: &'a Slot,
    target: Target,
    material: &'a str,
}

impl<'a> Instance<'a> {
    fn select(app: &mut App, l: &'a Layer, slots: &'a [Slot]) -> Result<Self> {
        let slot = slots
            .iter()
            .find(|a| a.id == app.fields.slot)
            .or_else(|| {
                slots.iter().find(|a| {
                    !l.slot_material(&a.id).is_empty() && l.props.values().any(|p| s(&p.meta, "slot") == a.id)
                })
            })
            .or_else(|| slots.first())
            .context("No material slots")?;
        app.fields.slot = slot.id.clone();

        Ok(Self {
            layer: l,
            slot,
            target: Target::new(app, l, slot),
            material: l.slot_material(&slot.id),
        })
    }
}

impl App {
    pub(in crate::desktop::inspector) fn slot_panel(
        &mut self,
        ui: &mut Ui,
        l: &Layer,
        doc: &Project,
    ) -> Result<()> {
        ui.spacing_mut().item_spacing.y = 4.;
        let slots = doc.slots(l)?;

        let instance = Instance::select(self, l, &slots)?;
        instance.slot_picker(self, ui, doc, &slots);
        if instance.material.is_empty() {
            return instance.original_slot(self, ui);
        }

        let material = doc.active_material(instance.material)?;
        let schema = doc.surface_schema(material.shader)?;
        instance.material_usage(self, ui, doc, material.shader);
        instance.slot_overrides(self, ui, material, &schema);
        ui.add_space(10.);
        Ok(())
    }
}
impl Instance<'_> {
    fn slot_picker(&self, app: &mut App, ui: &mut Ui, doc: &Project, slots: &[Slot]) {
        let c = app.kit.colors;
        let l = self.layer;
        let slot = self.slot;
        let labels = slot_labels(slots);
        let title = slot_title(&labels, slot);
        let (tag, field) = field_columns(full_row(ui, 28.), 0.29);
        left_caption(ui, tag, "Slot", c.secondary);
        if slots.len() > 1 {
            if app
                .kit
                .dropdown(
                    ui,
                    field,
                    Dropdown::new(("choose-slot", &l.id), &title).hint(&format!(
                        "{title} · {} of {} · {}",
                        slot.index + 1,
                        slots.len(),
                        slot.id
                    )),
                )
                .clicked()
            {
                let entries = slots
                    .iter()
                    .map(|candidate| {
                        let cur = l.slot_material(&candidate.id);
                        let description = doc.asset(cur).map_or("Original", |a| s(a, "name"));
                        Entry::new(
                            if candidate.id == slot.id {
                                Icon::Check
                            } else {
                                Icon::Sphere
                            },
                            &slot_title(&labels, candidate),
                            Op::Inspect(Target::new(app, l, candidate)).action(),
                        )
                        .help(&format!("{} · {description}", candidate.id))
                    })
                    .collect();
                app.show_menu("Material slots", field.left_bottom(), entries);
            }
        } else {
            left_caption(ui, field, &title, c.ink);
        }

        self.material_picker(app, ui, doc, &title);
    }

    fn material_picker(&self, app: &mut App, ui: &mut Ui, doc: &Project, title: &str) {
        let c = app.kit.colors;
        let target = &self.target;
        let id = self.material;
        let (tag, field) = field_columns(full_row(ui, 28.), 0.29);
        left_caption(ui, tag, "Material", c.secondary);
        let original = if s(&self.layer.meta, "lookId").is_empty() {
            "Original"
        } else {
            "Object look"
        };
        let name = doc.asset(id).map_or(original, |m| s(m, "name"));
        if app
            .kit
            .dropdown(
                ui,
                field,
                Dropdown::new(("assign-material", target), name)
                    .hint(&format!("{name}\nChoose a material or drop one from Assets.")),
            )
            .clicked()
        {
            let mut items = vec![
                Entry::new(
                    if id.is_empty() { Icon::Check } else { Icon::Reset },
                    original,
                    Op::Assign(target.clone(), String::new()).action(),
                )
                .help("Restore this slot and remove its overrides"),
                Entry::new(
                    Icon::Plus,
                    "Create material…",
                    Op::New(Some(target.clone())).action(),
                ),
            ];
            for a in doc.assets.iter().filter(|a| s(a, "kind") == "material") {
                let key = s(a, "id");
                let shader = doc.surface_name(s(&a["material"], "shader"));
                items.push(
                    Entry::new(
                        if key == id { Icon::Check } else { Icon::Sphere },
                        s(a, "name"),
                        Op::Assign(target.clone(), key.into()).action(),
                    )
                    .help(&format!("{shader} · {key}")),
                );
            }
            app.show_menu(&format!("Material for {title}"), field.left_bottom(), items);
        }
        if let Some(action) = drop_action(ui, field, c.teal, |item| {
            if let Action::Asset(key, AssetAction::Material) = item {
                Some(Op::Assign(target.clone(), key.clone()).action())
            } else {
                None
            }
        }) {
            app.action(action);
        }
    }

    fn original_slot(self, app: &mut App, ui: &mut Ui) -> Result<()> {
        let c = app.kit.colors;
        let Instance {
            layer: l,
            slot,
            target,
            ..
        } = self;
        let a = full_row(ui, 28.);
        if app
            .kit
            .button(
                ui,
                a,
                Button::new("create-material", "Create material…")
                    .icon(Icon::Plus)
                    .hint("Keep this slot’s textures and assign a new material")
                    .compact(),
            )
            .clicked()
        {
            app.action(Op::New(Some(target)).action());
        }
        if l.kind == "model" {
            head(ui, &c, "Imported surface", "");
            let schema = surface::builtin_schema("lit")?;
            for map in &schema.textures {
                if let Some(tex) = slot.textures.get(&map.role) {
                    let (k, v) = field_columns(full_row(ui, 22.), 0.47);
                    left_caption(ui, k, &map.label, c.secondary);
                    left_caption(ui, v, &tex.name, c.ink);
                    region(ui, v, ("original map", &map.id), Sense::hover())
                        .on_hover_text(format!("{} · UV {}", tex.name, tex.tex_coord));
                }
            }
            if let Some(tint) = slot.values.get("baseColorFactor") {
                let (k, v) = field_columns(full_row(ui, 22.), 0.47);
                left_caption(ui, k, "Base color", c.secondary);
                let rgb = [0, 1, 2]
                    .map(|idx| (tint[idx].as_f64().unwrap_or(1.).clamp(0., 1.) * 255.).round() as u8);
                fill(
                    ui.painter(),
                    area(v, 0., 3., 22., 16.),
                    Color::from_rgb(rgb[0], rgb[1], rgb[2]),
                );
                left_caption(
                    ui,
                    area(v, 28., 0., v.width() - 28., v.height()),
                    &format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]),
                    c.ink,
                );
            }
        }
        prompt(
            ui,
            c.secondary,
            "Assign a material to change or animate this slot.",
        );

        Ok(())
    }

    fn material_usage(&self, app: &mut App, ui: &mut Ui, doc: &Project, shader_id: &str) {
        let c = app.kit.colors;
        let id = self.material;
        let (uses, hint) = app.fields.users.lookup(&app.e.project, id);
        let shared = uses > 1;
        let (shader, count) = field_columns(full_row(ui, 21.), 0.57);
        left_caption(
            ui,
            shader,
            &format!("Shader · {}", doc.surface_name(shader_id)),
            c.secondary,
        );
        let summary = if shared {
            format!("{} slots", uses)
        } else {
            "1 slot".into()
        };
        let show = region(ui, count, "shared slots", Sense::hover());
        ui.painter().text(
            count.right_center(),
            Align2::RIGHT_CENTER,
            summary,
            font(12.),
            if shared { c.teal } else { c.secondary },
        );
        show.on_hover_text(hint);

        let buttons = full_row(ui, 27.);
        let (open, independent) = field_columns(buttons, 0.425);
        if app
            .kit
            .button(
                ui,
                open,
                Button::new(
                    "edit-material",
                    if shared { "Edit shared" } else { "Edit material" },
                )
                .hint("Edit the material in Assets. Changes apply to every slot using it.")
                .compact(),
            )
            .clicked()
        {
            app.action(Op::Open(id.into()).action());
        }
        if app
            .kit
            .button(
                ui,
                independent,
                Button::new("unshare-material", "Make independent")
                    .hint("Create a separate material for this slot. Keep existing overrides and keys.")
                    .compact(),
            )
            .clicked()
        {
            app.action(Op::Independent(self.target.clone()).action());
        }
    }

    fn slot_overrides(
        &self,
        app: &mut App,
        ui: &mut Ui,
        m: surface::MaterialView<'_>,
        schema: &surface::Schema,
    ) {
        let c = app.kit.colors;
        let slot = self.slot;
        let l = self.layer;
        let target = &self.target;
        let maps = l.slot_maps(&slot.id);
        let active = schema
            .parameters
            .iter()
            .filter(|input| l.overrides(slot, input))
            .count()
            + maps.map_or(0, |v| v.len());
        head(
            ui,
            &c,
            "This slot only",
            &format!("{active} override{}", if active == 1 { "" } else { "s" }),
        );
        let destination = Destination::Slot(target);
        for map in &schema.textures {
            let local = maps.and_then(|v| v.get(&map.id)).and_then(Value::as_str);
            let current = local.unwrap_or_else(|| m.texture(map));
            app.texture_input(ui, &destination, map, current, local.is_some());
        }
        if schema.parameters.iter().any(|input| !l.overrides(slot, input)) {
            let row = full_row(ui, 27.);
            if app
                .kit
                .button(
                    ui,
                    row,
                    Button::new("override-material", "Override property")
                        .icon(Icon::Plus)
                        .hint("Add an editable, keyframeable value to this slot")
                        .compact(),
                )
                .clicked()
            {
                let items = schema
                    .parameters
                    .iter()
                    .filter(|p| !l.overrides(slot, p))
                    .map(|p| {
                        let value = m.value(slot, p);
                        Entry::new(
                            Icon::Key,
                            &p.label,
                            Op::Local(target.clone(), json!({"values":{(&p.id):value}})).action(),
                        )
                        .help(&item_help(&p.label, &p.id, &p.description))
                    })
                    .collect();
                app.show_menu("Override property", row.left_bottom(), items);
            }
        }
        for input in schema.parameters.iter().filter(|p| l.overrides(slot, p)) {
            self.override_row(app, ui, input);
        }
        if schema.parameters.is_empty() && schema.textures.is_empty() {
            prompt(ui, c.secondary, "This shader has no adjustable inputs.");
        }
    }

    fn override_row(&self, app: &mut App, ui: &mut Ui, input: &Input) {
        let c = app.kit.colors;
        let slot = self.slot;
        let l = self.layer;
        let single = input.len() == 1;
        let row = full_row(ui, if single { 26. } else { 22. });
        let label_rect = narrow(row, 26.);
        if single {
            app.property_in_view(ui, label_rect, l, &slot.channel(&input.id));
        } else {
            left_caption(ui, label_rect, &input.label, c.teal);
            region(ui, label_rect, ("local property", &input.id), Sense::hover()).on_hover_text(item_help(
                &input.label,
                &input.id,
                &input.description,
            ));
        }
        if app
            .kit
            .button(
                ui,
                tail(row, 24.),
                Button::icon_only(
                    ("reset-override", &input.id),
                    Icon::Reset,
                    "Remove this override and its keyframes",
                ),
            )
            .clicked()
        {
            app.action(Op::Local(self.target.clone(), json!({"values":{(&input.id):null}})).action())
        }
        if single {
            return;
        }
        for i in 0..input.len() {
            let row = full_row(ui, 26.);
            app.property_in_view(ui, row, l, &slot.channel(&input.component(i)));
        }
    }
}
