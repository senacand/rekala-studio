// SPDX-License-Identifier: MPL-2.0
//! Browse editable preset previews for styles, motion, effects and transitions.
use super::*;
impl App {
    pub(super) fn presets(&mut self, ui: &mut Ui, q: &str) {
        let c = self.kit.colors;
        let lib = self.e.lib.clone();
        let doc = self.e.project.clone();
        let text = self.browser.tab == Tab::Text;
        let (table, prefix) = if text {
            ("styles", "type")
        } else {
            self.browser.section.catalog()
        };
        let mut rows = lib.all(table).iter().collect::<Vec<_>>();
        if text {
            rows.extend(arr(&doc.seq, "textStyles"));
        }
        if table == "effects" || table == "transitions" {
            rows.extend(doc.assets.iter().map(Arc::as_ref).filter(|a| {
                s(a, "scriptType")
                    == if table == "effects" {
                        "effect"
                    } else {
                        "transition"
                    }
            }));
        }
        let category = |val: &serde_json::Value| {
            if !s(val, "scriptType").is_empty() {
                "Project".to_owned()
            } else {
                let cat = s(val, if table == "motion" { "group" } else { "category" });
                if text && lib.entry("styles", s(val, "id")).is_none() {
                    "Saved".into()
                } else {
                    cat.to_owned()
                }
            }
        };
        if !self.browser.category.is_empty() {
            rows.retain(|x| category(x) == self.browser.category);
        }
        if table == "effects" {
            rows.sort_by_cached_key(|x| (category(x), s(x, "name").to_lowercase()));
        }
        rows.retain(|x| {
            [
                "id",
                "name",
                "category",
                "description",
                "group",
                "title",
                "family",
            ]
            .iter()
            .any(|k| s(x, k).to_lowercase().contains(q))
        });
        if rows.is_empty() {
            ui.label(if !text {
                "No matching presets"
            } else if self.browser.category == "Saved" {
                "Save a style to see it here."
            } else {
                "No matching styles"
            });
            return;
        }
        let gallery::Grid { cols, w, h } = gallery::Grid::new(ui);
        let gallery = self.tiles.gallery.clone();
        for chunk in rows.chunks(cols) {
            let (base, _) = ui.allocate_exact_size(vec2(w * cols as f32, h), Sense::hover());
            if !ui.is_rect_visible(base) {
                continue;
            }
            for (i, item) in chunk.iter().enumerate() {
                let id = s(item, "id");
                let name = if s(item, "name").is_empty() {
                    s(item, "title")
                } else {
                    s(item, "name")
                };
                let card = area(base, i as f32 * w + 1., 0., w - 6., h - 6.);
                let act = match table {
                    "styles" => Action::SetStyle(id.into()),
                    "motion" => Action::SetMotion(id.into()),
                    "transitions" => Action::AddTransition(id.into()),
                    _ => Action::AddFx(id.into()),
                };
                let hit = region(ui, card, ("preset", id), Sense::click_and_drag())
                    .on_hover_cursor(CursorIcon::PointingHand);
                hit.dnd_set_drag_payload(DropItem {
                    action: act.clone(),
                    name: name.into(),
                });
                let p = ui.painter();
                let active = hit.hovered();
                fill(p, card, if active { c.active } else { c.control });
                let img = area(card, 0., 0., card.width(), card.height() - 25.);
                fill(p, img, if text { rgb(0x292c35) } else { rgb(0x101214) });
                if text {
                    let key = format!("type/{}/{}", doc.id, id);
                    if let Some(tex) = self
                        .tiles
                        .fetch(key, || Input::Style(doc.clone(), self.e.root.clone(), id.into()))
                    {
                        let size = vec2(16., 9.) * (img.width() / 16.).min(img.height() / 9.);
                        p.image(
                            tex.id(),
                            Rect::from_center_size(img.center(), size),
                            rect(0., 0., 1., 1.),
                            Color::WHITE,
                        );
                    } else {
                        self.kit.icon(p, img.center(), Icon::Type, 17., c.secondary)
                    }
                } else {
                    let key = format!("{prefix}-{id}");
                    let built_in =
                        matches!(table, "effects" | "transitions") && lib.entry(table, id).is_some();
                    let frame =
                        if built_in && active && !self.e.focus.playing && !ui.input(|i| i.pointer.any_down())
                        {
                            self.tiles.live_card(ui.ctx(), table, id)
                        } else {
                            None
                        };
                    let texture = frame.or_else(|| {
                        if !built_in && table != "motion" {
                            return None;
                        }
                        self.tiles
                            .fetch(key.clone(), || Input::File(gallery.join(format!("{key}.jpg"))))
                            .map(egui::TextureHandle::id)
                    });
                    if let Some(id) = texture {
                        gallery::crop_picture(p, img, id, 16. / 9.)
                    } else {
                        self.kit.icon(
                            p,
                            img.center(),
                            if built_in { Icon::Sparkles } else { Icon::Script },
                            20.,
                            c.secondary,
                        )
                    }
                }
                gallery::caption(p, c, card, name, active);
                if active {
                    border(p, card, c.edge)
                }
                if hit.clicked() {
                    self.action(act)
                }
                if !text && hit.secondary_clicked() {
                    let mut items = Vec::new();
                    if table == "effects" {
                        if let Some(sc) = self.e.active().filter(|sc| !sc.is_set) {
                            let t = self.e.focus.time;
                            if let Some(row) = self
                                .e
                                .current()
                                .and_then(|l| {
                                    if l.effect() {
                                        sc.layer(sc.effect_owner(l, t))
                                    } else {
                                        Some(l)
                                    }
                                })
                                .filter(|l| l.kind != "output" && l.receives_fx() && !l.locked)
                            {
                                items.push(
                                    Entry::new(
                                        Icon::Sparkles,
                                        &row.name,
                                        Action::TargetFx(row.id.clone(), id.into()),
                                    )
                                    .info("Apply", "Selected target"),
                                );
                            }
                            if let Some(out) = sc.output().filter(|r| !r.locked) {
                                items.push(
                                    Entry::new(
                                        Icon::Layers,
                                        "Scene Output",
                                        Action::TargetFx(out.id.clone(), id.into()),
                                    )
                                    .info("Apply", "All layers in this Scene"),
                                );
                            }
                        }
                    } else if table == "transitions" {
                        items.push(Entry::new(
                            Icon::Transition,
                            "Apply transition",
                            Action::AddTransition(id.into()),
                        ));
                    } else if table == "motion" {
                        items.push(Entry::new(
                            Icon::Key,
                            "Apply motion",
                            Action::SetMotion(id.into()),
                        ));
                    }
                    let group = category(item);
                    if !group.is_empty() {
                        items.push(
                            Entry::new(Icon::Filter, "More like this", Action::Category(group.clone()))
                                .info("Filter", group),
                        );
                    }
                    if !items.is_empty() {
                        self.show_menu(name, hit.interact_pointer_pos().unwrap_or(card.center()), items);
                    }
                } else if text && hit.secondary_clicked() {
                    let mut choices = Vec::new();
                    let count = self.e.active().map_or(0, |sc| {
                        self.e
                            .focus
                            .selected
                            .iter()
                            .filter(|key| sc.layer(key).is_some_and(|l| l.kind == "text"))
                            .count()
                    });
                    if count > 0 {
                        choices.push(
                            Entry::new(Icon::Check, "Apply to selection", Action::SetStyle(id.into()))
                                .info("Text", format!("{count} selected")),
                        );
                    }
                    choices.push(
                        Entry::new(Icon::Plus, "Add as new text", Action::NewStyledText(id.into()))
                            .info("Text", "Start at the playhead"),
                    );
                    if lib.entry("styles", id).is_none() {
                        choices.push(
                            Entry::new(Icon::Edit, "Rename…", Action::StyleName(id.into(), true))
                                .info("Saved", "In this project"),
                        );
                        choices.push(
                            Entry::new(Icon::Trash, "Remove style…", Action::StyleName(id.into(), false))
                                .info("Saved", "Keep existing text"),
                        );
                    }
                    self.show_menu(name, hit.interact_pointer_pos().unwrap_or(card.center()), choices);
                }
                let desc = if !s(item, "description").is_empty() {
                    s(item, "description")
                } else {
                    s(item, "about")
                };
                hit.on_hover_text(if desc.is_empty() {
                    name.to_owned()
                } else {
                    format!("{name}\n{desc}")
                });
            }
        }
    }
}
