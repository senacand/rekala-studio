// SPDX-License-Identifier: MPL-2.0
//! Folders change library membership only. Media paths, placement order,
//! Set instances and the timeline are independent of the browser tree.
use super::*;
use rekala_studio::folders::{Collection, Request};
use std::collections::BTreeMap;

#[derive(Clone, PartialEq)]
pub(in crate::desktop) enum Edit {
    Search,
    Fold(bool),
    Export(Vec<String>),
    AskRemove(String),
    AskRemoveSource(String),
    New { parent: String, members: Vec<String> },
    Rename(String),
    RenameItem(String),
    Remove(String),
    DuplicateSource(String),
    RemoveSource(String),
    PickParent(String, Vec<String>),
    Reparent(String, Vec<String>, String),
}
impl Edit {
    pub fn action(self) -> Action {
        Action::Organize(Box::new(self))
    }
    fn entry(self, icon: Icon, name: &str) -> Entry {
        Entry::new(icon, name, self.action())
    }
}

#[derive(Default)]
pub(in crate::desktop) struct Tree {
    pub(in crate::desktop) closed: HashSet<String>,
    anchor: String,
    pub(super) selection: BTreeSet<String>,
    pub(super) scroll_home: bool,
    area: &'static str,
}
pub(super) enum Row {
    Item(usize, usize),
    Group(usize, usize),
}
pub(super) fn layout(items: &[(usize, &str)], groups: &[Collection], closed: &HashSet<String>) -> Vec<Row> {
    if groups.is_empty() {
        return items.iter().map(|(i, _)| Row::Item(*i, 0)).collect();
    }
    let by_id = items.iter().map(|(i, k)| (*k, *i)).collect::<HashMap<_, _>>();
    let mut branches = BTreeMap::<&str, Vec<usize>>::new();
    for (i, group) in groups.iter().enumerate() {
        branches.entry(&group.parent).or_default().push(i);
    }
    // Walk iteratively. An invalid cycle in a hand-edited file must never
    // cause recursive rendering or hide its members entirely.
    let mut stack = Vec::new();
    let mut result = Vec::new();
    let mut seen = HashSet::new();
    let mut filed = HashSet::new();
    if let Some(top) = branches.get("") {
        stack.extend(top.iter().rev().map(|i| (*i, 0usize, true)));
    }
    while let Some((i, depth, show)) = stack.pop() {
        if !seen.insert(i) {
            continue;
        }
        let group = &groups[i];
        if show {
            result.push(Row::Group(i, depth));
        }
        let inside = show && !closed.contains(&group.id);
        for item in &group.members {
            if let Some(j) = by_id.get(item.as_str())
                && filed.insert(*j)
                && inside
            {
                result.push(Row::Item(*j, depth + 1));
            }
        }
        if let Some(kids) = branches.get(group.id.as_str()) {
            stack.extend(kids.iter().rev().map(|j| (*j, depth + 1, inside)));
        }
    }
    result.extend(
        items
            .iter()
            .filter(|(i, _)| !filed.contains(i))
            .map(|(i, _)| Row::Item(*i, 0)),
    );
    result
}
impl Tree {
    pub fn reset(&mut self, area: &'static str) {
        if self.area != area {
            self.anchor.clear();
            self.selection.clear();
            self.area = area;
        }
    }
    pub fn selected(&self, id: &str) -> bool {
        self.selection.contains(id)
    }
    pub fn members(&self, id: &str) -> Vec<String> {
        if self.selected(id) {
            self.selection.iter().cloned().collect()
        } else {
            vec![id.to_owned()]
        }
    }
    pub fn choose(&mut self, id: &str, visible: &[&str], mods: egui::Modifiers) {
        if !mods.command && (!mods.shift || self.anchor.is_empty()) {
            self.selection.clear();
        }
        if mods.shift
            && let (Some(i), Some(j)) = (
                visible.iter().position(|k| **k == self.anchor),
                visible.iter().position(|k| *k == id),
            )
        {
            if !mods.command {
                self.selection.clear();
            }
            self.selection
                .extend(visible[i.min(j)..=i.max(j)].iter().map(|k| k.to_string()));
        } else {
            if !mods.command || !self.selection.remove(id) {
                self.selection.insert(id.into());
            }
            self.anchor = id.into();
        }
    }
}

fn folder_path<'a>(mut id: &'a str, groups: &'a [Collection]) -> impl Iterator<Item = &'a str> {
    let mut remaining = groups.len();
    std::iter::from_fn(move || {
        if remaining == 0 || id.is_empty() {
            return None;
        }
        remaining -= 1;
        let here = id;
        id = &groups.iter().find(|f| f.id == here)?.parent;
        Some(here)
    })
}
fn can_move(id: &str, members: &[String], dest: &str, groups: &[Collection]) -> bool {
    if id.is_empty() {
        members.iter().any(|k| {
            groups
                .iter()
                .find(|g| g.members.contains(k))
                .map_or("", |g| g.id.as_str())
                != dest
        })
    } else {
        groups.iter().any(|g| g.id == id && g.parent != dest) && !folder_path(dest, groups).any(|k| k == id)
    }
}
fn move_targets(id: String, members: Vec<String>, groups: &[Collection], area: &str) -> Vec<Entry> {
    let mut choices = Vec::new();
    let mut offer = |dest: &str, name: &str| {
        if can_move(&id, &members, dest, groups) {
            choices.push(
                Edit::Reparent(id.clone(), members.clone(), dest.to_owned())
                    .entry(Icon::Open, name)
                    .info("Move", "Move here"),
            );
        }
    };
    offer(
        "",
        match area {
            "scenes" => "Scenes   ·   Top level",
            "sets" => "Sets   ·   Top level",
            _ => "Assets   ·   Top level",
        },
    );
    let mut sorted: Vec<_> = groups.iter().map(|g| (&g.id, label_path(g, groups))).collect();
    sorted.sort_by_cached_key(|(_, label)| label.to_lowercase());
    for (dest, name) in sorted {
        offer(dest, &name);
    }
    if id.is_empty() {
        choices.push(
            Edit::New {
                parent: String::new(),
                members,
            }
            .entry(Icon::FolderPlus, "New folder…")
            .info("Create", "At the top level"),
        );
    }
    choices
}
pub(super) fn selection_actions(rows: &mut Vec<Entry>, id: &str, chosen: &[String], groups: &[Collection]) {
    if !groups.is_empty() {
        rows.push(
            Edit::PickParent(String::new(), chosen.to_vec())
                .entry(Icon::Open, "Move to…")
                .info("Organize", "Choose a folder or move to the top level"),
        );
    }
    let parent = groups
        .iter()
        .find(|g| g.members.iter().any(|k| k == id))
        .map(|g| g.id.clone())
        .unwrap_or_default();
    rows.push(
        Edit::New {
            parent,
            members: chosen.to_vec(),
        }
        .entry(Icon::FolderPlus, "New folder with selection…")
        .info("Organize", format!("{} selected", chosen.len())),
    );
}
impl App {
    pub(super) fn blank_library_menu(&mut self, ui: &mut Ui, has_groups: bool) {
        if !matches!(self.browser.tab, Tab::Assets | Tab::Scenes | Tab::Sets) {
            return;
        }
        let y = ui.next_widget_position().y;
        let mut empty = ui.clip_rect();
        empty.min.y = empty.min.y.max(y);
        if !empty.is_positive() {
            return;
        }
        let hit = ui.interact(empty, ui.scope_id().with("blank library"), Sense::click());
        if hit.clicked() {
            self.browser.tree.selection.clear();
            self.browser.tree.anchor.clear();
            self.fields.asset = None;
            self.browser.selected.clear();
        }
        if !hit.secondary_clicked() {
            return;
        }
        let mut rows = match self.browser.tab {
            Tab::Scenes => vec![
                Entry::new(Icon::NewScene, "New scene…", Action::NewSource(false))
                    .info("Scene", "Choose a canvas"),
                Entry::new(Icon::Import, "Import scenes…", Action::ImportComposition)
                    .info("Scene", "Load an editable scene file"),
            ],
            Tab::Sets => vec![
                Entry::new(Icon::World, "New Set…", Action::NewSource(true))
                    .info("Set", "Create a reusable 3D environment"),
            ],
            _ => vec![Entry::new(Icon::Import, "Import…", Action::Import).info("Media", "Import assets")],
        };
        rows.push(
            Edit::New {
                parent: String::new(),
                members: vec![],
            }
            .entry(Icon::FolderPlus, "New folder…")
            .info("Organize", "At the top level"),
        );
        rows.push(
            Entry::new(Icon::Search, "Find…", Edit::Search.action()).info("Find", "Search this library"),
        );
        if has_groups {
            rows.push(
                Edit::Fold(true)
                    .entry(Icon::Right, "Collapse all folders")
                    .info("View", "Show top-level items"),
            );
            rows.push(
                Edit::Fold(false)
                    .entry(Icon::Down, "Expand all folders")
                    .info("View", "Show every folder"),
            );
        }
        self.show_menu(
            match self.browser.tab {
                Tab::Scenes => "Scenes",
                Tab::Sets => "Sets",
                _ => "Assets",
            },
            hit.interact_pointer_pos().unwrap_or(empty.center()),
            rows,
        )
    }
}
fn label_path(g: &Collection, groups: &[Collection]) -> String {
    let mut path = vec![g.name.as_str()];
    let mut parent = g.parent.as_str();
    while !parent.is_empty() && path.len() < 65 {
        let Some(owner) = groups.iter().find(|x| x.id == parent) else {
            break;
        };
        path.push(&owner.name);
        parent = &owner.parent;
    }
    path.reverse();
    path.join("  ›  ")
}
#[derive(Clone)]
struct DragFolder(String);
impl App {
    pub(in crate::desktop) fn lib_action(&mut self, op: Edit) -> Result<()> {
        let area = self.browser.tab.id();
        let groups = self.e.project.collections(area);
        match op {
            Edit::Search => self.browser.request_search = true,
            Edit::Export(ids) => self.show_package_selection(None, &ids)?,
            Edit::Fold(shut) => {
                for g in groups {
                    if shut {
                        self.browser.tree.closed.insert(g.id);
                    } else {
                        self.browser.tree.closed.remove(&g.id);
                    }
                }
                self.browser.query.clear();
                self.browser.tree.scroll_home = true;
            }
            Edit::AskRemove(id) => {
                let name = groups
                    .iter()
                    .find(|g| g.id == id)
                    .context("Folder no longer exists")?
                    .name
                    .clone();
                self.dialogs.push(Dialog::RemoveLibrary(area, id, name, true));
            }
            Edit::AskRemoveSource(id) => {
                let name = self
                    .e
                    .project
                    .source(&id)
                    .context("Source no longer exists")?
                    .name
                    .clone();
                self.dialogs.push(Dialog::RemoveLibrary(area, id, name, false));
            }
            Edit::New { parent, members } => self.dialogs.push(Dialog::Name(
                Naming::LibraryNew(area, parent, members),
                "New folder".into(),
            )),
            Edit::Rename(id) => {
                let g = groups.iter().find(|x| x.id == id).context("Missing folder")?;
                self.dialogs
                    .push(Dialog::Name(Naming::LibraryFolder(area, id), g.name.clone()));
            }
            Edit::RenameItem(id) => {
                let name = if area == "assets" {
                    self.e.project.asset(&id).map(|v| s(v, "name").to_owned())
                } else {
                    self.e.project.source(&id).map(|v| v.name.clone())
                };
                self.dialogs.push(Dialog::Name(
                    Naming::LibraryItem(area, id),
                    name.context("Item no longer in this library")?,
                ));
            }
            Edit::DuplicateSource(id) => {
                let parent = groups.iter().find(|g| g.members.contains(&id));
                self.browser.selected = self.e.edit("Duplicate source", |p, f, _| {
                    let copy = p.duplicate_source(&id, "")?;
                    if let Some(parent) = parent {
                        p.organize(
                            &f.source,
                            Request {
                                area,
                                action: "add",
                                target: &parent.id,
                                members: std::slice::from_ref(&copy),
                                ..Default::default()
                            },
                        )?;
                    }
                    Ok(copy)
                })?;
                self.browser.tree.selection.clear();
            }
            Edit::RemoveSource(id) => {
                self.e.edit("Remove source", |p, f, _| {
                    p.remove_source(&id)?;
                    p.prune_collections();
                    if f.source == id || f.parents.iter().any(|v| v.source == id) {
                        rekala_studio::composition::open_focus(
                            f,
                            &p.source("main").context("No main Scene")?.id,
                            false,
                        );
                    }
                    Ok(())
                })?;
                self.browser.tree.selection.remove(&id);
                self.browser.selected.clear();
            }
            Edit::Remove(id) => {
                self.e.edit("Dissolve library folder", |p, f, _| {
                    p.organize(
                        &f.source,
                        Request {
                            area,
                            action: "ungroup",
                            target: &id,
                            ..Default::default()
                        },
                    )?;
                    Ok(())
                })?;
                self.browser.tree.closed.remove(&id);
            }
            Edit::PickParent(id, members) => {
                let choices = move_targets(id, members, &groups, area);
                ensure!(!choices.is_empty(), "No other destination folders");
                self.show_menu("Move to…", pos2(18., 110.), choices);
            }
            Edit::Reparent(id, members, dest) => {
                self.e.edit("Move to folder", |p, f, _| {
                    let moving = !id.is_empty();
                    let action = if moving {
                        "move"
                    } else if dest.is_empty() {
                        "root"
                    } else {
                        "add"
                    };
                    p.organize(
                        &f.source,
                        Request {
                            area,
                            action,
                            target: if moving { &id } else { &dest },
                            parent: &dest,
                            members: &members,
                            ..Default::default()
                        },
                    )?;
                    Ok(())
                })?;
                for key in folder_path(&dest, &groups) {
                    self.browser.tree.closed.remove(key);
                }
                self.browser.tree.selection.clear();
                self.browser.tree.anchor.clear();
                if let Some(first) = members.first() {
                    self.browser.selected = first.clone();
                }
                self.browser.query.clear();
            }
        }
        Ok(())
    }
    pub(in crate::desktop) fn library_rename(&mut self, naming: &Naming, name: &str) -> Result<()> {
        let value = name.trim();
        ensure!(valid_name(value), "Enter a valid name");
        self.e.edit("Organize library", |p, f, _| {
            match naming {
                Naming::LibraryNew(area, parent, members) => {
                    p.organize(
                        &f.source,
                        Request {
                            area,
                            action: "create",
                            title: value,
                            parent,
                            members,
                            ..Default::default()
                        },
                    )?;
                }
                Naming::LibraryFolder(area, id) => {
                    p.organize(
                        &f.source,
                        Request {
                            area,
                            action: "rename",
                            target: id,
                            title: value,
                            ..Default::default()
                        },
                    )?;
                }
                Naming::LibraryItem("assets", id) => {
                    let item = p
                        .assets
                        .iter_mut()
                        .find(|a| s(a, "id") == id)
                        .context("Asset not found")?;
                    Arc::make_mut(item)["name"] = value.into();
                }
                Naming::LibraryItem(_, id) => p.source_mut(id)?.name = value.to_owned(),
                _ => bail!("Choose a library item"),
            }
            Ok(())
        })?;
        if let Naming::LibraryNew(area, parent, _) = naming {
            self.browser.tree.selection.clear();
            self.browser.tree.anchor.clear();
            for key in folder_path(parent, &self.e.project.collections(area)) {
                self.browser.tree.closed.remove(key);
            }
        }
        self.browser.query.clear();
        Ok(())
    }
    pub(super) fn drop_folder(&mut self, res: &Response, id: &str) -> bool {
        if !res.contains_pointer() {
            return false;
        }
        let action = if let Some(folder) = res.dnd_hover_payload::<DragFolder>() {
            if folder.0 == id {
                return false;
            }
            Some(Edit::Reparent(folder.0.clone(), vec![], id.into()))
        } else if let Some(file) = res.dnd_hover_payload::<DropItem>() {
            let key = match &file.action {
                Action::PlaceSource(k) if matches!(self.browser.tab, Tab::Scenes | Tab::Sets) => k,
                Action::Asset(k, _) | Action::AddFx(k) | Action::AddTransition(k)
                    if self.e.project.asset(k).is_some() =>
                {
                    k
                }
                _ => return false,
            };
            Some(Edit::Reparent(
                String::new(),
                self.browser.tree.members(key),
                id.into(),
            ))
        } else {
            None
        };
        if let Some(cmd) = action {
            if res.ctx.input(|i| i.pointer.any_released()) {
                egui::DragAndDrop::clear_payload(&res.ctx);
                self.action(cmd.action());
            }
            return true;
        }
        false
    }
    pub(super) fn folder_row(&mut self, ui: &mut Ui, g: &Collection, depth: usize) {
        let (slot, h) = ShelfRow::allocate(ui, depth);
        let r = slot.item;
        if !ui.is_rect_visible(r) {
            return;
        }
        let c = self.kit.colors;
        let p = ui.painter();
        let active = self.drop_folder(&h, &g.id);
        let shut = self.browser.tree.closed.contains(&g.id);
        slot.paint(p, c, active, active, h.hovered());
        self.kit.icon(
            p,
            pos2(r.left() + 9., r.center().y),
            if shut { Icon::Right } else { Icon::Down },
            13.,
            c.secondary,
        );
        self.kit.icon(
            p,
            pos2(r.left() + 30., r.center().y),
            Icon::Open,
            18.,
            if active { c.teal } else { c.ink },
        );
        let w = (r.width() - 112.).max(10.);
        label(
            p,
            area(r, 45., 9., w, 28.),
            &ellipsis(p, &g.name, 14., w),
            14.,
            if active { c.teal } else { c.ink },
        );
        let more = slot.more;
        self.kit.icon(p, more.center(), Icon::More, 17., c.ink);
        right(
            p,
            area(r, r.width() - 67., 0., 32., 45.),
            &g.members.len().to_string(),
            12.,
            c.secondary,
        );
        if h.secondary_clicked()
            || h.clicked() && h.interact_pointer_pos().is_some_and(|pt| more.contains(pt))
        {
            let groups = self.e.project.collections(self.browser.tab.id());
            let mut rows = vec![
                Edit::New {
                    parent: g.id.clone(),
                    members: vec![],
                }
                .entry(Icon::FolderPlus, "New subfolder…")
                .info("Folder", format!("Inside {}", g.name)),
                Edit::Rename(g.id.clone())
                    .entry(Icon::Edit, "Rename…")
                    .info("Folder", &g.name),
            ];
            if !g.parent.is_empty() || groups.iter().any(|d| can_move(&g.id, &[], &d.id, &groups)) {
                rows.push(
                    Edit::PickParent(g.id.clone(), vec![])
                        .entry(Icon::Open, "Move to…")
                        .info("Folder", "Choose a different parent"),
                );
            }
            let ids: Vec<_> = self.browser.tree.selection.iter().cloned().collect();
            if can_move("", &ids, &g.id, &groups) {
                let n = ids.len();
                rows.push(
                    Edit::Reparent(String::new(), ids, g.id.clone())
                        .entry(Icon::Move, "Move selection here")
                        .info("Organize", format!("{n} selected")),
                );
            }
            rows.push(
                Edit::AskRemove(g.id.clone())
                    .entry(Icon::Trash, "Remove folder")
                    .info("Folder", "Keep its contents"),
            );
            self.show_menu(&g.name, h.interact_pointer_pos().unwrap_or(more.center()), rows);
        } else if h.clicked() {
            if shut {
                self.browser.tree.closed.remove(&g.id);
            } else {
                self.browser.tree.closed.insert(g.id.clone());
            }
        }
        h.dnd_set_drag_payload(DragFolder(g.id.clone()));
        h.on_hover_text(&g.name);
    }
}
