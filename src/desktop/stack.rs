// SPDX-License-Identifier: MPL-2.0
//! Hierarchy gestures are shared by the Object tree and timeline row headers.
//! The project model owns stack order, folder membership and effect routing.
use super::library::DropItem;
use super::*;

#[derive(Default)]
pub(super) struct Browser {
    pub search: bool,
    filter: usize,
    closed: HashSet<String>,
    selected: String,
}
impl Browser {
    pub(super) fn open(&mut self, id: &str) {
        self.closed.remove(id);
    }
}
#[derive(Clone)]
struct DragGroup {
    members: Vec<String>,
    folder: bool,
}

impl App {
    pub(super) fn stack_drag(
        &mut self,
        ui: &Ui,
        res: &Response,
        r: Rect,
        target: &str,
        folder: bool,
        tree: bool,
    ) {
        if res.dnd_hover_payload::<DropItem>().is_some() {
            if !folder {
                border(ui.painter(), r, self.kit.colors.teal);
                if ui.input(|i| i.pointer.any_released()) {
                    self.accept_drop(ui.ctx(), Some(target), None);
                }
            }
            return;
        }
        if !folder
            && self
                .e
                .active()
                .and_then(|sc| sc.layer(target))
                .is_none_or(|l| l.effect() || l.kind == "output")
        {
            return;
        }
        if res.drag_started() {
            let members = if folder {
                vec![target.to_owned()]
            } else {
                self.e.focus.selected.clone()
            };
            if !members.is_empty() {
                res.dnd_set_drag_payload(DragGroup { members, folder })
            }
        }
        let Some(drag) = res.dnd_hover_payload::<DragGroup>() else {
            return;
        };
        if drag.members.iter().any(|k| k == target) {
            return;
        }
        let Some(at) = ui.input(|i| i.pointer.hover_pos()) else {
            return;
        };
        if drag.folder
            && self.e.active().is_some_and(|sc| {
                sc.folders
                    .iter()
                    .any(|g| drag.members.contains(&g.id) && g.members.iter().any(|m| m == target))
            })
        {
            return;
        }
        let inside = !drag.folder && (folder || tree) && at.y >= r.top() + 7. && at.y < r.bottom() - 7.;
        let after = at.y >= r.center().y;
        if inside {
            fill(ui.painter(), r, self.kit.colors.teal.gamma_multiply(0.16));
            border(ui.painter(), r, self.kit.colors.teal);
        } else {
            hline(
                ui.painter(),
                r,
                if after { r.bottom() - 1. } else { r.top() },
                self.kit.colors.teal,
            );
        }
        if let Some(pack) = res.dnd_release_payload::<DragGroup>() {
            let mut opened = None;
            let result = self.e.edit(
                if inside { "Group layers" } else { "Arrange layers" },
                |p, f, _| {
                    let sc = p.source_mut(&f.source)?;
                    if inside {
                        opened = Some(sc.stack_with(&pack.members, target)?);
                    } else {
                        sc.move_rows(&pack.members, target, after)?;
                    }
                    Ok(())
                },
            );
            if result.is_ok()
                && let Some(id) = opened
            {
                self.browser.layers.closed.remove(&id);
                self.tracks.expanded.insert(id);
            }
            self.finish(result);
        }
    }
    pub(super) fn layer_folder_menu(&mut self, at: Pos2, g: &Folder) {
        self.e.focus.select(g.members.clone());
        self.show_menu(
            &g.name,
            at,
            vec![
                Entry::new(Icon::Edit, "Rename folder…", Action::RenameGroup(g.id.clone())),
                Entry::new(Icon::Locked, "Lock or unlock layers", Action::Lock),
                Entry::new(Icon::Open, "Ungroup", Action::Ungroup),
            ],
        );
    }
    pub(super) fn tree_header(&mut self, ui: &Ui, top: Rect, filter: Rect) {
        let w = top.width();
        let f = if w < 212. { 57. } else { 76. };
        if self
            .kit
            .button(
                ui,
                area(top, 0., 0., (w - 68. - f).min(55.), 27.),
                Button::new("tree-add", "Add")
                    .icon(Icon::Plus)
                    .hint("Add an object")
                    .flat(),
            )
            .clicked()
        {
            self.show_menu("Add", top.left_bottom(), self.list(Heading::Add));
        }
        if self
            .kit
            .button(
                ui,
                area(top, (w - 64. - f).min(58.), 0., 30., 27.),
                Button::icon_only("tree-folder", Icon::FolderPlus, keyboard::tip(&Action::Group)),
            )
            .clicked()
        {
            self.action(Action::Group)
        }
        if self
            .kit
            .button(
                ui,
                area(top, w - 33. - f, 0., 30., 27.),
                Button::icon_only("tree-search", Icon::Search, "Find objects")
                    .selected(self.browser.layers.search),
            )
            .clicked()
        {
            self.browser.layers.search = !self.browser.layers.search;
            self.browser.query.clear();
        }
        let movable = self
            .e
            .current()
            .is_some_and(|l| l.kind != "output" && !l.effect());
        if !movable {
            if self
                .kit
                .button(
                    ui,
                    area(top, w - f, 0., f, 27.),
                    Button::new("tree-menu", "Scene")
                        .icon(Icon::More)
                        .hint("Scene actions")
                        .flat(),
                )
                .clicked()
            {
                self.show_menu(
                    "Scene",
                    top.left_bottom(),
                    vec![
                        Entry::new(Icon::Sliders, "Scene settings…", Action::SceneSettings),
                        Entry::new(Icon::Layers, "Scenes", Action::Browse(Tab::Scenes)),
                        Entry::new(Icon::World, "Sets", Action::Browse(Tab::Sets)),
                    ],
                );
            }
        } else if self
            .kit
            .button(
                ui,
                area(top, w - f, 0., f, 27.),
                Button::new("tree-move", "Move")
                    .icon(Icon::Enter)
                    .hint("Move selected layers to a folder")
                    .flat(),
            )
            .clicked()
        {
            let mut entries = vec![
                Entry::new(Icon::FolderPlus, "New folder…", Action::Group),
                Entry::new(Icon::Layers, "Scene root", Action::Ungroup),
            ];
            if let Some(sc) = self.e.active() {
                for g in &sc.folders {
                    entries.push(Entry::new(Icon::Open, &g.name, Action::MoveToGroup(g.id.clone())));
                }
            }
            self.show_menu("Move to", top.left_bottom(), entries);
        }
        let unit = filter.width() / 4.;
        for (i, name) in ["All", "3D", "2D", "Audio"].into_iter().enumerate() {
            let r = area(filter, i as f32 * unit, 0., unit - 1., 25.);
            let res = click(ui, r, ("object filter", i)).on_hover_cursor(CursorIcon::PointingHand);
            let c = self.kit.colors;
            let active = self.browser.layers.filter == i;
            if res.hovered() {
                fill(ui.painter(), r, c.hover)
            }
            if active {
                fill(
                    ui.painter(),
                    area(r, 0., r.height() - 2., r.width() - 1., 2.),
                    c.edge,
                )
            }
            center(
                ui.painter(),
                r,
                name,
                13.,
                if active { c.teal } else { c.secondary },
            );
            if res.clicked() {
                self.browser.layers.filter = i
            }
        }
    }
    pub(super) fn object_tree(&mut self, ui: &mut Ui, q: &str) {
        let doc = self.e.project.clone();
        let Some(sc) = doc.source(&self.e.focus.source) else {
            return;
        };
        let mode = self.browser.layers.filter;
        let shown = |l: &Layer| {
            if l.effect() || l.kind == "output" {
                return false;
            }
            match mode {
                1 => l.world(),
                2 => l.canvas(),
                3 => l.audio() || l.kind == "audio",
                _ => true,
            }
        };
        let query = |l: &Layer| {
            shown(l)
                && (q.is_empty()
                    || l.name.to_lowercase().contains(q)
                    || l.caption().to_lowercase().contains(q))
        };
        let current = self.e.focus.primary().to_owned();
        if current != self.browser.layers.selected {
            if let Some(g) = sc.folders.iter().find(|g| g.members.contains(&current)) {
                self.browser.layers.closed.remove(&g.id);
            }
            self.browser.layers.selected = current;
        }
        let mut seen = HashSet::new();
        let mut found = false;
        for l in &sc.layers {
            if !shown(l) {
                continue;
            }
            if let Some(g) = sc.folders.iter().find(|g| g.members.contains(&l.id)) {
                if !seen.insert(&g.id) {
                    continue;
                }
                let all = g.name.to_lowercase().contains(q);
                let members = g
                    .members
                    .iter()
                    .filter_map(|k| sc.layer(k))
                    .filter(|m| query(m) || all && shown(m))
                    .collect::<Vec<_>>();
                if members.is_empty() {
                    continue;
                }
                let open = !self.browser.layers.closed.contains(&g.id) || !q.is_empty();
                self.tree_folder(ui, g, open, &members);
                if open {
                    for child in &members {
                        self.tree_row(ui, sc, child, true);
                    }
                }
            } else if query(l) {
                self.tree_row(ui, sc, l, false)
            } else {
                continue;
            }
            found = true;
        }
        if !found {
            ui.add_space(10.);
            ui.colored_label(
                self.kit.colors.secondary,
                if q.is_empty() && mode == 0 {
                    "Add an object to get started"
                } else {
                    "No matching objects"
                },
            );
        }
        let (r, res) = ui.allocate_exact_size(
            vec2(
                (ui.available_width() - 5.).max(5.),
                ui.available_height().clamp(28., 1800.),
            ),
            Sense::click(),
        );
        if res.dnd_hover_payload::<DragGroup>().is_some() {
            hline(ui.painter(), r, r.top(), self.kit.colors.teal);
            if let Some(d) = res.dnd_release_payload::<DragGroup>() {
                let result = self.e.edit("Move to bottom", |p, f, _| {
                    let sc = p.source_mut(&f.source)?;
                    let ids = if d.folder {
                        sc.folders
                            .iter()
                            .find(|g| d.members.contains(&g.id))
                            .context("Missing folder")?
                            .members
                            .clone()
                    } else {
                        d.members.clone()
                    };
                    if !d.folder {
                        sc.ungroup(&ids);
                    }
                    sc.reorder(&ids, None)
                });
                self.finish(result);
            }
        }
        if res.secondary_clicked() {
            self.empty_menu(res.interact_pointer_pos().unwrap_or(r.left_top()))
        } else if res.clicked() {
            self.e.focus.select(vec![])
        }
    }
    fn tree_folder(&mut self, ui: &mut Ui, g: &Folder, open: bool, members: &[&Layer]) {
        let (r, res) = ui.allocate_exact_size(
            vec2((ui.available_width() - 5.).max(5.), 26.),
            Sense::click_and_drag(),
        );
        if !ui.is_rect_visible(r) {
            return;
        }
        let p = ui.painter();
        let c = self.kit.colors;
        if res.hovered() {
            fill(p, r, c.hover)
        }
        self.kit.icon(
            p,
            area(r, 1., 0., 15., 26.).center(),
            if open { Icon::Down } else { Icon::Right },
            13.,
            c.secondary,
        );
        self.kit
            .icon(p, area(r, 17., 0., 17., 26.).center(), Icon::Open, 16., c.amber);
        let count = members.iter().filter(|m| m.visible(self.e.focus.time)).count();
        let title = area(r, 38., 0., r.width() - 94., 26.);
        label(p, title, &ellipsis(p, &g.name, 12.5, title.width()), 12.5, c.ink);
        right(
            p,
            r.shrink2(vec2(5., 0.)),
            &format!("{} / {}", count, members.len()),
            11.,
            if count == 0 { c.secondary } else { c.teal },
        );
        if res.clicked() && !self.browser.layers.closed.remove(&g.id) {
            self.browser.layers.closed.insert(g.id.clone());
        }
        if res.secondary_clicked() {
            self.layer_folder_menu(res.interact_pointer_pos().unwrap_or(r.left_bottom()), g);
        }
        self.stack_drag(ui, &res, r, &g.id, true, true);
        res.on_hover_text(&g.name);
    }
    fn tree_row(&mut self, ui: &mut Ui, sc: &Source, l: &Layer, in_group: bool) {
        let (r, _) = ui.allocate_exact_size(vec2((ui.available_width() - 5.).max(5.), 26.), Sense::hover());
        if ui.is_rect_visible(r) {
            self.tree_row_at(ui, sc, l, in_group, r);
        }
    }
    pub(super) fn tree_row_at(&mut self, ui: &Ui, sc: &Source, l: &Layer, in_group: bool, r: Rect) {
        let p = ui.painter();
        let c = self.kit.colors;
        let t = self.e.focus.time;
        let selected = self.e.focus.selected.contains(&l.id);
        let x = if in_group { 34. } else { 17. };
        let output = l.kind == "output";
        let lock = !output && (l.locked || ui.rect_contains_pointer(r));
        let visible = l.visible(t);
        let edge = if lock { 62. } else { 48. };
        let res = region(
            ui,
            area(r, 0., 0., r.width() - edge, 26.),
            ("object tree", &l.id),
            Sense::click_and_drag(),
        );
        if res.hovered() || selected || output {
            fill(
                p,
                r,
                if selected {
                    c.active
                } else if output {
                    c.bar
                } else {
                    c.hover
                },
            )
        }
        if in_group {
            vline(p, r, r.left() + 8., c.line)
        }
        if selected {
            fill(p, area(r, 0., 0., 2., 26.), c.edge)
        }
        let ink = if selected {
            c.teal
        } else if visible || output {
            c.ink
        } else {
            c.secondary
        };
        let mark = area(r, x, 0., 16., 26.).center();
        let color = if output {
            c.teal
        } else if visible {
            c.by_layer(l)
        } else {
            c.line
        };
        layer_glyph(&self.kit, p, mark, l, color);
        if !lock && l.props.values().any(|v| !v.track.keys.is_empty()) {
            draw_diamond(p, pos2(r.right() - 46., r.center().y), 3.5, color, true)
        }
        let title = area(r, x + 23., 0., r.width() - edge - x - 24., 26.);
        label(p, title, &ellipsis(p, &l.name, 13., title.width()), 13., ink);
        if res.double_clicked() {
            self.e.focus.select(vec![l.id.clone()]);
            match l.kind.as_str() {
                "scene" | "set" => self.action(Action::Enter),
                "text" => self.action(Action::ChangeText),
                _ if l.world() => self.frame_selection(),
                _ => {}
            }
        } else if res.clicked() || res.drag_started() && !selected {
            let mods = ui.input(|i| i.modifiers);
            self.e.focus.click(&l.id, mods.command, mods.shift, sc);
        } else if res.secondary_clicked() {
            if !selected {
                self.e.focus.select(vec![l.id.clone()]);
            }
            self.object_menu(res.interact_pointer_pos().unwrap_or(r.center()));
        }
        self.stack_drag(ui, &res, r, &l.id, false, true);
        res.on_hover_text(&l.name);
        if lock {
            let hit = area(r, r.width() - edge, 1., 22., 24.);
            if self
                .kit
                .button(
                    ui,
                    hit,
                    Button::icon_only(
                        ("tree-lock", &l.id),
                        if l.locked { Icon::Locked } else { Icon::Unlocked },
                        if l.locked { "Unlock" } else { "Lock" },
                    ),
                )
                .clicked()
            {
                if !selected {
                    self.e.focus.select(vec![l.id.clone()]);
                }
                self.action(Action::Lock)
            }
        }
        let tail = area(r, r.width() - 38., 3., 35., 20.);
        let can = l.prop(l.visibility()).is_some();
        let enabled = l.v(l.visibility(), t, 1.) >= 0.5;
        let outside = t < l.start || t >= l.end();
        let faint = l.v("opacity", t, 1.) <= 0.001;
        let state = if output && enabled {
            "FX"
        } else if !enabled {
            "OFF"
        } else if outside || faint {
            "ON!"
        } else {
            "ON"
        };
        let hint = if output {
            "Scene effects"
        } else if outside {
            "Outside this clip · Go to the nearest frame"
        } else if faint {
            "Enabled with zero opacity"
        } else {
            "Toggle visibility"
        };
        let hit = click(ui, tail, ("tree visibility", &l.id)).on_hover_text(hint);
        fill(
            p,
            tail,
            if hit.hovered() {
                c.hover
            } else if enabled && can {
                c.active
            } else {
                c.panel
            },
        );
        center(
            p,
            tail,
            state,
            11.,
            if !enabled {
                c.secondary
            } else if outside || faint {
                c.amber
            } else if can {
                c.teal
            } else {
                c.ink
            },
        );
        if hit.clicked() {
            if outside {
                self.e.focus.select(vec![l.id.clone()]);
                self.e.seek(if t < l.start {
                    l.start
                } else {
                    l.end().saturating_sub(1)
                });
            } else if can {
                self.action(Action::SetNumber(
                    l.id.clone(),
                    l.visibility().into(),
                    if enabled { 0. } else { 1. },
                ));
            } else if output {
                self.e.focus.select(vec![l.id.clone()]);
                self.action(Action::Effects)
            }
        }
    }
}
