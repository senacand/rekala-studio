// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::{
    extensions,
    library::Imports,
    media::{VideoImport, links},
};

fn project_entry(root: &Path, path: &str) -> Result<PathBuf> {
    for part in path.split(['/', '\\']) {
        ensure!(
            !part.starts_with('.')
                && !part.ends_with([' ', '.'])
                && !part.contains(['<', '>', '"', '|', '?', '*'])
                && !part.chars().any(char::is_control),
            "Choose a visible project file or folder"
        );
    }
    let mut current = root.to_owned();
    for part in relative(path)?.components() {
        current.push(part);
        crate::profile::check(&current)?;
    }
    let entry = current.canonicalize().context("Project path does not exist")?;
    ensure!(
        entry.starts_with(root.canonicalize()?),
        "Choose a path in the project"
    );
    Ok(entry)
}
fn project_media(root: &Path, path: &str) -> Result<PathBuf> {
    let entry = project_entry(root, path)?;
    ensure!(entry.is_file(), "Choose a project file");
    Ok(entry)
}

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
            if crate::media::recoverable(&item) {
                item["mediaState"] = json!(match e.project.media_state(&e.root, &item) {
                    crate::media::MediaState::Ready => "ready",
                    crate::media::MediaState::Offline => "offline",
                    crate::media::MediaState::Changed => "changed",
                });
            }
            if s(&item, "kind") == "video" {
                item["storage"] = json!(if links::external(&item) {
                    "linked"
                } else {
                    "project"
                });
                item["fileName"] = json!(links::file_label(&item).rsplit(['/', '\\']).next());

                if let Some(map) = item.as_object_mut() {
                    for key in ["videoLink", "videoSample", "videoStamp"] {
                        map.remove(key);
                    }
                }
            }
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
            let permitted = !extensions::scripted(&item)
                || (item["mediaState"] == "ready" && e.project.grants.allowed(&e.root, &item));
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
    json!({"assets":assets,"workspace":e.is_open(),"videoImport":if e.video_import==VideoImport::Link {"link"}else{"copy"},"folders":e.project.collections("assets"),"musicGuide":guide,"soundtrack":path})
}
pub fn handle(queue: &mut Imports, e: &mut Editor, a: &Value) -> Result<Value> {
    let root = e.root.clone();
    let id = match s(a, "op") {
        "list_assets" => return Ok(library(e)),
        "import_asset" => {
            let path = project_media(&root, s(a, "path"))?;
            let mode = match s(a, "storage") {
                "" => e.video_import,
                "link" => VideoImport::Link,
                "copy" => VideoImport::Copy,
                _ => bail!("Use link or copy for video storage"),
            };
            if b(a, "background") {
                queue.project_import(e, path, mode)?
            } else {
                e.edit("Import asset", |p, _, _| {
                    let origin = crate::media::changes::Origin::Project;
                    origin.check(&root, &path)?;
                    let file = crate::media::prepare(&path, &root, mode, &|_| Ok(()))?;
                    origin.check(&root, &path)?;
                    ensure!(file.original.is_none(), "Choose a project file");
                    file.register(p, &root)
                })?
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
                "place" if e.project.asset(id).is_some_and(|v| s(v, "kind") == "video") => {
                    e.insert_footage(id, Some(e.focus.time))?
                }
                "place" => e.place_asset(id, e.focus.time, false)?,
                "collect" => queue.collect(e, Some(id))?,
                "collect_all" => queue.collect(e, None)?,
                "relink" => queue.agent_relink(e, id, Some(project_media(&root, s(a, "path"))?))?,
                "find_missing" => queue.agent_find_missing(e, project_entry(&root, s(a, "path"))?)?,
                "review_video" => queue.agent_relink(e, id, None)?,
                "use_replacement" => {
                    ensure!(b(a, "confirmed"), "Review replacement and confirm the change");
                    let ticket = s(a, "ticket");
                    queue.agent_confirm(ticket, id)?;
                    ticket.into()
                }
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
    if b(a, "background") || (queue.active() && id == queue.ticket) {
        queue.report(&mut out);
    }
    Ok(out)
}
#[cfg(test)]
mod tests {
    use super::*;

    fn wait(q: &mut Imports, e: &mut Editor, state: &str) -> Result<()> {
        let until = Instant::now() + Duration::from_secs(8);
        while q.active() && q.review().is_none() {
            q.poll(e);
            ensure!(Instant::now() < until, "Media worker timed out");
            std::thread::sleep(Duration::from_millis(2));
        }
        ensure!(
            q.state == state,
            "Expected {state}, got {} · {}",
            q.state,
            q.failure
        );
        Ok(())
    }

    #[test]
    fn recovery_requires_own_ticket_and_visible_project_files() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let mut e = Editor::empty(Arc::new(Catalog::load()?));
        e.create(tmp.path(), "Repair")?;
        let mut q = Imports::default();
        let folder = e.root.join("Backups");
        std::fs::create_dir(&folder)?;
        let original = folder.join("still.png");
        let changed = e.root.join("new.png");
        image::RgbaImage::new(32, 48).save(&original)?;
        image::RgbaImage::new(48, 32).save(&changed)?;
        let created = handle(
            &mut q,
            &mut e,
            &json!({"op":"import_asset","path":"Backups/still.png"}),
        )?;
        let id = s(&created, "group");
        let path = resolve(&e.root, s(&created, "path"))?;
        std::fs::remove_file(&path)?;
        assert_eq!(library(&e)["assets"][0]["mediaState"], "offline");
        let action = |kind: &str| json!({"op":"edit_asset","action":kind});
        for file in [".private", "../folder", "Backups/../Backups"] {
            let mut args = action("find_missing");
            args["path"] = json!(file);
            assert!(handle(&mut q, &mut e, &args).is_err());
        }
        let mut folder_query = action("find_missing");
        folder_query["path"] = json!("Backups");
        handle(&mut q, &mut e, &folder_query)?;
        wait(&mut q, &mut e, "done")?;
        assert_eq!(library(&e)["assets"][0]["mediaState"], "ready");
        let confirm = |ticket: &str, who: &str, flag: bool| {
            json!({
                "op":"edit_asset", "action":"use_replacement", "ticket":ticket, "asset":who, "confirmed":flag
            })
        };
        let local = q.relink(&e, id, changed)?;
        wait(&mut q, &mut e, "confirm")?;
        assert!(handle(&mut q, &mut e, &confirm(&local, id, true)).is_err());
        q.cancel(&local)?;
        let res = handle(
            &mut q,
            &mut e,
            &json!({"op":"edit_asset","action":"relink","asset":id,"path":"new.png"}),
        )?;
        let ticket = s(&res, "group");
        wait(&mut q, &mut e, "confirm")?;
        let mut ctx = json!({});
        q.report(&mut ctx);
        assert_eq!(ctx["replacement"]["new"]["file"], "new.png");
        assert!(!ctx.to_string().contains("Backups"));
        assert!(
            !ctx["replacement"]
                .as_object()
                .context("Details")?
                .contains_key("previewPath")
        );
        for args in [
            confirm(&local, id, true),
            confirm(ticket, "other", true),
            confirm(ticket, id, false),
        ] {
            assert!(handle(&mut q, &mut e, &args).is_err());
        }
        handle(&mut q, &mut e, &confirm(ticket, id, true))?;
        wait(&mut q, &mut e, "done")?;
        assert_eq!(library(&e)["assets"][0]["width"], 48);
        assert!(handle(&mut q, &mut e, &confirm(ticket, id, true)).is_err());
        Ok(())
    }
}
