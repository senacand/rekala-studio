// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::desktop::sheet::{Choice, List};
impl App {
    pub(in crate::desktop) fn placement_list(&mut self, sc: &Source, row: &Layer) {
        let now = self.e.focus.time;
        let current = sc.camera_for(row, now);
        let act = |camera: &str, anchor: &str, layer| {
            Action::Composite(row.id.clone(), camera.into(), anchor.into(), layer)
        };
        let mut options = vec![
            Choice::new(
                "Use timeline order",
                "Composite on the canvas",
                Icon::Layers,
                current.is_none(),
                act("", "", 0),
            )
            .category("Canvas"),
        ];
        for camera in sc.layers.iter().filter(|l| l.kind == "camera") {
            let id = &camera.id;
            let selected = current == Some(id.as_str());
            let level = row.v("afterLayer", now, 0.);
            let target = |title: &str| format!("{}  /  {title}", camera.name);
            options.push(Choice::new(
                target("Behind all 3D"),
                "Below every render layer",
                Icon::Shot,
                selected && level == -33.,
                act(id, "", -33),
            ));
            options.push(Choice::new(
                target("Between layers"),
                "After 0, before 1",
                Icon::Layers,
                selected && level == 0.,
                act(id, "", 0),
            ));
            for obj in sc
                .layers
                .iter()
                .filter(|o| o.world() && o.prop("renderLayer").is_some() && !o.locked && o.id != row.id)
            {
                let title = target(&format!("Behind {}", obj.name));
                options.push(Choice::new(
                    title,
                    "Bring this object forward",
                    Icon::World,
                    false,
                    act(id, &obj.id, 0),
                ));
            }
        }
        let list = List::new("Place behind", options).heading(format!("Place {}", row.name));
        self.dialogs.push(Dialog::SourceOptions(list));
    }
    pub(super) fn layer_buttons(
        &mut self,
        ui: &Ui,
        r: Rect,
        sc: &Source,
        row: &Layer,
        kind: Group,
    ) -> Option<f32> {
        if self.e.focus.selected.len() > 1 || row.locked || row.world() && !row.camera_rect() {
            return None;
        }
        match kind {
            Group::CropMask
                if (row.canvas() || row.surface_crop())
                    && row
                        .prop(if row.kind == "camera" {
                            "outClipLeft"
                        } else {
                            "clipLeft"
                        })
                        .is_some() =>
            {
                let cropping = self.canvas.cropping == row.id;
                if self
                    .kit
                    .button(
                        ui,
                        area(r, r.width() - 79., 0., 79., 26.),
                        Button::new("crop", if cropping { "Done" } else { "Crop" })
                            .icon(Icon::Crop)
                            .hint(if row.surface_crop() {
                                "Crop the source before placing it in 3D"
                            } else {
                                "Drag a canvas edge or corner. Alt-drag also works outside crop mode."
                            })
                            .flat()
                            .selected(cropping)
                            .compact(),
                    )
                    .clicked()
                {
                    self.action(Action::Crop);
                }
                if self
                    .kit
                    .button(
                        ui,
                        area(r, r.width() - 109., 0., 30., 26.),
                        Button::icon_only("reset-crop", Icon::Reset, "Reset crop at this frame"),
                    )
                    .clicked()
                {
                    self.action(Action::Arrange("uncrop"));
                }
                Some(109.)
            }
            Group::LayerOrder if row.prop("inCamera").is_some() => {
                let current = sc
                    .camera_for(row, self.e.focus.time)
                    .and_then(|k| sc.layer(k))
                    .map_or("Place behind…", |l| l.name.as_str());
                let text = ellipsis(ui.painter(), current, 12., 96.);
                if self
                    .kit
                    .button(
                        ui,
                        area(r, r.width() - 134., 0., 134., 26.),
                        Button::new("behind", &text)
                            .icon(Icon::Layers)
                            .hint("Place behind 3D objects or return to canvas order")
                            .flat()
                            .compact(),
                    )
                    .clicked()
                {
                    self.placement_list(sc, row);
                }
                Some(134.)
            }
            _ => None,
        }
    }
    pub(super) fn effect_section(&mut self, ui: &mut Ui, l: &Layer, fx: &[&Layer], now: i32, row_h: f32) {
        let c = self.kit.colors;
        let kind = Group::Effects;
        let r = full_row(ui, row_h);
        if self.fields.scroll_fx {
            self.fields.disclosures.set(&l.kind, kind, true);
            ui.scroll_to_rect_animation(r, Some(egui::Align::Min), egui::style::ScrollAnimation::none());
            self.fields.scroll_fx = false;
        }

        let open = self.fields.disclosures.open(&l.kind, kind, true);
        let folded = !open;
        hline(ui.painter(), r, r.top(), c.line);
        let camera = l.kind == "camera";
        let head = area(r, 0., 0., r.width() - if camera { 130. } else { 65. }, 28.);
        if self
            .kit
            .disclosure(
                ui,
                head,
                (&l.kind, kind),
                &format!("{}   {}", kind.label(), fx.len()),
                open,
            )
            .clicked()
        {
            self.fields.disclosures.set(&l.kind, kind, !open);
        }
        if self
            .kit
            .button(
                ui,
                area(r, r.width() - 65., 0., 65., 26.),
                Button::new("add-effect", "Add")
                    .icon(Icon::Plus)
                    .hint("Add an effect")
                    .flat()
                    .compact(),
            )
            .clicked()
        {
            self.action(Action::Effects)
        }
        if camera
            && self
                .kit
                .button(
                    ui,
                    area(r, r.width() - 130., 0., 65., 26.),
                    Button::new("feed", "Feed")
                        .icon(Icon::Feed)
                        .hint("Reuse this camera output")
                        .flat()
                        .compact(),
                )
                .clicked()
        {
            self.action(Action::AddFeed(l.id.clone()));
        }
        if folded {
            return;
        }
        for row in fx {
            let r = full_row(ui, row_h);
            if !ui.is_rect_visible(r) {
                continue;
            }
            let p = ui.painter();
            let over = ui.rect_contains_pointer(r);
            fill(p, r, if over { c.hover } else { c.control });
            let power = area(r, 0., 0., 26., 26.);
            let enabled = row.v(row.visibility(), now, 1.) > 0.5;
            draw_diamond(
                p,
                power.center(),
                5.5,
                if enabled { c.violet } else { c.weak },
                enabled,
            );
            if click(ui, power, ("disable", &row.id))
                .on_hover_text(if enabled {
                    "Disable effect"
                } else {
                    "Enable effect"
                })
                .clicked()
            {
                self.action(Action::SetNumber(
                    row.id.clone(),
                    row.visibility().into(),
                    if enabled { 0. } else { 1. },
                ))
            }
            let name = area(r, 30., 0., r.width() - 62., 26.);
            label(
                p,
                name,
                &ellipsis(p, &row.name, 13., name.width() - 38.),
                13.,
                if enabled { c.ink } else { c.secondary },
            );
            right(p, name, "Edit", 12., c.teal);
            if click(ui, name, ("fx", &row.id))
                .on_hover_text(&row.name)
                .clicked()
            {
                self.action(Action::Select(row.id.clone()))
            }
            if self
                .kit
                .button(
                    ui,
                    area(r, r.width() - 27., 1., 26., 24.),
                    Button::icon_only(("remove-fx", &row.id), Icon::Close, "Remove effect"),
                )
                .clicked()
            {
                self.action(Action::RemoveFx(row.id.clone()))
            }
        }
    }
}
