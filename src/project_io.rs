// SPDX-License-Identifier: MPL-2.0
//! Version 2 .rekala documents. Preserve unknown metadata around the editable model.
use crate::{animation::*, model::*};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::Arc,
};

mod upgrade;

pub fn project_file(path: &Path) -> Result<PathBuf> {
    if path.is_file() {
        return Ok(path.canonicalize()?);
    }
    let choices = project_choices(path)?;
    match choices.as_slice() {
        [] => bail!("This folder contains no Rekala Studio project."),
        [p] => Ok(p.canonicalize()?),
        _ => bail!("Multiple projects in this folder. Select the project file to open."),
    }
}
/// The GUI and headless entry points must see the same projects, including
/// mixed folders after an upgrade. Do not silently prefer one over another.
pub fn project_choices(folder: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(folder).with_context(|| format!("Cannot access {}", folder.display()))? {
        let file = entry?;
        if file.file_type()?.is_file() && crate::media::formats::PROJECT.matches(file.path()) {
            files.push(file.path());
        }
    }
    files.sort();
    Ok(files)
}
pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path.parent().context("Choose a destination folder")?;
    let stage = parent.join(uid(".mvwrite"));
    let mut tmp = OpenOptions::new().create_new(true).write(true).open(&stage)?;
    let write = (|| -> Result<()> {
        tmp.write_all(bytes)?;
        tmp.sync_all()?;
        drop(tmp);
        fs::rename(&stage, path).with_context(|| format!("Could not replace {}", path.display()))?;
        Ok(())
    })();
    if write.is_err() {
        let _ = fs::remove_file(&stage);
    }
    write
}
pub fn project_target(folder: &Path, title: &str) -> Result<PathBuf> {
    ensure!(!title.trim().is_empty(), "Enter a project name.");
    ensure!(title.chars().count() <= 100, "Use up to 100 characters.");
    ensure!(
        valid_name(title) && slug(title) == title,
        "Choose a name without leading dots, slashes or special characters."
    );
    let device = title
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_ascii_uppercase();
    let port = device.strip_prefix("COM").or_else(|| device.strip_prefix("LPT"));
    ensure!(
        !matches!(
            device.as_str(),
            "CON" | "AUX" | "NUL" | "PRN" | "CONIN$" | "CONOUT$"
        ) && !port.is_some_and(|v| v.chars().count() == 1 && "0123456789¹²³".contains(v)),
        "This name is reserved on Windows."
    );
    let root = folder.join(title);
    match fs::symlink_metadata(&root) {
        Ok(meta) => {
            ensure!(
                meta.is_dir() && !meta.is_symlink(),
                "Choose a new or empty folder."
            );
            let mut dir = fs::read_dir(&root).context("Cannot read this project folder.")?;
            ensure!(
                dir.next().transpose()?.is_none(),
                "A folder with this name already contains files."
            );
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
        Err(e) => return Err(e).context("Cannot use this location."),
    }
    Ok(root)
}
pub fn project_new(folder: &Path, title: &str, catalog: &Catalog) -> Result<(PathBuf, Project)> {
    let root = project_target(folder, title)?;
    fs::create_dir_all(&root)?;
    let mut p = Project::blank(title);
    let starter = p.add_source(catalog, "Main scene", false, 600)?;
    Arc::make_mut(&mut p.meta)["starterScene"] = json!(starter);
    let file = root.join(format!("{title}.{}", crate::media::formats::PROJECT.preferred));
    // A concurrent creation must never turn into an overwrite or a backup.
    let value = p.encode(0)?;
    let mut tmp = tempfile::NamedTempFile::new_in(&root)?;
    serde_json::to_writer(tmp.as_file_mut(), &value)?;
    Project::decode(value).context("Cannot create an invalid project")?;
    tmp.as_file().sync_all()?;
    tmp.persist_noclobber(&file)
        .map_err(|e| e.error)
        .context("Could not create the project file")?;
    Ok((file, p))
}
fn without(mut v: Value, keys: &[&str]) -> Value {
    if let Some(o) = v.as_object_mut() {
        for k in keys {
            o.remove(*k);
        }
    }
    v
}
fn object(v: &Value) -> Value {
    if v.is_object() { v.clone() } else { json!({}) }
}
fn object_part(v: &Value, k: &str) -> Value {
    v.get(k)
        .filter(|x| x.is_object())
        .cloned()
        .unwrap_or_else(|| json!({}))
}
pub fn take_array(v: &mut Value, key: &str) -> Result<Vec<Value>> {
    match v.as_object_mut().and_then(|map| map.remove(key)) {
        Some(Value::Array(list)) => Ok(list),
        None | Some(Value::Null) => Ok(vec![]),
        _ => bail!("Expected a list for {key}"),
    }
}
fn layer_kind(r: &Value) -> String {
    let a = s(r, "artKind");
    let ty = s(r, "type");
    let c = s(r, "component");
    if ty == "CameraEffect" || !s(r, "effectType").is_empty() {
        "effect".into()
    } else if !s(r, "setSource").is_empty() {
        "set".into()
    } else if matches!(c, "script2d" | "script3d") || a == "script2d" {
        "script".into()
    } else if c == "composition" {
        "scene".into()
    } else if !a.is_empty() {
        a.into()
    } else if !c.is_empty() {
        c.into()
    } else {
        match ty {
            "SceneOutput" => "output".into(),
            "CameraFeed" => "feed".into(),
            _ => ty.to_lowercase(),
        }
    }
}
fn read_layer(mut v: Value, sc: &Source, tracks: &mut BTreeMap<String, Track>) -> Result<Layer> {
    let id = s(&v, "id").to_owned();
    ensure!(!id.is_empty(), "A layer is missing its ID");
    let kind = layer_kind(&v);
    let media = matches!(kind.as_str(), "video" | "audio");
    let body = if media {
        object_part(&v, "movie")
    } else {
        object_part(&v, "trim")
    };
    let len = int(&body, "length", 0);
    let start = int(&body, "start", 0);
    let mut layer = Layer {
        id: id.clone(),
        name: s(&v, "name").into(),
        space: s(&v, "space").into(),
        asset: s(&v, "assetId").into(),
        source: s(
            &v,
            if kind == "set" && !s(&v, "setSource").is_empty() {
                "setSource"
            } else if kind == "feed" {
                "sourceCamera"
            } else {
                "artSource"
            },
        )
        .into(),
        owner: s(&v, "fxOwner").into(),
        folder: s(&v, "folder").into(),
        start,
        length: if len == 0 { sc.ticks } else { len },
        speed: if media {
            n(&body, "speed", 1.)
        } else {
            n(&v, "playbackRate", 1.)
        },
        offset: if media {
            n(&body, "offset", 0.)
        } else {
            n(&v, "sceneIn", 0.)
        },
        repeat: b(&body, "loop") || b(&v, "repeat"),
        locked: b(&v, "locked"),
        kind,
        ..Default::default()
    };
    let prefix = format!("{id}.");
    for channel in take_array(&mut v, "channels")? {
        let full = s(&channel, "id");
        let prop = full
            .strip_prefix(&prefix)
            .context("A property belongs to the wrong layer")?;
        ensure!(
            !prop.is_empty() && !layer.props.contains_key(prop),
            "Duplicate or empty property {full}"
        );
        layer.add_control(prop, &channel, tracks.remove(full));
    }
    layer.meta = Arc::new(v);
    Ok(layer)
}
impl Project {
    pub fn open(path: &Path) -> Result<(Self, u64)> {
        let file = File::open(path).with_context(|| format!("Could not open {}", path.display()))?;
        ensure!(
            file.metadata()?.len() <= 512 * 1024 * 1024,
            "Project document exceeds 512 MiB"
        );
        let bytes = fs::read(path)?;
        let root = serde_json::from_slice(bytes.strip_prefix(&[239, 187, 191]).unwrap_or(&bytes))
            .context("The project file is incomplete or malformed")?;
        let (mut project, rev) = Self::decode(root)?;
        if let Some(root) = path.parent() {
            project.index_model_slots(root);
        }
        Ok((project, rev))
    }
    pub fn decode(mut root: Value) -> Result<(Self, u64)> {
        ensure!(
            int(&root, "format", 0) == 2,
            "This file needs the version 2 project format. The original has not been changed."
        );
        let revision = root.get("revision").and_then(Value::as_u64).unwrap_or_default();
        let mut seq = root
            .as_object_mut()
            .and_then(|v| v.remove("sequence"))
            .filter(Value::is_object)
            .context("Missing project sequence")?;
        let mut d = Self::blank(s(&root, "title"));
        d.id = s(&root, "projectId").into();
        ensure!(!d.id.is_empty(), "Missing project ID");
        d.width = u32::try_from(int(&seq, "width", 3840))?;
        d.height = u32::try_from(int(&seq, "height", 2160))?;
        d.rate = int(&seq, "outputRate", 60);
        if d.rate == 0 {
            d.rate = 60
        }
        d.assets = take_array(&mut seq, "library")?
            .into_iter()
            .map(Arc::new)
            .collect();
        let mut tracks = BTreeMap::new();
        for data in take_array(&mut root, "tracks")? {
            let t: Track = serde_json::from_value(data)?;
            ensure!(
                tracks.insert(t.id.clone(), t).is_none(),
                "Duplicate property track"
            );
        }
        let mut rigs = BTreeMap::new();
        for data in take_array(&mut seq, "rigs")? {
            ensure!(
                rigs.insert(s(&data, "id").to_owned(), data).is_none(),
                "Duplicate layer"
            );
        }
        let mut rows = take_array(&mut seq, "scenes")?;
        ensure!(
            rows.len() <= 1,
            "This edition requires a single root scene. The original has not been changed."
        );
        rows.extend(take_array(&mut seq, "unused")?);
        let fields = upgrade::Fields::load()?;
        for mut row in rows {
            let mut id = s(&row, "sourceId");
            if id.is_empty() {
                id = s(&row, "id")
            }
            let mut source = Source {
                id: id.into(),
                name: s(&row, "name").into(),
                is_set: b(&row, "isSet"),
                ticks: int(&row, "sourceFrames", int(&row, "last", 0).saturating_add(1)),
                width: u32::try_from(int(&row, "frameWidth", 0))?,
                height: u32::try_from(int(&row, "frameHeight", 0))?,
                ..Default::default()
            };
            source.folders = take_array(&mut row, "folders")?
                .into_iter()
                .map(serde_json::from_value)
                .collect::<std::result::Result<Vec<_>, _>>()?;
            for group in take_array(&mut row, "groups")? {
                let name = group.as_str().context("Invalid layer ID")?;
                let r = rigs
                    .remove(name)
                    .with_context(|| format!("Missing layer {name}"))?;
                let mut layer = read_layer(r, &source, &mut tracks)?;
                if !b(&root, "linearKeyDefaults") {
                    upgrade::unanimated_tracks(&mut layer);
                }
                fields.fill(&mut layer, &d, source.is_set);
                source.layers.push(Arc::new(layer));
            }
            if !row["autoDuration"].is_boolean() && row["followVideo"].is_boolean() {
                row["autoDuration"] = row["followVideo"].clone();
            }
            source.meta = Arc::new(row);
            source.initialize_links();
            d.sources.push(Arc::new(source));
        }
        ensure!(
            rigs.is_empty() && tracks.is_empty(),
            "Unassigned properties or layers. Opening would discard data."
        );
        d.seq = Arc::new(seq);
        d.meta = Arc::new(root);
        d.validate()?;
        Ok((d, revision))
    }
    pub fn encode(&self, revision: u64) -> Result<Value> {
        self.validate()?;
        let mut root = object(&self.meta);
        root["format"] = json!(2);
        root["linearKeyDefaults"] = json!(true);
        root["fps"] = json!(60);
        root["title"] = json!(self.title);
        root["projectId"] = json!(self.id);
        root["revision"] = json!(revision);
        let mut seq = object(&self.seq);
        let mut rigs = vec![];
        let mut tracks = vec![];
        let mut active = vec![];
        let mut unused = vec![];
        let mut shots = vec![];
        for raw in &self.sources {
            let mut copy = raw.as_ref().clone();
            copy.compact_routes()?;
            let sc = &copy;
            let main = active.is_empty() && !sc.is_set;
            let mut row = object(&sc.meta);
            row["autoDuration"] = json!(b(&sc.meta, "autoDuration"));
            row["followVideo"] = row["autoDuration"].clone();
            if s(&row, "id").is_empty() {
                row["id"] = json!(sc.id)
            }
            row["sourceId"] = json!(sc.id);
            row["sourceFrames"] = json!(sc.ticks);
            row["name"] = json!(sc.name);
            row["isSet"] = json!(sc.is_set);
            row["first"] = json!(0);
            row["last"] = json!(sc.ticks - 1);
            row["sourceIn"] = json!(0);
            row["frameWidth"] = json!(sc.width);
            row["frameHeight"] = json!(sc.height);
            row["groups"] = json!(sc.layers.iter().map(|r| &r.id).collect::<Vec<_>>());
            row["folders"] = json!(sc.folders);
            row["folderLayout"] = json!(true);
            row["hierarchyOrder"] = json!(true);
            let names = sc.layers.iter().map(|r| r.id.as_str()).collect::<BTreeSet<_>>();
            for field in ["targets", "feeds"] {
                let mut target = arr(&row, field)
                    .iter()
                    .filter_map(|q| q.as_str().filter(|k| names.contains(k)).map(ToOwned::to_owned))
                    .collect::<Vec<_>>();
                for l in &sc.layers {
                    if !l.effect()
                        && (field == "targets" || matches!(l.kind.as_str(), "camera" | "output"))
                        && !target.contains(&l.id)
                    {
                        target.push(l.id.clone());
                    }
                }
                row[field] = json!(target);
            }
            if main {
                shots.push(json!({"first":0,"last":sc.ticks-1,"name":sc.name}));
                active.push(row)
            } else {
                unused.push(row)
            }
            for l in &sc.layers {
                let mut r = object(&l.meta);
                r["id"] = json!(l.id);
                r["name"] = json!(l.name);
                r["ownerScene"] = json!(sc.id);
                r["space"] = json!(l.space);
                r["assetId"] = json!(l.asset);
                r["folder"] = json!(l.folder);
                r["locked"] = json!(l.locked);
                r["fxOwner"] = json!(l.owner);
                r["unplaced"] = json!(!main);
                r["ranges"] = if main {
                    json!([{"first":0,"last":sc.ticks-1,"cueOffset":0}])
                } else {
                    json!([])
                };
                let media = matches!(l.kind.as_str(), "audio" | "video");
                if media {
                    let mut movie = object_part(&r, "movie");
                    movie["start"] = json!(l.start);
                    movie["length"] = json!(l.length);
                    movie["offset"] = json!(l.offset);
                    movie["speed"] = json!(l.speed);
                    movie["loop"] = json!(l.repeat);
                    r["movie"] = movie;
                } else {
                    r["trim"] =
                        json!({"start":l.start,"length":if l.start==0&&l.length==sc.ticks{0}else{l.length}});
                    r["sceneIn"] = json!(l.offset as i32);
                    r["repeat"] = json!(l.repeat);
                    r["playbackRate"] = json!(l.speed);
                }
                r[if l.kind == "feed" {
                    "sourceCamera"
                } else {
                    "artSource"
                }] = json!(l.source);
                let mut controls = vec![];
                for name in &l.order {
                    let c = l.props.get(name).context("Missing property")?;
                    let mut control = without(object(&c.meta), &["value"]);
                    let t = &c.track;
                    control["group"] = json!(l.id);
                    control["id"] = json!(t.id);
                    control["label"] = json!(c.label);
                    control["kind"] = json!(c.kind);
                    control["min"] = json!(c.min);
                    control["max"] = json!(c.max);
                    control["step"] = json!(c.step);
                    if !control["start"].is_number() {
                        control["start"] = json!(t.initial)
                    }
                    controls.push(control);
                    tracks.push(serde_json::to_value(t)?);
                }
                r["channels"] = Value::Array(controls);
                rigs.push(r);
            }
        }
        seq["title"] = json!(self.title);
        seq["fps"] = json!(60);
        seq["width"] = json!(self.width);
        seq["height"] = json!(self.height);
        seq["outputRate"] = json!(self.rate);
        seq["stage"] = json!("@studio");
        seq["version"] = json!(1);
        seq["preview"] = json!("stage");
        seq["sourceClock"] = json!(true);
        seq["frames"] = json!(self.source("main").map_or(1, |s| s.ticks));
        seq["library"] = Value::Array(self.assets.iter().map(|a| a.as_ref().clone()).collect());
        seq["scenes"] = Value::Array(active);
        seq["unused"] = Value::Array(unused);
        seq["shots"] = Value::Array(shots);
        seq["rigs"] = Value::Array(rigs);
        for k in [
            "layers",
            "textStyles",
            "transitions",
            "layerCuts",
            "libraryFolders",
        ] {
            if seq[k].is_null() {
                seq[k] = json!([])
            }
        }
        if root["marks"].is_null() {
            root["marks"] = json!([])
        }
        root["tracks"] = Value::Array(tracks);
        root["sequence"] = seq;
        Ok(root)
    }
    pub fn save(&self, file: &Path, revision: u64) -> Result<()> {
        let content = self.encode(revision)?;
        let bytes = serde_json::to_vec(&content)?;
        let _ =
            Self::decode(content).context("The new copy failed validation. Keeping the existing save.")?;
        if file.is_file() {
            let previous = file.with_added_extension("bak");
            atomic_write(&previous, &fs::read(file)?)?;
        }
        let pending = self.save_materials(file.parent().context("No project folder")?)?;
        atomic_write(file, &bytes)?;
        pending.commit();
        Ok(())
    }
}

/// Keep canonical native paths for I/O, use familiar paths in the editor.
pub fn display_path(p: &Path) -> String {
    let s = p.to_string_lossy();
    if let Some(host) = s.strip_prefix(r"\\?\UNC\") {
        return format!(r"\\{host}");
    }
    s.strip_prefix(r"\\?\").unwrap_or(&s).to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn new_project_rejects_occupied_and_reserved_names() -> Result<()> {
        let cat = Catalog::load()?;
        let parent = tempfile::tempdir()?;
        let dir = parent.path();
        for invalid in [
            "",
            "..",
            "C:",
            " bad",
            "trailing.",
            "LPT2",
            "aux.mp4",
            "../walk",
            "nul",
            "COM¹.X",
        ] {
            assert!(project_target(dir, invalid).is_err(), "{invalid}");
        }
        fs::create_dir(dir.join("Room"))?;
        let (path, _) = project_new(dir, "Room", &cat)?;
        assert_eq!(path, dir.join("Room/Room.rekala"));
        let original = fs::read(&path)?;
        assert!(project_new(dir, "Room", &cat).is_err());
        assert_eq!(fs::read(&path)?, original);
        let (fresh, _) = project_new(dir, "風", &cat)?;
        assert!(fresh.is_file());
        Ok(())
    }
    #[test]
    fn blank_roundtrip_and_malformed() -> Result<()> {
        let cat = Catalog::load()?;
        let mut d = Project::blank("New");
        d.add_source(&cat, "Main", false, 600)?;
        let encoded = d.encode(7)?;
        let (clone, rev) = Project::decode(encoded.clone())?;
        assert_eq!(rev, 7);
        assert_eq!(clone.encode(rev)?, encoded);
        for v in [
            json!(null),
            json!({}),
            json!({"format":2,"sequence":"a"}),
            json!({"format":2,"projectId":"a","sequence":{"library":[{"path":"../bad.jpg"}]}}),
        ] {
            assert!(Project::decode(v).is_err());
        }
        Ok(())
    }
    #[test]
    #[ignore = "requires local copies of the four reference projects"]
    fn shipped_demos() -> Result<()> {
        for name in ["Weekend", "Postcard", "Road Trip", "Mixtape"] {
            let path = project_file(&Path::new("work/samples").join(name))?;
            let (p, rev) = Project::open(&path).with_context(|| name.to_string())?;
            let encoded = p.encode(rev)?;
            let (other, rev2) = Project::decode(encoded.clone())?;
            ensure!(other.encode(rev2)? == encoded, "Round trip changed {name}");
            println!(
                "{name}  {} scenes, {} layers, {} assets",
                p.sources.len(),
                p.sources.iter().map(|x| x.layers.len()).sum::<usize>(),
                p.assets.len()
            );
        }
        Ok(())
    }
}
