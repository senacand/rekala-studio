// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::composition::open_focus;

fn name_or<'a>(a: &'a Value, default: &'a str) -> &'a str {
    let title = s(a, "name").trim();
    if title.is_empty() { default } else { title }
}
fn shape(a: &Value) -> Result<[u32; 2]> {
    let read = |k| u32::try_from(int(a, k, 0)).context("Dimensions must be positive");
    Ok([read("width")?, read("height")?])
}
fn length(sc: &mut Source, duration: i32, auto: bool) -> Result<()> {
    sc.resize(duration)?;
    Arc::make_mut(&mut sc.meta)["autoDuration"] = json!(auto);
    Ok(())
}
fn place(p: &mut Project, c: &Catalog, f: &mut Focus, a: &Value, kind: &str, start: i32) -> Result<String> {
    let sc = p.source(&f.source).context("Select a scene")?;
    let mut l = p.create_layer(c, sc, kind, s(a, "name"), s(a, "asset"), s(a, "source"))?;
    let offset = int(a, "sourceIn", 0);
    let available = if kind == "set" {
        (sc.ticks - start).max(1)
    } else {
        l.length.saturating_sub(offset)
    };
    let span = int(a, "duration", available);
    ensure!(
        offset >= 0
            && (1..=MAX_TICKS).contains(&span)
            && (kind == "set" || span <= available)
            && start.saturating_add(span) > 0,
        "Placement exceeds the available source"
    );
    l.start = start;
    l.offset = offset as f64;
    l.length = span;
    let id = l.id.clone();
    let sc = p.source_mut(&f.source)?;
    sc.extend_for(l.end())?;
    sc.insert_picture(l);
    f.select(vec![id.clone()]);
    Ok(id)
}
pub(super) fn format(e: &mut Editor, a: &Value) -> Result<Value> {
    let [w, h] = if s(a, "op") == "set_project_format" {
        shape(a)?
    } else {
        let [x, y]: [u32; 2] = match s(a, "kind") {
            "portrait" => [9, 16],
            "landscape" => [16, 9],
            "square" => [1, 1],
            "4:5" => [4, 5],
            "4:3" => [4, 3],
            "3:4" => [3, 4],
            "21:9" => [21, 9],
            _ => bail!("Unknown frame shape"),
        };
        let factor = (e.project.width.max(e.project.height) / x.max(y) / 2).max(1) * 2;
        [factor * x, factor * y]
    };
    ensure!(
        [w, h]
            .iter()
            .all(|n| (64..=4096).contains(n) && n.is_multiple_of(2)),
        "Use even dimensions from 64 to 4096"
    );
    let rate = a
        .get("fps")
        .and_then(Value::as_f64)
        .map(Rate::code)
        .transpose()?
        .unwrap_or(e.project.rate);
    e.edit("Change project format", |p, _, _| {
        p.width = w;
        p.height = h;
        p.rate = rate;
        Ok(())
    })?;
    Ok(json!({"width":w,"height":h,"fps":Rate::from_code(rate)?.fps()}))
}
pub(super) fn source(e: &mut Editor, a: &Value) -> Result<Value> {
    let action = s(a, "action");
    let current = s(a, "op") == "edit_scene";
    let id = if current || s(a, "source").is_empty() {
        e.focus.source.clone()
    } else {
        s(a, "source").into()
    };
    let [w, h] = shape(a)?;
    let key = e.edit("Edit scene", |p, f, c| {
        if matches!(action, "create" | "create_set" | "append" | "add") {
            let set = action == "create_set";
            let title = name_or(a, if set { "New Set" } else { "New Scene" });
            let child = if action == "create" && !s(a, "source").is_empty() {
                Some(p.source(&id).context("Missing scene")?.clone()) /* snapshot for linked trim */
            } else {
                None
            };
            let offset = int(a, "sourceIn", 0);
            let ticks = int(
                a,
                "duration",
                child
                    .as_ref()
                    .map_or(if set { 240 } else { 300 }, |l| l.ticks.saturating_sub(offset)),
            );
            if action == "add" && crate::documents::pristine(p) {
                let id = p.claim_starter(title, a.get("duration").map(|_| ticks), [w, h])?;
                open_focus(f, &id, false);
                return Ok(id);
            }
            if action == "add"
                && s(&p.meta, "starterScene") == f.source
                && p.sources.len() == 1
                && p.source(&f.source).is_some_and(|sc| {
                    sc.layers
                        .iter()
                        .all(|l| matches!(l.kind.as_str(), "audio" | "output"))
                })
            {
                let active = p.source_mut(&f.source)?;
                active.name = title.to_owned();
                if a.get("duration").is_some() {
                    length(active, ticks, false)?;
                }
                return Ok(active.id.clone());
            }
            if action == "append" {
                return p.append_scene(c, f, title, ticks, [w, h]);
            }
            let next = if set {
                p.add_source(c, title, true, ticks)?
            } else {
                p.new_scene(
                    c,
                    title,
                    ticks,
                    [w, h],
                    child.as_ref().map(|src| (src.id.as_str(), offset)),
                )?
                .0
            };
            if action == "add" {
                open_focus(f, &next, false);
            }
            return Ok(next);
        }
        let sid = p.source(&id).context("Missing source")?.id.clone();
        match action {
            "rename" => {
                let name = s(a, "name").trim();
                ensure!(valid_name(name), "Choose a scene name");
                p.source_mut(&sid)?.name = name.into();
            }
            "duration" | "fit" | "resize" => {
                let ticks = if action == "fit" {
                    p.fit_source(&sid)?
                } else {
                    int(a, "duration", 0)
                };
                p.set_duration(&sid, ticks, false)?;
            }
            "canvas" => p.source_mut(&sid)?.set_canvas(w, h)?,
            "forget" => {
                p.remove_source(&sid)?;
                if f.source == sid || f.parents.iter().any(|v| v.source == sid) {
                    open_focus(f, &p.source("main").context("No main scene")?.id, false);
                }
            }
            _ => bail!("Unknown source operation"),
        }
        Ok(sid)
    })?;
    let source = if action == "append" {
        &e.scene()?.layer(&key).context("Missing linked clip")?.source
    } else {
        &key
    };
    Ok(json!({"group":key,"source":source,"scene":e.focus.source}))
}
pub(super) fn layer(e: &mut Editor, a: &Value) -> Result<Value> {
    let id = group(e, a).to_string();
    let action = s(a, "action");
    let source = s(a, "source");
    let pair = e.edit("Scene placement", |p, f, c| {
        let sid = f.source.clone();
        let time = f.time;
        let name = s(a, "name");
        match action {
            "create" | "extract_set" => {
                let set = action == "extract_set";
                let ids = members(a)?;
                let (new, placement) = p.extract(
                    c,
                    &sid,
                    &ids,
                    name_or(a, if set { "New Set" } else { "New Scene" }),
                    set,
                    b(a, "includeWorld"),
                )?;
                f.select(vec![placement.clone()]);
                Ok((placement, new))
            }
            "place_set" | "place" => Ok((
                place(
                    p,
                    c,
                    f,
                    a,
                    if action == "place" { "scene" } else { "set" },
                    int(a, "start", time),
                )?,
                source.to_string(),
            )),
            "independent" => {
                let l = p
                    .source(&sid)
                    .and_then(|sc| sc.layer(&id))
                    .context("Select a placement")?;
                l.editable()?;
                ensure!(
                    matches!(l.kind.as_str(), "scene" | "set"),
                    "Use a Scene or Set placement"
                );
                let from = l.source.clone();
                let next = p.duplicate_source(&from, name)?;
                let sc = p.source_mut(&sid)?;
                sc.layer_mut(&id)?.source = next.clone();
                for item in &mut sc.layers {
                    if s(crate::audio::settings(item), "link") == id && item.source == from {
                        Arc::make_mut(item).source = next.clone();
                    }
                }
                Ok((id, next))
            }
            "texture" | "unmap" => {
                let target = (action == "texture").then_some(source);
                let timing = crate::screens::ScreenTime {
                    start: int(a, "start", 0),
                    length: int(a, "duration", 0),
                    source_in: int(a, "sourceIn", 0),
                };
                p.scene_texture(&sid, &id, target, timing)?;
                Ok((id, target.unwrap_or_default().to_owned()))
            }
            "timing" => {
                let key = p
                    .source(&sid)
                    .and_then(|sc| sc.layer(&id))
                    .filter(|l| l.kind == "scene")
                    .context("Use a scene placement")?
                    .source
                    .clone();
                let limit = p.source(&key).context("Missing scene")?.ticks;
                let start = int(a, "start", 0);
                let span = int(a, "duration", 0);
                let offset = int(a, "sourceIn", 0);
                ensure!(
                    span > 0
                        && offset >= 0
                        && offset.saturating_add(span) <= limit
                        && start.saturating_add(span) > 0,
                    "Placement is outside the source"
                );
                let sc = p.source_mut(&sid)?;
                for g in sc.related(std::slice::from_ref(&id), false)? {
                    let l = sc.layer_mut(&g)?;
                    l.editable()?;
                    l.start = start;
                    l.length = span;
                    l.offset = f64::from(offset);
                }
                sc.extend_for(start.saturating_add(span))?;
                p.resync_cuts();
                Ok((id, key))
            }
            _ => bail!("Unknown placement edit"),
        }
    })?;
    Ok(json!({"group":pair.0,"source":pair.1}))
}
pub(super) fn clips(e: &mut Editor, a: &Value) -> Result<Value> {
    let action = s(a, "action");
    let group = group(e, a).to_string();
    let offset = int(a, "offset", 0);
    let edited = e.edit("Edit clips", |p, f, lib| {
        let sid = f.source.clone();
        let sc = p.source(&sid).context("Select a scene")?;
        let at = int(a, "frame", f.time);
        if action == "insert" || action == "append" {
            let start = if action == "append" {
                sc.sequence_end()
            } else {
                int(a, "start", at)
            };
            let kind = if s(a, "asset").is_empty() {
                "scene"
            } else {
                "video"
            };
            return Ok(vec![place(p, lib, f, a, kind, start)?]);
        }
        if matches!(action, "auto_length" | "fixed_length") {
            ensure!(
                f.parents.is_empty(),
                "Open this source by itself to change its duration"
            );
            let len = if action == "auto_length" {
                p.fit_source(&sid).unwrap_or(sc.ticks)
            } else {
                sc.ticks
            };
            p.set_duration(&sid, len, action == "auto_length")?;
            return Ok(vec![sid]);
        }
        let ids = if action == "split_all" {
            sc.split_candidates(at)
        } else if a.get("members").is_some() {
            members(a)?
        } else {
            vec![group.clone()]
        };
        if matches!(action, "split_all" | "split_selected") {
            let tails = p.split(&sid, &ids, at)?;
            f.select(tails.clone());
            return Ok(tails);
        }
        use crate::timeline::{Edge, SequenceEdit, TimingEdit};
        let start = int(a, "start", at);
        match action {
            "move" => p.edit_timing(&sid, &ids, TimingEdit::MoveBy(offset))?,
            "slip" => p.edit_timing(&sid, &ids, TimingEdit::Slip(offset))?,
            "trim_start" | "trim_end" => {
                let edge = if action == "trim_start" {
                    Edge::Left
                } else {
                    Edge::Right
                };
                let edit = if a.get("offset").is_some() {
                    ensure!(
                        offset != 0,
                        "Use a nonzero offset or omit it to trim to the playhead"
                    );
                    TimingEdit::TrimBy(edge, offset)
                } else {
                    TimingEdit::TrimTo(edge, at)
                };
                p.edit_timing(&sid, &ids, edit)?;
            }
            "roll" => p.edit_sequence(&sid, SequenceEdit::Roll { right: &group, start })?,
            "close_gaps" => p.edit_sequence(&sid, SequenceEdit::CloseGaps)?,
            "reorder" => p.edit_sequence(&sid, SequenceEdit::Reorder { clip: &group, start })?,
            _ => bail!("Unknown sequence edit"),
        }
        Ok(ids)
    })?;
    Ok(json!({"members":edited,"groups":edited,"group":edited.first()}))
}
