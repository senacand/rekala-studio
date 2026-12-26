// SPDX-License-Identifier: MPL-2.0
//! The pack overview uses the preset grid. Opening a cover is navigation.
//! Adding an entire example is an explicit action, or a drag to the timeline.
use super::*;
use rekala_studio::packs::COLLECTIONS;

impl App {
    pub(super) fn collection_header(&mut self, ui: &Ui, search: &mut Rect, dest: Rect) {
        let c = self.kit.colors;
        let selected = self.browser.collection;
        let active = COLLECTIONS.iter().find(|it| it.id == selected);
        let overview = selected.is_empty() && self.browser.query.is_empty();
        let split = if overview {
            ((dest.width() + 18.) * 0.54).min(159.)
        } else {
            ((dest.width() + 18.) * 0.63).min(184.)
        };
        if !overview
            && self
                .kit
                .button(
                    ui,
                    area(*search, -1., 0., 26., 28.),
                    Button::icon_only("packs-back", Icon::Back, "Back to collections"),
                )
                .clicked()
        {
            self.browser.show_packs();
            return;
        }
        let dx = if overview { 0. } else { 28. };
        let choose = area(*search, dx, 0., split - dx - 6., 28.);
        let name = active.map_or(if overview { "Studio packs" } else { "All items" }, |pack| {
            pack.name
        });
        if self
            .kit
            .button(
                ui,
                choose,
                Button::new("pack", &ellipsis(ui.painter(), name, 12., choose.width() - 32.))
                    .icon(Icon::Down)
                    .hint("Browse Studio packs")
                    .compact(),
            )
            .clicked()
        {
            let mut choices = vec![
                Entry::new(Icon::Assets, "Collections", Action::ShowPacks),
                Entry::new(Icon::Layers, "All items", Action::Collection("all")),
            ];
            choices.extend(
                COLLECTIONS
                    .iter()
                    .map(|it| Entry::new(Icon::Assets, it.name, Action::Collection(it.id))),
            );
            self.show_menu("Studio packs", choose.left_bottom(), choices);
        }
        search.min.x += split - 2.;
        if overview {
            label(
                ui.painter(),
                area(dest, 3., 0., dest.width() - 109., 25.),
                "Collections",
                13.,
                c.ink,
            );
            if self
                .kit
                .button(
                    ui,
                    area(dest, dest.width() - 96., 0., 96., 25.),
                    Button::new("all-packs", "All items")
                        .icon(Icon::Right)
                        .hint("Browse every pack item")
                        .compact(),
                )
                .clicked()
            {
                self.browser.open_collection("all");
            }
            return;
        }
        let mut target = dest;
        if let Some(pack) = active {
            target.max.x -= 111.;
            if self
                .kit
                .button(
                    ui,
                    area(dest, dest.width() - 106., 0., 106., 26.),
                    Button::new("add-example", "Add example")
                        .icon(Icon::NewScene)
                        .hint(pack.hint)
                        .compact(),
                )
                .clicked()
            {
                self.action(Action::Pack(pack.example()));
            }
        }
        if let Some(sc) = self.e.active() {
            let current = self
                .e
                .current()
                .and_then(|l| {
                    if l.effect() {
                        sc.layer(sc.effect_owner(l, self.e.focus.time))
                    } else {
                        Some(l)
                    }
                })
                .filter(|l| l.receives_fx() || l.material_target())
                .or_else(|| sc.output());
            let text = current.map_or_else(|| "Select target".to_owned(), |l| format!("FX on {}", l.name));
            if self
                .kit
                .button(
                    ui,
                    target,
                    Button::new(
                        "pack-target",
                        &ellipsis(ui.painter(), &text, 12., target.width() - 31.),
                    )
                    .icon(Icon::Sparkles)
                    .hint("Choose an effect or material target")
                    .compact(),
                )
                .clicked()
            {
                let entries = sc
                    .layers
                    .iter()
                    .filter(|l| !l.locked && (l.receives_fx() || l.material_target()))
                    .map(|l| Entry::new(symbol(l), &l.name, Action::Select(l.id.clone())))
                    .collect();
                self.show_menu("Select a target", target.left_bottom(), entries);
            }
        }
    }
    pub(super) fn collection_cards(&mut self, ui: &mut Ui, q: &str) {
        let selected = self.browser.collection;
        let gallery::Grid { cols, w, h } = gallery::Grid::new(ui);
        let c = self.kit.colors;
        let lib = self.e.lib.clone();
        if selected.is_empty() && q.is_empty() {
            for row in COLLECTIONS.chunks(cols) {
                let base = ui.allocate_exact_size(vec2(w * cols as f32, h), Sense::hover()).0;
                if !ui.is_rect_visible(base) {
                    continue;
                }
                for (i, pack) in row.iter().enumerate() {
                    let card = area(base, i as f32 * w + 1., 0., w - 6., h - 6.);
                    let sample = area(card, 0., 0., card.width(), card.height() - 25.);
                    let hit = region(ui, card, ("collection", pack.id), Sense::click_and_drag())
                        .on_hover_cursor(CursorIcon::PointingHand);
                    let add = Action::Pack(pack.example());
                    hit.dnd_set_drag_payload(DropItem {
                        action: add.clone(),
                        name: pack.name.into(),
                    });
                    let p = ui.painter();
                    fill(p, card, if hit.hovered() { c.active } else { c.control });
                    if let Some(t) = self
                        .tiles
                        .fetch(format!("pack-{}", pack.id), || Input::Cover(pack.cover))
                    {
                        gallery::crop_picture(p, sample, t.id(), t.aspect_ratio());
                    }
                    gallery::caption(p, c, card, pack.name, hit.hovered());
                    if hit.clicked() {
                        self.browser.open_collection(pack.id);
                    }
                    if hit.secondary_clicked() {
                        self.show_menu(
                            pack.name,
                            hit.interact_pointer_pos().unwrap_or(card.left_bottom()),
                            vec![
                                Entry::new(Icon::Assets, "Explore collection", Action::Collection(pack.id)),
                                Entry::new(Icon::NewScene, "Add example", add),
                            ],
                        );
                    }
                    let count = lib
                        .all("packs")
                        .iter()
                        .filter(|item| s(item, "pack") == pack.id)
                        .count();
                    hit.on_hover_text(format!("{}   /   {count} items\n{}", pack.name, pack.hint));
                }
            }
            return;
        }
        let mut rows = lib
            .all("packs")
            .iter()
            .filter(|item| {
                (selected.is_empty() || selected == "all" || selected == s(item, "pack"))
                    && ["id", "name", "about", "collection", "kind"]
                        .iter()
                        .any(|field| s(item, field).to_lowercase().contains(q))
            })
            .collect::<Vec<_>>();
        rows.sort_by_key(|item| {
            let pack = COLLECTIONS.iter().position(|pack| pack.id == s(item, "pack"));
            let kind = match s(item, "kind") {
                "type" => 0,
                "mesh" => 1,
                "2d" => 2,
                "stack" => 3,
                "world" => 4,
                "effect" => 5,
                _ => 6,
            };
            (pack, kind)
        });
        if rows.is_empty() {
            ui.label("No matching items");
        }
        for chunk in rows.chunks(cols) {
            let base = ui.allocate_exact_size(vec2(w * cols as f32, h), Sense::hover()).0;
            if !ui.is_rect_visible(base) {
                continue;
            }
            for (i, item) in chunk.iter().enumerate() {
                let id = s(item, "id");
                let title = s(item, "name");
                let icon = match s(item, "kind") {
                    "mesh" | "surface" | "world" => Icon::World,
                    "2d" => Icon::Picture,
                    "type" => Icon::Type,
                    "transition" => Icon::Transition,
                    "stack" => Icon::Layers,
                    _ => Icon::Sparkles,
                };
                let card = area(base, i as f32 * w + 1., 0., w - 6., h - 6.);
                let sample = area(card, 0., 0., card.width(), card.height() - 25.);
                let hit = region(ui, card, ("item", id), Sense::click_and_drag())
                    .on_hover_cursor(CursorIcon::PointingHand);
                let act = Action::Pack(id.into());
                hit.dnd_set_drag_payload(DropItem {
                    action: act.clone(),
                    name: title.into(),
                });
                let p = ui.painter();
                fill(p, card, if hit.hovered() { c.active } else { c.control });
                fill(p, sample, c.field);
                let frame = if hit.hovered() && !self.e.focus.playing && !ui.input(|i| i.pointer.any_down()) {
                    self.tiles.live_card(ui.ctx(), "packs", id)
                } else {
                    None
                };
                let tex = frame.or_else(|| {
                    self.tiles
                        .fetch(format!("item/{id}"), || Input::Card("packs", id.into(), None))
                        .map(egui::TextureHandle::id)
                });
                if let Some(tex) = tex {
                    gallery::crop_picture(p, sample, tex, 16. / 9.);
                }
                fill(p, area(card, 3., 3., 21., 21.), c.bar);
                self.kit.icon(p, card.min + vec2(13.5, 13.5), icon, 14., c.ink);
                gallery::caption(p, c, card, title, hit.hovered());
                if hit.clicked() {
                    self.action(act.clone());
                }
                if hit.secondary_clicked() {
                    let mut choices = vec![Entry::new(icon, "Apply to selection", act)];
                    if let Some(pack) = COLLECTIONS.iter().find(|pack| pack.id == s(item, "pack")) {
                        choices.push(Entry::new(Icon::Assets, pack.name, Action::Collection(pack.id)));
                    }
                    choices.push(Entry::new(Icon::Back, "All packs", Action::ShowPacks));
                    self.show_menu(
                        title,
                        hit.interact_pointer_pos().unwrap_or(card.left_bottom()),
                        choices,
                    );
                }
                hit.on_hover_text(s(item, "about"));
            }
        }
    }
}
