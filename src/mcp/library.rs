// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::{extensions, library::Imports};

pub fn library(e: &Editor) -> Value {
    let assets = e
        .project
        .assets
        .iter()
        .map(|item| {
            // Directory responses describe rigs by size. Keep their full bone and shape lists out of the agent's context.
            let Some(fields) = item.as_object() else {
                return Value::Null;
            };
            let mut item = Value::Object(
                fields
                    .iter()
                    .filter(|(key, _)| {
                        !matches!(
                            key.as_str(),
                            "joints" | "morphs" | "parents" | "materialSlots" | "surfaceInputs" | "material"
                        )
                    })
                    .map(|(key, v)| (key.clone(), v.clone()))
                    .collect(),
            );
            let id = s(&item, "id").to_owned();
            if s(&item, "kind") == "model" {
                item["slotCount"] = json!(
                    fields
                        .get("materialSlots")
                        .and_then(Value::as_array)
                        .map_or(0, Vec::len)
                );
            }
            if s(&item, "kind") == "material" {
                item["shader"] = fields
                    .get("material")
                    .map(|m| m["shader"].clone())
                    .unwrap_or_default();
            }
            item["uses"] = json!(e.project.uses(&id));
            item["timeDependent"] = json!(
                s(&item, "kind") == "video" || s(&item, "kind") == "script" && !b(&item, "parametersOnly")
            );
            let permitted = !extensions::scripted(&item) || e.project.grants.allowed(&e.root, &item);
            item["enabled"] = json!(permitted);
            item["trusted"] = json!(permitted);
            for (key, short, count) in [
                ("joints", "bones", "jointCount"),
                ("morphs", "shapes", "shapeCount"),
            ] {
                let n = fields
                    .get(key)
                    .and_then(Value::as_array)
                    .map_or_else(|| int(&item, short, 0).max(0) as usize, Vec::len);
                item[count] = json!(n);
                item[short] = json!(n);
            }
            item["description"] = json!(s(&item, "about"));
            let streams = crate::clips::streams(&item);
            item["streamCount"] = json!(streams);
            item["hasSound"] = json!(streams > 0);
            if let Some(m) = item.as_object_mut() {
                for field in ["gpu", "hasAlpha"] {
                    m.entry(field).or_insert(json!(false));
                }
                for field in ["width", "height", "frames", "sourceFps"] {
                    m.entry(field).or_insert(json!(0));
                }
                for field in ["scriptType", "videoCodec"] {
                    m.entry(field).or_insert(json!(""));
                }
                for field in ["parameters", "streams"] {
                    m.entry(field).or_insert(json!([]));
                }
            }
            item
        })
        .collect::<Vec<_>>();
    let guide = crate::audio::guide(&e.project, &e.focus).map(|(l, _)| &l.asset);
    let path = guide
        .and_then(|id| e.project.asset(id))
        .map(|item| s(item, "path"));
    json!({"assets":assets,"workspace":e.is_open(),"folders":e.project.collections("assets"),"musicGuide":guide,"soundtrack":path})
}
pub fn handle(queue: &mut Imports, e: &mut Editor, a: &Value) -> Result<Value> {
    let root = e.root.clone();
    let id = match s(a, "op") {
        "list_assets" => return Ok(library(e)),
        "import_asset" => {
            let path = s(a, "path");
            let mut current = root.clone();
            for part in relative(path)?.components() {
                current.push(part);
                ensure!(!current.is_symlink(), "Choose a project file without links");
            }
            let path = resolve(&root, path)?;
            if b(a, "background") {
                queue.start(e, vec![path])?
            } else {
                e.edit("Import asset", |p, _, _| p.import_asset(&path, &root))?
            }
        }
        "cancel_import" => {
            queue.cancel(s(a, "group"))?;
            s(a, "group").into()
        }
        "create_script" => match s(a, "language") {
            "" | "python" => e.edit("Create Scripted Object", |p, _, _| {
                p.create_script(&root, s(a, "kind"), s(a, "name"))
            })?,
            "wgsl" => e.edit("Create Rekala Look", |p, _, _| {
                p.create_look(&root, s(a, "kind"), s(a, "name"))
            })?,
            _ => bail!("Choose python or wgsl"),
        },
        "edit_asset" => {
            let id = s(a, "asset");
            match s(a, "action") {
                "place" => e.place_asset(id, e.focus.time, false)?,
                "place_3d" => e.place_asset(id, e.focus.time, true)?,
                "forget" => {
                    e.forget_asset(id)?;
                    id.into()
                }
                "reload" => {
                    e.reload_asset(id)?;
                    id.into()
                }
                _ => bail!("Choose a library action"),
            }
        }
        _ => bail!("Unknown library action"),
    };
    let mut out = json!({"group":id});
    if let Some(asset) = e.project.asset(&id) {
        out["path"] = json!(s(asset, "path"));
    }
    if b(a, "background") {
        queue.report(&mut out);
    }
    Ok(out)
}
