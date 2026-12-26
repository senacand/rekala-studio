// SPDX-License-Identifier: MPL-2.0
use super::archive::{Import, StagedAsset};
use super::*;
use crate::{
    composition::{open_focus, remap_layer, remap_refs},
    editor::Editor,
    media,
};
use std::path::PathBuf;

fn unique(name: &str, used: &mut BTreeSet<String>) -> Result<String> {
    if used.insert(name.to_lowercase()) {
        return Ok(name.to_string());
    }
    for i in 2..=10000 {
        let short = name.chars().take(92).collect::<String>();
        let next = format!("{} ({i})", short.trim_end());
        if used.insert(next.to_lowercase()) {
            return Ok(next);
        }
    }
    anyhow::bail!("Too many sources with this name")
}
fn apply(doc: &mut Project, import: &Import) -> Result<Value> {
    let bundle = &import.data;
    let mut map = Names::new();
    let mut sources = Names::new();
    let mut media = Names::new();
    let mut titles = Names::new();
    let mut added = BTreeSet::new();
    for file in &import.assets {
        let new = s(&file.info, "id").to_owned();
        let old = file.old.clone();
        if file.file.is_some() || s(&file.info, "kind") == "material" {
            doc.assets.push(Arc::new(file.info.clone()));
            added.insert(new.clone());
        }
        media.insert(old.clone(), new.clone());
        map.insert(old, new);
    }
    for a in &mut doc.assets {
        if s(a, "kind") == "material" && added.contains(s(a, "id")) {
            crate::surface::remap_material(&mut Arc::make_mut(a)["material"], &media);
        }
    }
    if crate::documents::pristine(doc)
        && bundle
            .doc
            .sources
            .iter()
            .any(|sc| !sc.is_set && bundle.pick.sources.contains(&sc.id))
    {
        doc.sources.clear();
        if let Some(meta) = Arc::make_mut(&mut doc.meta).as_object_mut() {
            meta.remove("starterScene");
        }
    }
    let mut used = doc
        .sources
        .iter()
        .map(|sc| sc.name.to_lowercase())
        .collect::<BTreeSet<_>>();
    let mut main = None;
    let empty = doc.source("main").is_none();
    for sc in &bundle.doc.sources {
        let new = uid("source");
        if empty && main.is_none() && !sc.is_set && bundle.pick.sources.contains(&sc.id) {
            main = Some(new.clone());
        }
        map.insert(sc.id.clone(), new.clone());
        sources.insert(sc.id.clone(), new);
        titles.insert(sc.id.clone(), unique(&sc.name, &mut used)?);
        for l in &sc.layers {
            map.insert(l.id.clone(), uid(if l.effect() { "fx" } else { "obj" }));
        }
    }
    let mut folders = doc.collections("");
    let existing = folders.len();
    let incoming = bundle.doc.collections("");
    let folder_map: Names = incoming.iter().map(|f| (f.id.clone(), uid("folder"))).collect();
    for mut folder in incoming {
        folder.id = folder_map
            .get(&folder.id)
            .context("Unknown library folder")?
            .clone();
        if !folder.parent.is_empty() {
            folder.parent = folder_map
                .get(&folder.parent)
                .context("Missing package folder parent")?
                .clone();
        }
        let mut used = folders
            .iter()
            .filter(|v| v.area == folder.area && v.parent == folder.parent)
            .map(|v| v.name.to_lowercase())
            .collect();
        folder.name = unique(&folder.name, &mut used)?;
        folder.members = folder
            .members
            .iter()
            .filter_map(|k| map.get(k))
            .filter(|new| folder.area != "assets" || added.remove(*new))
            .cloned()
            .collect();
        folders.push(folder)
    }
    let mut kept = folders
        .iter()
        .skip(existing)
        .filter(|f| !f.members.is_empty())
        .map(|f| f.id.clone())
        .collect::<BTreeSet<_>>();
    for _ in 0..32 {
        let len = kept.len();
        for folder in folders.iter().skip(existing) {
            if kept.contains(&folder.id) && !folder.parent.is_empty() {
                kept.insert(folder.parent.clone());
            }
        }
        if kept.len() == len {
            break;
        }
    }
    let mut i = 0;
    folders.retain(|f| {
        i += 1;
        i <= existing || kept.contains(&f.id)
    });
    Arc::make_mut(&mut doc.seq)["libraryFolders"] = json!(folders);

    for old in &bundle.doc.sources {
        let mut sc = old.as_ref().clone();
        sc.id = sources.get(&old.id).context("Missing source mapping")?.clone();
        sc.name = titles.get(&old.id).context("Missing source name")?.clone();
        if !sc.is_set
            && (sc.width == 0 || sc.height == 0)
            && (doc.width != bundle.doc.width || doc.height != bundle.doc.height)
        {
            sc.width = bundle.doc.width;
            sc.height = bundle.doc.height;
        }
        let own = Arc::make_mut(&mut sc.meta);
        remap_refs(own, &map);
        own["id"] = json!(sc.id);
        own["sourceId"] = json!(sc.id);
        let mut local = map.clone();
        for folder in &mut sc.folders {
            ensure!(!local.contains_key(&folder.id), "Repeated folder ID");
            let id = uid("folder");
            local.insert(folder.id.clone(), id.clone());
            folder.id = id;
            for key in &mut folder.members {
                *key = map.get(key).context("Missing folder member")?.clone();
            }
        }
        for row in &mut sc.layers {
            let r = Arc::make_mut(row);
            let guide = r.id == bundle.guide && Some(&sc.id) == main.as_ref() && r.kind == "audio";
            let old_asset = r.asset.clone();
            remap_layer(r, &local);
            if guide && doc.asset(&r.asset).is_some_and(|a| s(a, "kind") == "audio") {
                audio::mix_mut(r)["guide"] = json!(true);
            }
            if let Some(a) = doc.asset(&r.asset) {
                if matches!(r.kind.as_str(), "image" | "video" | "imagePlane") {
                    r.source = s(a, "path").into();
                }
                if s(a, "kind") == "script" {
                    r.meta_mut()["source"] = a["path"].clone();
                }
                if s(&r.meta, "template") == old_asset {
                    r.meta_mut()["template"] = a["id"].clone();
                }
            }
        }
        doc.sources.push(Arc::new(sc));
    }
    let mut cuts = doc.cuts();
    for mut cut in bundle.doc.cuts() {
        for k in [&mut cut.outgoing, &mut cut.incoming, &mut cut.asset_id] {
            if !k.is_empty() {
                *k = map.get(k).context("Missing transition dependency")?.clone();
            }
        }
        cuts.push(cut);
    }
    doc.set_cuts(&cuts);
    doc.validate()?;
    Ok(
        json!({"main":main,"sources":sources,"assets":media,"names":titles,"pythonRequiresApproval":bundle.python(),
        "undoSteps":1,"bytes":bundle.bytes()}),
    )
}

// Files are staged next to their destinations. Publish with no replacement,
// and unwind only files this transaction created if a later step fails.
#[derive(Default)]
struct WriteSet {
    paths: Vec<PathBuf>,
}
impl WriteSet {
    fn publish(&mut self, root: &Path, asset: &mut StagedAsset) -> Result<()> {
        if let Some(temp) = asset.file.take() {
            media::ensure_folder(root, asset.path.parent().context("Invalid project path")?)?;
            temp.persist_noclobber(&asset.path).map_err(|e| e.error)?;
            self.paths.push(asset.path.clone());
        }
        Ok(())
    }
}
impl Drop for WriteSet {
    fn drop(&mut self) {
        for path in &self.paths {
            let _ = std::fs::remove_file(path);
        }
    }
}
pub(super) fn commit(e: &mut Editor, mut import: Import) -> Result<Value> {
    let mut doc = e.project.as_ref().clone();
    let mut result = apply(&mut doc, &import)?;
    let mut focus = e.focus.clone();
    if let Some(id) = result["main"].as_str() {
        open_focus(&mut focus, id, false);
    }
    if doc == *e.project {
        result["undoSteps"] = json!(0);
        return Ok(result);
    }
    let mut writes = WriteSet::default();
    for asset in &mut import.assets {
        writes.publish(&e.root, asset)?;
    }
    e.replace("Import package", Arc::new(doc), focus)?;
    writes.paths.clear();
    Ok(result)
}
