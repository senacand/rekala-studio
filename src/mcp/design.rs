// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::timeline::Cut;
pub(super) fn handle(e: &mut Editor, a: &Value) -> Result<Value> {
    let at = int(a, "frame", e.focus.time);
    let action = s(a, "action");
    let op = s(a, "op");
    let code = s(a, "source");
    let kind = s(a, "kind");
    let mut id = group(e, a).to_owned();
    match op {
        "list_fonts" => {
            return Ok(
                json!({"default":crate::appearance::DEFAULT_FACE,"defaultFamily":crate::appearance::DEFAULT_FACE,"installed":crate::appearance::installed_fonts(),
            "project":e.project.assets.iter().filter(|v|s(v,"kind")=="font").map(|v|json!({"id":s(v,"id"),"name":s(v,"name")})).collect::<Vec<_>>()}),
            );
        }
        "list_text_styles" => {
            let query = s(a, "query").to_lowercase();
            let start = int(a, "offset", 0).max(0) as usize;
            let limit = int(a, "limit", 64).clamp(1, 64) as usize;
            let mut all = e.project.style_items(&e.lib);
            all.retain(|v| {
                (code.is_empty() || s(v, "id") == code)
                    && ["title", "category", "family", "id"]
                        .into_iter()
                        .any(|k| s(v, k).to_lowercase().contains(&query))
            });
            let total = all.len();
            let items = all
                .into_iter()
                .skip(start)
                .take(limit)
                .map(|mut item| {
                    if code.is_empty()
                        && let Some(m) = item.as_object_mut()
                    {
                        m.remove("values");
                        m.remove("fields");
                    } else if let Some(values) = item["values"].as_object() {
                        let keys = values.keys().cloned().collect::<Vec<_>>();
                        let nums = values.values().cloned().collect::<Vec<_>>();
                        item["fields"] = json!(keys);
                        item["values"] = json!(nums);
                    }
                    item
                })
                .collect::<Vec<_>>();
            return Ok(
                json!({"styles":items,"total":total,"next":if start+limit<total{(start+limit)as i64}else{-1}}),
            );
        }
        "list_transitions" => return e.scene()?.transition_info(&e.project, &e.lib),
        "set_transition" | "set_layer_transition" => {
            let mut c = if op == "set_transition" {
                e.scene()?
                    .joins()
                    .get(int(a, "edge", -1) as usize)
                    .context("Choose a valid edge")?
                    .clone()
            } else {
                Cut {
                    outgoing: s(a, "outgoing").into(),
                    incoming: s(a, "incoming").into(),
                    ..Default::default()
                }
            };
            c.kind = kind.into();
            c.align = int(a, "align", 0);
            c.smooth = a["smooth"].as_bool().unwrap_or(true);
            c.settings = arr(a, "settings").to_vec();
            c.asset_id = s(a, "asset").into();
            let changed = e.edit("Transition", |p, f, lib| {
                p.transition(&f.source, lib, c, int(a, "duration", 30))
            })?;
            return Ok(json!({"transition":changed}));
        }
        _ => (),
    }
    let [w, h] = e.scene()?.dimensions(&e.project);
    let aspect = f64::from(w) / f64::from(h.max(1));
    let mut info = json!({});
    let label = match op {
        "edit_text_style" => "Text style",
        "apply_grade" => "Color grade",
        "set_font" => "Font",
        "set_material" => "Rekala Look",
        _ => "Motion preset",
    };
    e.edit(label, |p, f, lib| {
        match op {
            "set_material" | "set_font" => {
                let key = s(a, "asset");
                let v = if key.is_empty() {
                    None
                } else {
                    Some(p.asset(key).context("Import this asset first")?.clone())
                };
                let row = p.source_mut(&f.source)?.layer_mut(&id)?;
                if op == "set_material" {
                    row.set_material(v.as_ref())?;
                } else {
                    row.set_face(v.as_ref(), s(a, "family"))?;
                }
            }
            "apply_motion" => {
                let frames = arr(a, "frames")
                    .iter()
                    .map(|v| {
                        v.as_i64()
                            .and_then(|n| i32::try_from(n).ok())
                            .context("Expected a frame number")
                    })
                    .collect::<Result<Vec<_>>>()?;
                p.source_mut(&f.source)?.layer_mut(&id)?.timed_motion(
                    lib,
                    kind,
                    at,
                    int(a, "duration", 0),
                    aspect,
                    &frames,
                )?;
            }
            "apply_grade" => p.source_mut(&f.source)?.layer_mut(&id)?.grade(lib, code, at)?,
            "edit_text_style" => match action {
                "apply" | "add" => {
                    let style = p.style(lib, code)?.clone();
                    let ids;
                    if action == "add" {
                        let sc = p.source(&f.source).context("No scene")?;
                        let mut l = p.create_layer(lib, sc, "text", "Title", "", "")?;
                        if a.get("content").is_some() {
                            l.set_text("text", s(a, "content"))?;
                        }
                        id = l.id.clone();
                        ids = vec![id.clone()];
                        p.source_mut(&f.source)?.insert(l);
                        f.select(ids.clone());
                    } else {
                        ids = if a.get("members").is_some() {
                            members(a)?
                        } else {
                            vec![id.clone()]
                        };
                    }
                    let sc = p.source_mut(&f.source)?;
                    for k in &ids {
                        sc.layer_mut(k)?.apply_style(&style, at, b(a, "keepFont"))?;
                    }
                    info["members"] = json!(ids);
                }
                "save" => {
                    let style = p
                        .source_mut(&f.source)?
                        .layer_mut(&id)?
                        .capture_style(at, s(a, "name"))?;
                    id = s(&style, "id").to_string();
                    info["source"] = style["id"].clone();
                    p.save_style(style);
                }
                "rename" | "remove" => p.change_style(code, (action == "rename").then_some(s(a, "name")))?,
                _ => bail!("Unknown text style action"),
            },
            _ => bail!("Unknown appearance action"),
        }
        Ok(())
    })?;
    info["group"] = json!(id);
    Ok(info)
}

pub(super) fn effects(e: &Editor, args: &Value) -> Result<Value> {
    let kind = s(args, "kind");
    let mut rows = vec![];
    for item in e.lib.all("effects") {
        if !kind.is_empty() && s(item, "id") != kind {
            continue;
        }
        let mut entry = item.clone();
        entry["kind"] = entry["id"].clone();
        entry["label"] = entry["name"].clone();
        entry["enabled"] = json!(true);
        entry["parameters"] = entry
            .as_object_mut()
            .and_then(|o| o.remove("params"))
            .unwrap_or_else(|| json!([]));
        rows.push(entry);
    }
    for asset in &e.project.assets {
        if !kind.is_empty() && s(asset, "id") != kind {
            continue;
        }
        let lut = s(asset, "kind") == "lut";
        if lut || s(asset, "scriptType") == "effect" {
            let category = if lut { "LUTs" } else { "Scripts" };
            let params = if lut {
                json!([{"id":"strength","min":0,"max":1,"value":1}])
            } else {
                asset["parameters"].clone()
            };
            rows.push(json!({"kind":asset["id"],"id":asset["id"],"name":asset["name"],"label":asset["name"],"parameters":params,"enabled":lut||!crate::extensions::scripted(asset)||e.project.grants.allowed(&e.root,asset),"category":category}));
        }
    }
    ensure!(!rows.is_empty(), "Unknown effect");
    for row in &mut rows {
        row["controls"] = json!(arr(row, "parameters").len());
    }
    Ok(
        json!({"workspace":true,"effects":rows,"colorPresets":e.lib.all("grades").iter().map(|v|s(v,"id")).collect::<Vec<_>>()}),
    )
}
