// SPDX-License-Identifier: MPL-2.0
//! Visible rows only. Drawing a card does not mutate the selection.
use super::*;
impl Card<'_> {
    pub(super) fn draw(&self, app: &mut App, ui: &mut Ui, list: &Listing<'_>, depth: usize) {
        let (slot, res) = ShelfRow::allocate(ui, depth);
        let row = slot.item;
        if !ui.is_rect_visible(row) {
            return;
        }
        let (id, name) = (self.id, self.name);
        let (sources, doc) = (list.sources, list.doc);
        let c = app.kit.colors;
        let p = ui.painter();
        let selected = app.browser.tree.selected(id);
        let here = if sources {
            id == app.e.focus.source
        } else {
            app.browser.selected == id
        };
        let active = selected || here && app.browser.tree.selection.is_empty();
        slot.paint(p, c, active, here || selected, res.hovered());
        let has_more = res.hovered() || sources;
        let body_width = row.width() - if has_more { 33. } else { 0. };
        let title_x = if sources && body_width >= 180. { 59. } else { 44. };

        self.thumbnail(
            app,
            p,
            list,
            &CardArt {
                row,
                title_x,
                here,
                active,
            },
        );
        let note = &self.note;
        let w = (body_width - title_x - 4.).max(1.);
        label(
            p,
            area(row, title_x, 0., w, 28.),
            &ellipsis(p, name, 14., w),
            14.,
            if active { c.teal } else { c.ink },
        );
        label(
            p,
            area(row, title_x, 19., w, 28.),
            &ellipsis(p, note, 12., w),
            12.,
            if sources && list.links.get(id).is_some_and(|n| *n > 1) {
                c.violet
            } else {
                c.secondary
            },
        );
        res.dnd_set_drag_payload(DropItem {
            action: self.action.clone(),
            name: name.into(),
        });
        let mut menu = res.secondary_clicked();
        if has_more {
            let sub = slot.more;
            app.kit.icon(p, sub.center(), Icon::More, 17., c.ink);
            if res.clicked() && res.interact_pointer_pos().is_some_and(|pt| sub.contains(pt)) {
                menu = true;
            }
        }

        if menu {
            self.show_menu(app, list, res.interact_pointer_pos().unwrap_or(row.center()));
        } else if sources && res.clicked() && ui.input(|i| !i.modifiers.command && !i.modifiers.shift) {
            // A drop must never also open the source. Shortcut modifiers
            // select library rows without changing the current workspace.
            if !res.double_clicked() {
                app.fields.asset = None;
                app.browser.tree.choose(id, &list.visible, egui::Modifiers::NONE);
                app.browser.selected.clear();
                if here && (app.browser.tab == Tab::Sets || doc.scene_placements(id).is_empty()) {
                    app.scene_path_menu(res.interact_pointer_pos().unwrap_or(row.center()));
                } else {
                    app.action(Action::BrowseSource(id.into()));
                }
            }
        } else if !sources && res.double_clicked() && ui.input(|i| !i.modifiers.command && !i.modifiers.shift)
        {
            if let Some(asset) = doc.asset(id) {
                let offer = Placement::for_editor(asset, &app.e);
                if offer.enabled {
                    app.fields.asset = None;
                    app.action(offer.primary.action);
                }
            }
        } else if res.clicked() {
            app.browser
                .tree
                .choose(id, &list.visible, ui.input(|i| i.modifiers));
            app.browser.selected = if app.browser.tree.selected(id) {
                id.to_string()
            } else {
                String::new()
            };
            if !sources {
                app.fields.project = None;
                app.fields.asset = (!app.browser.selected.is_empty()).then(|| {
                    (
                        app.e.focus.source.clone(),
                        app.e.focus.primary().to_owned(),
                        id.to_owned(),
                    )
                });
            }
        }
        let how = if matches!(&self.action, Action::Asset(_, AssetAction::Material)) {
            "Click to edit · Double-click to assign"
        } else if sources {
            "Click to open"
        } else {
            "Double-click to add"
        };
        res.on_hover_text(format!(
            "{name}\n{how} · Drag to place · Ctrl or Shift to select several"
        ));
    }
    fn thumbnail(&self, app: &mut App, p: &Painter, list: &Listing<'_>, art: &CardArt) {
        let CardArt {
            row,
            title_x,
            here,
            active,
        } = *art;
        let (doc, sources) = (list.doc, list.sources);
        let (i, id) = (self.index, self.id);
        let c = app.kit.colors;
        let thumb = if sources {
            area(row, 5., 5., title_x - 10., 35.)
        } else {
            area(row, 2., 3., 39., 39.)
        };
        if here
            && sources
            && let Some(sc) = doc.sources.get(i)
        {
            let progress = (app.e.focus.time + 1) as f32 / sc.ticks.max(1) as f32;
            fill(
                p,
                area(
                    row,
                    0.,
                    row.height() - 2.,
                    row.width() * progress.clamp(0., 1.),
                    2.,
                ),
                c.teal,
            );
        }
        let live = if here && sources {
            let set = app.browser.tab == Tab::Sets;
            let rendered = if app.e.focus.workspace == Workspace::World && !set {
                app.shot.as_ref()
            } else {
                Some(&app.preview)
            };
            rendered.and_then(|frame| frame.scene_card(&app.e, set))
        } else {
            None
        };
        let tex = live.or_else(|| {
            let tile = if sources {
                let source = doc.sources.get(i)?;
                if source.layers.iter().all(|l| l.kind == "output") {
                    return None;
                }
                app.tiles
                    .fetch(format!("{}-{}-{}", doc.id, id, app.e.revision), || {
                        Input::Scene(doc.clone(), app.e.root.clone(), id.into())
                    })
            } else {
                app.tiles.media(&app.e, id, 0)
            }?;
            Some((tile.id(), tile.aspect_ratio()))
        });

        self.draw_thumbnail(app, p, thumb, active, sources, tex);
    }
    fn draw_thumbnail(
        &self,
        app: &App,
        p: &Painter,
        thumb: Rect,
        active: bool,
        sources: bool,
        tex: Option<(egui::TextureId, f32)>,
    ) {
        let thumbnail = self.thumbnail;
        let c = app.kit.colors;
        if let Some((texture, aspect)) = tex {
            let dst = fit_inside(thumb, aspect);
            if matches!(thumbnail, Thumbnail::Image) {
                let board = p.with_clip_rect(dst.intersect(p.clip_rect()));
                fill(&board, dst, rgb(0x666975));
                for y in 0..7 {
                    for x in 0..7 {
                        if (x + y) % 2 == 0 {
                            fill(
                                &board,
                                area(dst, x as f32 * 6., y as f32 * 6., 6., 6.),
                                rgb(0x93969a),
                            );
                        }
                    }
                }
            }
            if matches!(thumbnail, Thumbnail::Typeface) {
                let dst = fit_inside(thumb.shrink(5.), aspect);
                p.image(
                    texture,
                    dst,
                    rect(0., 0., 1., 1.),
                    if active { c.teal } else { c.secondary },
                );
            } else {
                picture(p, dst, texture);
            }
            return;
        }
        let ink = if active { c.teal } else { c.secondary };
        match thumbnail {
            Thumbnail::Typeface => center(p, thumb, "Aa", 17., c.secondary),
            Thumbnail::Audio => {
                for (index, h) in [8., 18., 12., 16., 6.].into_iter().enumerate() {
                    fill(
                        p,
                        Rect::from_center_size(
                            thumb.center() + vec2(index as f32 * 4. - 8., 0.),
                            vec2(1.7, h),
                        ),
                        ink,
                    );
                }
            }
            Thumbnail::Extension => app.kit.icon(
                p,
                thumb.center(),
                Icon::Script,
                20.,
                if active { c.teal } else { c.violet },
            ),
            Thumbnail::Image => app.kit.icon(p, thumb.center(), Icon::Picture, 20., ink),
            Thumbnail::Symbol(icon) => {
                app.kit
                    .icon(p, thumb.center(), icon, if sources { 18. } else { 20. }, ink)
            }
        }
    }
}
struct CardArt {
    row: Rect,
    title_x: f32,
    here: bool,
    active: bool,
}
