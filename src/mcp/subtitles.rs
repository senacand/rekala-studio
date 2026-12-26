// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::captions::{self, Timing};
use std::{fs, io::Write};

pub(super) fn handle(e: &mut Editor, a: &Value) -> Result<Value> {
    let op = s(a, "op");
    let q = if !s(a, "source").is_empty() {
        scope::Scope::resolve(&e.project, s(a, "source"))?
    } else {
        scope::Scope::current(e)?
    };
    let lo = q.local(q.first);
    let hi = q.local(q.last);
    let sc = e.project.source(&q.source).context("Choose a Scene")?;
    match op {
        "list_captions" => {
            let query = s(a, "query").to_lowercase();
            let offset = int(a, "offset", 0).max(0) as usize;
            let limit = int(a, "limit", 60).clamp(1, 128) as usize;
            let rows=captions::list(sc,s(a,"mode")=="all").into_iter().filter_map(|(id,c)|{
                if c.last<lo||c.first>hi||!c.text.to_lowercase().contains(&query){return None}
                Some(json!({"group":id,"first":lo.max(c.first)+q.origin,"last":hi.min(c.last)+q.origin,"words":c.text.replace('|',"\n"),
                    "caption":sc.layer(&id).is_some_and(|r|b(&r.meta,"caption"))}))
            }).collect::<Vec<_>>();
            Ok(
                json!({"source":q.path,"first":q.first,"last":q.last,"ticksPerSecond":60,"count":rows.len(),
                "rows":rows.iter().skip(offset).take(limit).collect::<Vec<_>>(),"next":if offset+limit<rows.len(){(offset+limit)as i64}else{-1}}),
            )
        }
        "import_captions" => {
            let file = resolve(&e.root, s(a, "path"))?;
            ensure!(
                q.path == scope::Scope::current(e)?.path,
                "Open the target Scene before importing captions"
            );
            let timing = match s(a, "mode") {
                "scene" => Timing::Scene,
                "playhead" => Timing::Playhead(int(a, "frame", e.focus.time)),
                "project" => Timing::Project,
                "extend" => Timing::Extend,
                _ => bail!("Use project, scene, playhead or extend timing"),
            };
            let ids = e.import_cues(&captions::from_file(&file)?, timing, false)?;
            Ok(json!({"group":ids.first(),"count":ids.len(),"members":ids}))
        }
        "edit_captions" => {
            let ids = members(a)?;
            let edit = match s(a, "action") {
                "mark" => captions::Edit::Mark(true),
                "unmark" => captions::Edit::Mark(false),
                "shift" => captions::Edit::Shift(int(a, "offset", 0)),
                "replace" => captions::Edit::Replace {
                    find: s(a, "query"),
                    with: s(a, "content"),
                },
                _ => bail!("Unknown caption action"),
            };
            e.edit_captions(&ids, edit)?;
            Ok(json!({"group":ids.first(),"count":ids.len(),"members":ids}))
        }
        "export_captions" => {
            let kind = s(a, "kind");
            let cues = captions::visible(
                &e.project,
                sc,
                lo,
                hi,
                a["includeChildren"].as_bool().unwrap_or(true),
            )?;
            let text = captions::encode(&cues, kind)?;
            let dir = e.root.join("exports");
            fs::create_dir_all(&dir)?;
            ensure!(
                dir.is_dir()
                    && !dir.is_symlink()
                    && dir.canonicalize()?.parent() == Some(e.root.canonicalize()?.as_path()),
                "Use a local exports folder"
            );
            let file = dir.join(format!(
                "{} - {}-{}.{kind}",
                slug(&e.project.title),
                slug(&sc.name),
                uid("cc")
            ));
            let mut out = fs::File::create_new(&file)?;
            out.write_all(text.as_bytes())?;
            out.sync_all()?;
            Ok(json!({"format":kind,"count":cues.len(),"output":display_path(&file)}))
        }
        _ => bail!("Unknown caption operation"),
    }
}
