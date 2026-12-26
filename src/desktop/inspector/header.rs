// SPDX-License-Identifier: MPL-2.0
//! Controls that stay above the scrolling properties.
use super::*;

impl App {
    pub(super) fn layer_header(&mut self, ui: &mut Ui, r: Rect, panel: &Panel<'_>) {
        let l = panel.layer;
        let count = self.e.focus.selected.len();
        let header = area(r, 1., 0., r.width() - 1., 42.);
        let h = r.width();
        let c = self.kit.colors;
        let pp = ui.painter().clone();
        let p = &pp;
        let title = if count > 1 {
            format!("{count} objects")
        } else {
            l.name.clone()
        };
        self.kit.icon(
            p,
            area(r, 14., 0., 18., 42.).center(),
            symbol(l),
            18.,
            if l.kind == "camera" { c.blue } else { c.by_layer(l) },
        );
        let name_box = area(r, 40., 4., h - if l.receives_fx() { 171. } else { 117. }, 34.);
        label(
            p,
            name_box,
            &ellipsis(p, &title, 15., name_box.width()),
            15.,
            c.ink,
        );
        if click(ui, name_box, "inspector rename")
            .on_hover_text(&title)
            .double_clicked()
        {
            self.action(Action::EditName)
        }
        if panel.accepts_fx
            && self
                .kit
                .button(
                    ui,
                    area(r, h - 125., 6., 50., 30.),
                    Button::new("effects", &panel.fx.len().to_string())
                        .icon(Icon::Sparkles)
                        .hint("Show the effect stack")
                        .flat()
                        .compact(),
                )
                .clicked()
        {
            self.fields.scroll_fx = true;
            if l.kind == "text" || l.kind == "video" || l.kind == "scene" {
                self.fields.tab = InspectorPage::Layer;
            }
            if l.kind == "model" {
                self.fields.tab = InspectorPage::Transform;
            }
        }
        if self
            .kit
            .button(
                ui,
                area(r, h - 73., 6., 31., 30.),
                Button::icon_only(
                    "lock",
                    if l.locked { Icon::Locked } else { Icon::Unlocked },
                    "Lock layer",
                )
                .selected(l.locked),
            )
            .clicked()
        {
            self.action(Action::Lock)
        }
        if self
            .kit
            .button(
                ui,
                area(r, h - 41., 6., 31., 30.),
                Button::icon_only("layer-options", Icon::More, "Object options"),
            )
            .clicked()
        {
            self.object_menu(pos2(header.right() - 330., header.bottom()))
        }
    }

    pub(super) fn layer_controls(&mut self, ui: &mut Ui, inner: Rect, panel: &Panel<'_>) -> f32 {
        let (l, sc, doc, now) = (panel.layer, panel.source, panel.doc, panel.now);
        let c = self.kit.colors;
        let pp = ui.painter().clone();
        let p = &pp;
        let mut y = 0.;
        let w = inner.width();
        if matches!(l.kind.as_str(), "scene" | "set") {
            let set = l.kind == "set";
            let room = if set { w } else { w - 86. };
            if self
                .kit
                .button(
                    ui,
                    area(inner, 0., y, room, 28.),
                    Button::new("edit-source", if set { "Edit Set" } else { "Open scene" })
                        .icon(if set { Icon::World } else { Icon::Layers })
                        .hint("Open source")
                        .flat(),
                )
                .clicked()
            {
                self.action(Action::Enter)
            }
            if !set
                && self
                    .kit
                    .button(
                        ui,
                        area(inner, room + 2., y, 84., 28.),
                        Button::new("trim", "Trim")
                            .icon(Icon::Trim)
                            .hint("Set clip timing")
                            .flat(),
                    )
                    .clicked()
            {
                self.action(Action::Clip(crate::desktop::clips::Command::Timing))
            }
            y += 32.;
        }
        if l.displays_scene() && l.can_display() {
            let title = sc
                .layer(&l.id)
                .and_then(|r| doc.source(&r.source))
                .map_or("Scene texture", |s| s.name.as_str());
            if self
                .kit
                .button(
                    ui,
                    area(inner, 0., y, w - 40., 28.),
                    Button::new("screen", &ellipsis(p, title, 13., w - 84.))
                        .icon(Icon::Layers)
                        .hint("Open Scene texture · Enter")
                        .flat(),
                )
                .clicked()
            {
                self.action(Action::Enter)
            }
            if self
                .kit
                .button(
                    ui,
                    area(inner, w - 38., y, 38., 28.),
                    Button::icon_only("scene-texture", Icon::Down, "Change Scene texture"),
                )
                .clicked()
            {
                self.show_menu(
                    "Scene texture",
                    inner.min + vec2(0., y + 28.),
                    self.screen_options(l),
                );
            }
            y += 32.;
        }
        if l.effect() {
            let owner = sc.layer(sc.effect_owner(l, now));
            if let Some(o) = owner
                && self
                    .kit
                    .button(
                        ui,
                        area(inner, -6., y, w + 8., 28.),
                        Button::new("target", &ellipsis(p, &o.name, 13., w - 34.))
                            .icon(Icon::Back)
                            .hint("Back to effect target")
                            .flat()
                            .text_size(metrics::BODY),
                    )
                    .clicked()
            {
                self.action(Action::Select(o.id.clone()))
            }
            y += 33.;
        }
        if l.can_place() && !sc.is_set {
            label(p, area(inner, 0., y, 73., 26.), "Placement", 12., c.secondary);
            for (i, &(world, icon, title)) in
                [(false, Icon::Canvas, "Canvas"), (true, Icon::Plane, "3D plane")]
                    .iter()
                    .enumerate()
            {
                let a = (w - 78.) / 2.;
                if self
                    .kit
                    .button(
                        ui,
                        area(inner, 75. + i as f32 * (a + 3.), y, a, 27.),
                        Button::new(("placement", world), title)
                            .icon(icon)
                            .flat()
                            .selected(l.world() == world)
                            .compact(),
                    )
                    .clicked()
                {
                    self.action(Action::SetPlacement(world))
                }
            }
            y += 32.;
        }
        if (now < l.start || now >= l.end()) && !l.effect() && l.kind != "output" {
            let nearest = if now < l.start { l.start } else { l.end() - 1 };
            let context = rekala_studio::scope::Scope::in_context(&self.e);
            let clock = nearest.saturating_add(context.as_ref().map_or(0, |q| q.origin));
            let within = context.is_none_or(|q| (q.first..=q.last).contains(&clock));
            let caption = if within {
                format!("Jump to {}", timecode(clock))
            } else {
                "Adjust layer timing…".into()
            };
            if self
                .kit
                .button(
                    ui,
                    area(inner, 0., y, w, 26.),
                    Button::new("duration", &caption)
                        .icon(Icon::Clock)
                        .hint(if within {
                            "Show this layer at its nearest edge"
                        } else {
                            "This layer is outside the current Scene clip"
                        })
                        .flat(),
                )
                .clicked()
            {
                self.e.focus.playing = false;
                if within {
                    self.e.seek(nearest);
                    self.action(Action::Timing(crate::desktop::timing::Command::Center));
                } else if matches!(l.kind.as_str(), "video" | "audio" | "scene") {
                    self.action(Action::Clip(crate::desktop::clips::Command::Timing));
                } else {
                    self.action(Action::Object(crate::desktop::menus::context::Item::Timing));
                }
            }
            y += 32.;
        }
        if matches!(l.kind.as_str(), "audio" | "video") && self.e.focus.selected.len() == 1 {
            self.media_transport(ui, area(inner, 0., y - 2., w, 26.), l);
            y += 31.;
        }

        y
    }
}
