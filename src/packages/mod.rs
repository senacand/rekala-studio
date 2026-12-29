// SPDX-License-Identifier: MPL-2.0
//! .rekalapackage v1. Resolve the dependency graph before any files are written.
//! UI and MCP use the same inspect, stage and commit operations.
mod archive;
mod contents;
pub use contents::{AssetItem, Contents, SourceItem};
mod jobs;
mod merge;
use crate::{audio, model::*};
use anyhow::{Context, Result, ensure};
pub use archive::{Index, inspect, package_name};
pub use jobs::Transfers;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    path::Path,
    sync::Arc,
};
type Names = BTreeMap<String, String>;

#[derive(Clone, Default)]
pub struct Choice {
    pub sources: Vec<String>,
    pub assets: Vec<String>,
}
impl Choice {
    fn read(v: &Value, source: &str, file: &str) -> Result<Self> {
        let list = |key: &str| -> Result<Vec<String>> {
            let mut ids = vec![];
            if let Some(items) = v.get(key).filter(|s| !s.is_null()) {
                for row in items.as_array().context("Expected an array of IDs")? {
                    let id = row
                        .as_str()
                        .filter(|k| !k.is_empty())
                        .context("Missing package item ID")?;
                    if !ids.iter().any(|v| v == id) {
                        ids.push(id.to_string())
                    }
                }
            }
            Ok(ids)
        };
        Ok(Self {
            sources: list(source)?,
            assets: list(file)?,
        })
    }
    pub fn is_empty(&self) -> bool {
        self.sources.is_empty() && self.assets.is_empty()
    }
}

pub struct Bundle {
    doc: Project,
    pick: Choice,
    guide: String,
    sizes: BTreeMap<String, u64>,
    // For export only. No local approval keys or absolute paths enter package.json.
    originals: BTreeMap<String, std::path::PathBuf>,
    parents: BTreeMap<String, BTreeSet<String>>,
}
fn requires_scene(r: &Layer) -> bool {
    matches!(r.kind.as_str(), "scene" | "set")
        || b(&r.meta, "sceneTexture")
        || r.kind == "audio" && r.asset.is_empty() && !r.source.is_empty()
}
impl Bundle {
    fn collect(doc: &Project, choice: &Choice, library: &Catalog) -> Result<Self> {
        ensure!(!choice.is_empty(), "Choose a Scene, Set or asset to include");
        let mut pick = choice.clone();
        for id in &mut pick.sources {
            *id = doc
                .source(id)
                .context("Missing source in the library")?
                .id
                .clone();
        }
        let mut todo = VecDeque::from(pick.sources.clone());
        let mut found = BTreeSet::new();
        let mut used = BTreeSet::new();
        let mut guide = String::new();
        let mut parents: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut include = BTreeSet::new();
        for id in &pick.assets {
            ensure!(doc.asset(id).is_some(), "Choose an existing asset");
            include.insert(id.clone());
        }
        let mut part = Project::blank("Package");
        part.width = doc.width;
        part.height = doc.height;
        while let Some(sid) = todo.pop_front() {
            if !found.insert(sid.clone()) {
                continue;
            }
            let mut source = doc
                .source(&sid)
                .with_context(|| format!("Missing child source {sid}"))?
                .clone();
            ensure!(source.id == sid, "Use the source ID of the nested Scene");
            for row in &mut source.layers {
                let id = row.id.clone();
                used.insert(id.clone());
                if requires_scene(row) {
                    parents.entry(row.source.clone()).or_default().insert(sid.clone());
                    todo.push_back(row.source.clone());
                }
                if row.kind == "image" && row.asset.is_empty() {
                    let a = doc
                        .assets
                        .iter()
                        .find(|a| s(a, "kind") == "image" && s(a, "path") == row.source)
                        .context("Import the missing image before packaging")?;
                    Arc::make_mut(row).asset = s(a, "id").into();
                }
                if b(audio::settings(row), "guide") {
                    guide = id;
                    audio::mix_mut(Arc::make_mut(row))["guide"] = json!(false);
                }
                for key in row.media_ids().chain(
                    [s(&row.meta, "effectType")]
                        .into_iter()
                        .filter(|id| doc.asset(id).is_some()),
                ) {
                    if library.entry("packs", key).is_some() {
                        continue;
                    }
                    ensure!(
                        doc.asset(key).is_some(),
                        "Missing asset {key} used by {}",
                        row.name
                    );
                    include.insert(key.into());
                    parents.entry(key.into()).or_default().insert(sid.clone());
                }
            }
            part.sources.push(Arc::new(source));
        }
        let cuts = doc
            .cuts()
            .into_iter()
            .filter(|c| used.contains(&c.outgoing) || used.contains(&c.incoming))
            .collect::<Vec<_>>();
        for cut in &cuts {
            let edge = if cut.incoming.is_empty() {
                &cut.outgoing
            } else {
                &cut.incoming
            };
            let (src, _) = part.find(edge).context("Missing transition owner")?;
            src.boundary(cut)?;
            if !cut.asset_id.is_empty() {
                ensure!(doc.asset(&cut.asset_id).is_some(), "Missing transition asset");
                include.insert(cut.asset_id.clone());
                parents
                    .entry(cut.asset_id.clone())
                    .or_default()
                    .insert(src.id.clone());
            }
        }
        part.set_cuts(&cuts);
        for a in &doc.assets {
            let id = s(a, "id");
            if s(a, "kind") == "material" && include.contains(id) {
                for key in crate::surface::asset_refs(a) {
                    ensure!(doc.asset(key).is_some(), "Missing material dependency {key}");
                    include.insert(key.to_owned());
                    parents.entry(key.to_owned()).or_default().insert(id.to_owned());
                }
            }
        }
        part.assets = doc
            .assets
            .iter()
            .filter(|item| include.contains(s(item, "id")))
            .cloned()
            .collect();
        let mut folders = doc.collections("");
        for f in &mut folders {
            f.members.retain(|m| {
                if f.area == "assets" {
                    include.contains(m)
                } else {
                    found.contains(m)
                }
            });
        }
        let mut kept = folders
            .iter()
            .filter(|f| !f.members.is_empty())
            .map(|f| f.id.clone())
            .collect::<BTreeSet<_>>();
        for _ in 0..32 {
            let count = kept.len();
            for f in &folders {
                if kept.contains(&f.id) && !f.parent.is_empty() {
                    kept.insert(f.parent.clone());
                }
            }
            if kept.len() == count {
                break;
            }
        }
        folders.retain(|f| kept.contains(&f.id));
        Arc::make_mut(&mut part.seq)["libraryFolders"] = json!(folders);
        ensure!(
            part.sources.len() <= 2000 && used.len() <= 4096,
            "Choose fewer Scenes or Sets for one package"
        );
        part.validate()?;
        Ok(Self {
            doc: part,
            pick,
            parents,
            guide,
            sizes: BTreeMap::new(),
            originals: BTreeMap::new(),
        })
    }
    pub fn from_project(project: &Project, root: &Path, choice: &Choice, lib: &Catalog) -> Result<Self> {
        let mut item = Self::collect(project, choice, lib)?;
        for i in 0..item.doc.assets.len() {
            let asset = item.doc.assets.get(i).context("Missing package asset")?;
            if s(asset, "kind") == "material" {
                use sha2::{Digest, Sha256};
                let bytes = item.doc.material_file(asset)?;
                let size = bytes.len() as u64;
                let hash = format!("{:x}", Sha256::digest(&bytes));
                let a = Arc::make_mut(item.doc.assets.get_mut(i).context("Missing material")?);
                a["hash"] = json!(hash);
                archive::check_asset(a, size)?;
                item.sizes.insert(s(a, "id").into(), size);
                continue;
            }
            let path = project.asset_file(root, asset)?;
            let size = path.metadata()?.len();
            let id = s(asset, "id").to_owned();
            if s(asset, "kind") == "video" && s(asset, "hash").is_empty() {
                // A linked source hasn't been fully hashed. Validate its shape now
                // and compute the package digest during the worker's one copy.
                let a = Arc::make_mut(item.doc.assets.get_mut(i).context("Missing video")?);
                let ext = path
                    .extension()
                    .and_then(|v| v.to_str())
                    .context("Missing video extension")?;
                a["path"] = json!(format!("Assets/Video/{}.{ext}", slug(s(a, "name"))));
                a.as_object_mut()
                    .context("Invalid video asset")?
                    .remove("videoLink");
                archive::check_shape(a, size)?;
                item.originals.insert(id.clone(), path);
            } else {
                archive::check_asset(asset, size)?;
            }
            item.sizes.insert(id, size);
        }
        archive::check_total(item.bytes())?;
        Ok(item)
    }
    pub fn bytes(&self) -> u64 {
        self.sizes.values().sum()
    }
    pub fn python(&self) -> bool {
        self.doc
            .assets
            .iter()
            .any(|a| s(a, "kind") == "script" && !b(a, "gpu"))
    }
}
