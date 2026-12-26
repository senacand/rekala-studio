// SPDX-License-Identifier: MPL-2.0
//! Physical media paths never follow library folders. Timeline folders just
//! organize a contiguous set of siblings in the rendering stack.
use crate::model::*;
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct Collection {
    pub id: String,
    pub name: String,
    pub area: String,
    #[serde(default)]
    pub parent: String,
    #[serde(default)]
    pub members: Vec<String>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}
#[derive(Default)]
pub struct Request<'a> {
    pub area: &'a str,
    pub action: &'a str,
    pub target: &'a str,
    pub title: &'a str,
    pub parent: &'a str,
    pub members: &'a [String],
}
impl Project {
    pub fn collections(&self, area: &str) -> Vec<Collection> {
        arr(&self.seq, "libraryFolders")
            .iter()
            .filter(|v| area.is_empty() || s(v, "area") == area)
            .filter_map(|v| serde_json::from_value(v.clone()).ok())
            .collect()
    }
    fn valid_member(&self, area: &str, id: &str) -> bool {
        match area {
            "assets" => self.asset(id).is_some(),
            "sets" | "scenes" => self
                .sources
                .iter()
                .any(|sc| sc.id == id && sc.is_set == (area == "sets")),
            _ => false,
        }
    }
    pub fn prune_collections(&mut self) {
        if arr(&self.seq, "libraryFolders").is_empty() {
            return;
        }
        let mut all = self.collections("");
        for row in &mut all {
            row.members.retain(|id| self.valid_member(&row.area, id));
        }
        Arc::make_mut(&mut self.seq)["libraryFolders"] = json!(all);
    }
    pub fn organize(&mut self, sid: &str, r: Request<'_>) -> Result<String> {
        let Request {
            area,
            action,
            target,
            title,
            parent,
            members,
        } = r;
        let name = title.trim();
        let mut id = target.to_owned();
        if matches!(action, "create" | "rename") {
            ensure!(valid_name(name), "Enter a folder name");
        }
        if matches!(action, "add" | "root") {
            ensure!(!members.is_empty(), "Choose members to move");
        }
        ensure!(
            members.iter().collect::<BTreeSet<_>>().len() == members.len(),
            "Repeated member"
        );
        if matches!(area, "layers" | "") {
            let sc = self.source_mut(sid)?;
            match action {
                "create" => return sc.group(members, name),
                "add" => sc.into_folder(target, members)?,
                "root" => {
                    for k in members {
                        ensure!(sc.layer(k).is_some(), "Missing member");
                    }
                    sc.ungroup(members);
                    id.clear();
                }
                "ungroup" | "rename" => {
                    let row = sc
                        .folders
                        .iter_mut()
                        .find(|x| x.id == target)
                        .context("Choose a folder")?;
                    if action == "rename" {
                        row.name = name.to_string()
                    } else {
                        let ids = row.members.clone();
                        sc.ungroup(&ids);
                    }
                }
                _ => bail!("Timeline folders stay at the root. Reorder them with move_row."),
            }
            return Ok(id);
        }
        ensure!(matches!(area, "scenes" | "sets" | "assets"), "Choose a library");
        let mut folders = self.collections("");
        ensure!(
            folders.len() == arr(&self.seq, "libraryFolders").len(),
            "Check existing library folders"
        );
        for k in members {
            ensure!(self.valid_member(area, k), "Unknown {area} member {k}");
        }
        if action == "create" {
            id = uid("folder");
            folders.push(Collection {
                id: id.clone(),
                area: area.into(),
                name: name.into(),
                parent: parent.into(),
                ..Default::default()
            });
        }
        if matches!(action, "create" | "add" | "root") {
            for g in &mut folders {
                if g.area == area {
                    g.members.retain(|k| !members.contains(k));
                }
            }
        }
        if action == "root" {
            id.clear();
        } else {
            let i = folders
                .iter()
                .position(|g| g.area == area && g.id == id)
                .context("Choose a folder in the same library")?;
            let row = folders.get_mut(i).context("Folder no longer exists")?;
            match action {
                "create" | "add" => row.members.extend_from_slice(members),
                "move" => row.parent = parent.into(),
                "rename" => row.name = name.into(),
                "ungroup" => {
                    let old = folders.remove(i);
                    for g in &mut folders {
                        if g.parent == id {
                            g.parent = old.parent.clone();
                        }
                        if g.id == old.parent {
                            g.members.extend_from_slice(&old.members);
                        }
                    }
                }
                _ => bail!("Unknown folder action"),
            }
        }
        let mut names = BTreeSet::new();
        let parents = folders
            .iter()
            .filter(|f| f.area == area)
            .map(|f| (f.id.as_str(), f.parent.as_str()))
            .collect::<BTreeMap<_, _>>();
        for f in folders.iter().filter(|f| f.area == area) {
            ensure!(
                names.insert((&f.parent, f.name.to_lowercase())),
                "A folder with that name already exists here"
            );
            let mut p = f.parent.as_str();
            let mut depth = 0;
            while !p.is_empty() {
                ensure!(
                    depth < 64 && p != f.id,
                    "A folder cannot contain itself or exceed 64 levels"
                );
                p = parents.get(p).context("Choose a parent in this library")?;
                depth += 1;
            }
        }
        Arc::make_mut(&mut self.seq)["libraryFolders"] = json!(folders);
        Ok(id)
    }
}
impl Source {
    /// Keep each folder's ID, metadata and position in the project when a
    /// selection crosses its boundary. An empty folder disappears automatically.
    pub fn into_folder(&mut self, target: &str, members: &[String]) -> Result<()> {
        ensure!(
            self.folders.iter().any(|g| g.id == target),
            "Choose a layer folder"
        );
        for id in members {
            let row = self.layer(id).context("Unknown layer")?;
            ensure!(
                row.kind != "output" && !row.effect(),
                "Choose objects, not effects or Scene Output"
            );
            ensure!(!row.locked, "Unlock {} before moving it", row.name);
        }
        for folder in &mut self.folders {
            if folder.id == target {
                folder.members = self
                    .layers
                    .iter()
                    .filter(|row| members.contains(&row.id) || folder.members.contains(&row.id))
                    .map(|row| row.id.clone())
                    .collect();
            } else {
                folder.members.retain(|id| !members.contains(id));
            }
        }
        self.folders.retain(|g| !g.members.is_empty());
        for k in members {
            self.layer_mut(k)?.folder = target.into();
        }
        Ok(())
    }
    fn stack_item(&self, key: &str) -> Result<(Vec<String>, bool)> {
        if let Some(g) = self.folders.iter().find(|g| g.id == key) {
            return Ok((g.members.clone(), true));
        }
        let row = self.layer(key).context("Unknown row")?;
        ensure!(row.kind != "output", "Scene Output stays at the top");
        ensure!(!row.effect(), "Reorder effects in their owner's effect stack");
        Ok((vec![key.to_owned()], false))
    }
    pub fn move_row(&mut self, id: &str, dest: &str, after: bool) -> Result<()> {
        self.move_rows(&[id.to_owned()], dest, after)
    }
    /// Timeline and Object tree share the same stacking rules. A folder can
    /// cross another folder, but never turns into a member of it.
    pub fn move_rows(&mut self, ids: &[String], dest: &str, after: bool) -> Result<()> {
        let first = ids.first().context("Select layers to move")?;
        let (mut roots, folder) = self.stack_item(first)?;
        ensure!(!folder || ids.len() == 1, "Drag one folder at a time");
        for k in ids.iter().skip(1) {
            ensure!(
                !self.stack_item(k)?.1 && !roots.contains(k),
                "Choose distinct layers"
            );
            roots.push(k.clone());
        }
        let (mut other, target_folder) = self.stack_item(dest)?;
        ensure!(!ids.iter().any(|id| id == dest), "Choose a different destination");
        let parent = self
            .folders
            .iter()
            .find(|g| g.members.iter().any(|id| id == dest));
        if folder && let Some(g) = parent {
            other = g.members.clone();
        }
        let place_inside = parent.filter(|_| !folder && !target_folder).map(|g| g.id.clone());
        let mut moving = roots.clone();
        for l in &self.layers {
            if l.effect() && roots.iter().any(|x| self.effect_owner(l, 0) == x) && !moving.contains(&l.id) {
                moving.push(l.id.clone());
            }
        }
        ensure!(
            !folder || !other.iter().any(|x| moving.contains(x)),
            "Choose a different destination"
        );
        let start = if after {
            self.layers
                .iter()
                .rposition(|l| other.contains(&l.id))
                .map(|i| i + 1)
        } else {
            self.layers.iter().position(|l| other.contains(&l.id))
        }
        .context("No destination layers")?;
        let before = self
            .layers
            .iter()
            .skip(start)
            .find(|r| !moving.contains(&r.id))
            .map(|r| r.id.clone());
        self.reorder(&moving, before.as_deref())?;
        if !folder {
            if let Some(parent) = place_inside {
                self.into_folder(&parent, &roots)?;
            } else {
                self.ungroup(&roots);
            }
        }
        Ok(())
    }
    pub fn stack_with(&mut self, ids: &[String], dest: &str) -> Result<String> {
        if self.folders.iter().any(|g| g.id == dest) {
            let extra = ids
                .iter()
                .filter(|k| !self.folders.iter().any(|g| g.id == dest && g.members.contains(k)))
                .cloned()
                .collect::<Vec<_>>();
            if !extra.is_empty() {
                self.move_rows(&extra, dest, true)?;
                self.into_folder(dest, &extra)?;
            }
            return Ok(dest.to_owned());
        }
        self.move_rows(ids, dest, false)?;
        let mut group = ids.to_vec();
        group.push(dest.into());
        let mut name = "New folder".to_owned();
        for i in 2.. {
            if !self.folders.iter().any(|g| g.name.eq_ignore_ascii_case(&name)) {
                break;
            }
            name = format!("New folder {i}");
        }
        self.group(&group, &name)
    }
}
