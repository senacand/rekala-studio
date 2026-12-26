// SPDX-License-Identifier: MPL-2.0
//! The same resolved groups drive both scroll measurements and drawing.
use super::*;

fn starts_closed(name: Group) -> bool {
    matches!(
        name,
        Group::LightShadows
            | Group::CropMask
            | Group::TiltDepth
            | Group::Reframe
            | Group::Routing
            | Group::Gradient
            | Group::Outline
            | Group::TextShadow
            | Group::Glow
            | Group::Background
    )
}

struct Section<'a> {
    kind: Group,
    keys: Vec<&'a str>,
    header: bool,
    folded: bool,
}
impl Section<'_> {
    fn slots(&self, mix: MixRows) -> usize {
        usize::from(self.header)
            + if self.folded {
                0
            } else {
                self.keys.len() + if self.kind == Group::Audio { mix.extra() } else { 0 }
            }
    }
}

impl<'a> Panel<'a> {
    fn material(&self, tab: InspectorPage) -> bool {
        matches!(
            tab,
            InspectorPage::General | InspectorPage::Layer | InspectorPage::Transform
        ) && self.layer.material_target()
    }
    fn sections(&self, fields: &Fields, tab: InspectorPage, pin_shared: bool) -> Vec<Section<'a>> {
        let (l, sc, mix, now) = (self.layer, self.source, self.mix, self.now);
        let material = self.material(tab);
        let mut groups: Vec<(Group, Vec<&str>)> = vec![];
        for key in &l.order {
            // A point emits in every direction. Retain the authored keys
            // for switching back to Spot, but only display active controls.
            if l.light()
                && (key == "scale"
                    || l.point_light(now)
                        && matches!(key.as_str(), "rx" | "ry" | "rz" | "coneAngle" | "coneSoft"))
            {
                continue;
            }
            if pin_shared && matches!(key.as_str(), "enabled" | "backgroundMode") {
                continue;
            }
            if key == "text" || key == "afterLayer" && sc.camera_for(l, now).is_none() {
                continue;
            }
            let (want, kind) = channel(l, key);
            if kind == Group::Audio {
                if !mix.active {
                    continue;
                }
            } else if tab != InspectorPage::General
                && tab != want
                && !(l.kind == "camera" && kind == Group::Visibility)
            {
                continue;
            }
            if let Some(row) = groups.iter_mut().find(|r| r.0 == kind) {
                row.1.push(key)
            } else {
                groups.push((kind, vec![key]))
            }
        }
        if mix.visible() && !groups.iter().any(|(n, _)| *n == Group::Audio) {
            groups.push((Group::Audio, Vec::new()));
        }
        if material && !groups.iter().any(|(n, _)| *n == Group::Material) {
            groups.push((Group::Material, Vec::new()));
        }
        if l.effect() {
            groups.sort_by_key(|(name, _)| match *name {
                Group::Visibility => 0,
                Group::Routing => 2,
                _ => 1,
            });
        } else if tab == InspectorPage::Style {
            groups.sort_by_key(|(name, _)| match *name {
                Group::Fill => 0,
                Group::Gradient => 1,
                Group::Outline => 2,
                Group::TextShadow => 3,
                Group::Glow => 4,
                Group::Background => 5,
                _ => 6,
            });
        } else if tab == InspectorPage::Motion {
            groups.sort_by_key(|(name, _)| match *name {
                Group::Timing => 0,
                Group::WriteOn => 1,
                _ => 2,
            });
        } else if tab == InspectorPage::Layer || !matches!(l.kind.as_str(), "text" | "audio") {
            groups.sort_by_key(|(name, _)| match *name {
                Group::Visibility => 0,
                Group::Transform => 1,
                Group::Lens => 2,
                Group::Lighting | Group::LightShadows => 3,
                Group::Appearance | Group::Fill => 4,
                Group::Material | Group::Audio => 5,
                Group::Size => 6,
                Group::TiltDepth => 7,
                Group::CropMask => 9,
                Group::LayerOrder => 10,
                _ => 8,
            });
        }

        groups
            .into_iter()
            .map(|(kind, keys)| {
                let header = !matches!(kind, Group::Visibility | Group::Timing);
                let default_closed =
                    starts_closed(kind) || kind == Group::Audio && l.kind != "audio" && !mix.detached;
                let folded = header && !fields.disclosures.open(&l.kind, kind, !default_closed);
                Section {
                    kind,
                    keys,
                    header,
                    folded,
                }
            })
            .collect()
    }

    fn effect_slots(&self, fields: &Fields) -> usize {
        if !self.accepts_fx {
            return 0;
        }
        if fields.scroll_fx || fields.disclosures.open(&self.layer.kind, Group::Effects, true) {
            self.fx.len() + 1
        } else {
            1
        }
    }
}

impl App {
    pub(super) fn inspector_body(
        &mut self,
        ui: &mut Ui,
        panel: &Panel<'_>,
        viewport: Rect,
        pin_shared: bool,
        tab: InspectorPage,
    ) {
        let l = panel.layer;
        if tab == InspectorPage::Materials {
            if let Err(err) = self.slot_panel(ui, l, panel.doc) {
                self.surface_error(ui, &err);
            }
            return;
        }
        if tab == InspectorPage::Tracking {
            self.tracker_panel(ui, panel.source, l);
            return;
        }
        if tab == InspectorPage::Speed {
            self.speed_panel(ui, l);
            return;
        }
        ui.spacing_mut().item_spacing.y = 4.;
        if l.kind == "text" && tab == InspectorPage::Text {
            self.type_panel(ui, l, (viewport.height() - 1.).max(0.));
            return;
        }
        if l.kind == "text" && tab == InspectorPage::Style {
            self.browse_styles(ui);
        }
        if tab == InspectorPage::Motion {
            let a = full_row(ui, 30.);
            if self
                .kit
                .button(
                    ui,
                    a,
                    Button::new("animate", "Animate…")
                        .icon(Icon::Key)
                        .hint("Show motion presets"),
                )
                .clicked()
            {
                self.show_motion()
            }
        }

        let groups = panel.sections(&self.fields, tab, pin_shared);
        let slots =
            groups.iter().map(|s| s.slots(panel.mix)).sum::<usize>() + panel.effect_slots(&self.fields);
        let row_h = row_stride((viewport.height() - 1.).max(0.), slots) - 4.;

        for group in groups {
            if group.header {
                self.section_header(ui, panel, tab, &group, row_h);
                if group.folded {
                    continue;
                }
            }
            for k in group.keys {
                if let Some(prop) = l.prop(k).filter(|p| p.kind == "text") {
                    self.inline_property(ui, l, k, prop);
                } else {
                    let r = full_row(ui, row_h);
                    self.reveal_property_row(ui, r, l, k, viewport);
                }
            }
            if group.kind == Group::Audio {
                self.mix_tools(ui, panel.source, l, panel.mix, row_h);
            }
        }
        if panel.accepts_fx {
            self.effect_section(ui, l, &panel.fx, panel.now, row_h);
        }
        ui.add_space(4.);
    }

    fn inline_property(&mut self, ui: &mut Ui, l: &Layer, k: &str, prop: &Property) {
        let c = self.kit.colors;
        let name = full_row(ui, 21.);
        label(
            ui.painter(),
            name,
            &ellipsis(ui.painter(), &prop.label, 12., name.width()),
            12.,
            c.secondary,
        );
        let mut text = prop.track.text.clone();
        let field = ui.add_enabled(
            !l.locked && !prop.track.locked,
            line_editor(&mut text)
                .id_salt(("string control", &l.id, k))
                .char_limit(512)
                .desired_width(f32::INFINITY),
        );
        if self.fields.scroll.as_deref() == Some(k) {
            field.scroll_to_me(Some(egui::Align::Center));
            self.fields.scroll = None;
        }
        if field.gained_focus() {
            self.e.focus.channel = k.into();
            self.e.focus.keys.clear();
        }
        if field.changed() {
            let result = self.e.type_text(&l.id, k, &text);
            self.finish(result);
        }
        let help = s(&prop.meta, "help");
        if !help.is_empty() {
            field.on_hover_text(help);
        }
        ui.add_space(5.);
    }

    fn section_header(
        &mut self,
        ui: &mut Ui,
        panel: &Panel<'_>,
        tab: InspectorPage,
        group: &Section<'_>,
        row_h: f32,
    ) {
        let (l, sc, doc, mix) = (panel.layer, panel.source, panel.doc, panel.mix);
        let c = self.kit.colors;
        let kind = group.kind;
        let title = kind.label();
        let keys = &group.keys;
        let shut = group.folded;
        let r = full_row(ui, row_h);
        let h = kind
            .color_channels()
            .filter(|f| f.iter().all(|x| l.prop(x).is_some()));

        let picker = kind == Group::Material && panel.material(tab);
        let heading = if picker && l.kind == "output" {
            "Environment"
        } else if picker && l.world() {
            "Base look"
        } else {
            title
        };

        hline(ui.painter(), r, r.top() - 1.5, c.line);
        let tools = kind == Group::Transform && (l.canvas() && !l.world() || tab == InspectorPage::Output);
        if kind == Group::Audio {
            self.audio_header(ui, r, l, mix.active);
        }
        let tools_width = if picker {
            self.material_picker(ui, r, l, doc, keys.is_empty())
        } else if let Some(used) = self.layer_buttons(ui, r, sc, l, kind) {
            used
        } else if kind == Group::Audio {
            89.
        } else if tools {
            if r.width() >= 243. { 149. } else { 59. }
        } else if h.is_some() {
            43.
        } else {
            0.
        };
        if tools {
            let left = r.width() - tools_width;
            let a = tools_width * 0.54;
            let btn = area(r, left, 0., a, 26.);
            if self
                .kit
                .button(
                    ui,
                    btn,
                    Button::new("arrange", if a > 50. { "Arrange" } else { "" })
                        .icon(Icon::Layout)
                        .hint("Arrange on canvas")
                        .flat(),
                )
                .clicked()
            {
                self.arrange_menu(btn.left_bottom());
            }
            if self
                .kit
                .button(
                    ui,
                    area(r, left + a, 0., tools_width - a, 26.),
                    Button::new("motion", if a > 50. { "Motion" } else { "" })
                        .icon(Icon::Key)
                        .hint("Motion presets")
                        .flat(),
                )
                .clicked()
            {
                self.show_motion()
            }
        }

        let header = area(r, 0., 0., r.width() - tools_width, row_h + 2.);
        if picker && keys.is_empty() {
            label(
                ui.painter(),
                area(header, 20., 0., header.width() - 22., header.height()),
                heading,
                metrics::BODY,
                c.ink,
            );
        } else if self
            .kit
            .disclosure(ui, header, (&l.kind, kind), heading, !shut)
            .clicked()
        {
            self.fields.disclosures.set(&l.kind, kind, shut);
        }
        if let Some(fields) = h {
            self.tint_field(ui, r, l, fields, title);
        }
    }
}
