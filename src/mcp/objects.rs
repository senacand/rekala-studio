// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::{folders::Request, spatial::Change};
use glam::DVec3;

fn arrange(l: &mut Layer, a: &Value, time: i32, ratio: f64, lib: &Catalog) -> Result<()> {
    let action = s(a, "action");
    l.editable()?;
    match action {
        "crop" => l.crop(
            time,
            serde_json::from_value(a["points"].clone()).context("Pass [left, top, right, bottom]")?,
        ),
        "uncrop" => l.crop(time, [0., 0., 1., 1.]),
        "color" | "backing" => {
            let code = s(a, "content")
                .strip_prefix('#')
                .filter(|x| x.len() == 6)
                .context("Use #RRGGBB")?;
            let value = u32::from_str_radix(code, 16)?;
            let names = if action == "color" {
                ["r", "g", "b"]
            } else {
                ["boxR", "boxG", "boxB"]
            };
            for (k, shift) in names.into_iter().zip([16u32, 8, 0]) {
                l.set(k, time, f64::from((value >> shift) & 255) / 255.)?;
            }
            if action == "backing" && l.v("plate", time, 0.) == 0. {
                l.set("plate", time, 1.)?;
            }
            Ok(())
        }
        "clean" | "subtitle" | "punch" | "label" | "paper" => {
            l.style(lib.entry("styles", action).context("Unknown text style")?, time)
        }
        "fit" | "fill" | "flipX" | "flipY" | "center" | "level" => l.adjust_layout(time, action, ratio),
        _ => bail!("Unknown layout command"),
    }
}

pub(super) fn edit(e: &mut Editor, a: &Value) -> Result<Value> {
    let op = s(a, "op");
    let mode = s(a, "mode");
    let action = s(a, "action");
    let id = if op == "set_layer" {
        s(a, "layer")
    } else {
        s(a, "group")
    };
    let t = int(a, "frame", e.focus.time);
    let mut ids = if a.get("members").is_some() {
        members(a)?
    } else {
        vec![]
    };
    let target = s(a, "source");
    let sid = if op == "copy_objects" && !target.is_empty() {
        scope::Scope::resolve(&e.project, target)?.source
    } else {
        e.focus.source.clone()
    };
    let [w, h] = e.scene()?.dimensions(&e.project);
    let aspect = f64::from(w) / f64::from(h.max(1));
    let label = match op {
        "copy_objects" => "Paste objects",
        "delete_objects" => "Delete objects",
        "move_row" => "Reorder layers",
        "edit_folder" => "Organize folder",
        "transform_objects" => "Transform selection",
        "place_layer" => "Layer placement",
        "arrange_layer" => "Arrange",
        "set_layer" => "Visibility",
        _ => "Edit object",
    };
    e.edit(label, |p, f, lib| {
        let mut out = json!({"group":id});
        match op {
            "edit_folder" => {
                let id = p.organize(
                    &f.source,
                    Request {
                        area: s(a, "area"),
                        action,
                        target: id,
                        title: s(a, "name"),
                        parent: s(a, "parent"),
                        members: &ids,
                    },
                )?;
                out["group"] = json!(id);
            }
            "move_row" => {
                ensure!(matches!(mode, "before" | "after"), "Choose before or after");
                ids.insert(0, id.to_owned());
                p.source_mut(&f.source)?
                    .move_rows(&ids, s(a, "content"), mode == "after")?;
            }
            "edit_object" | "copy_objects" | "delete_objects" => {
                let act = if op == "edit_object" {
                    ids = vec![id.to_owned()];
                    action
                } else if op == "copy_objects" {
                    "duplicate"
                } else {
                    "delete"
                };
                match act {
                    "duplicate" => {
                        let clip = p.copy_rows(&sid, &ids)?;
                        let map = p.paste_rows(
                            &f.source,
                            &clip,
                            (op == "copy_objects" && mode != "original").then_some(t),
                            op == "edit_object",
                        )?;
                        let items = ids
                            .iter()
                            .map(|i| map.get(i).cloned().context("Copy correspondence missing"))
                            .collect::<Result<Vec<_>>>()?;
                        if let Some(k) = items.first() {
                            out["group"] = json!(k);
                            if valid_name(s(a, "name")) {
                                p.source_mut(&f.source)?.layer_mut(k)?.name = s(a, "name").trim().into();
                            }
                        }
                        out["members"] = json!(items);
                        f.select(items);
                    }
                    "rename" => {
                        let row = p.source_mut(&f.source)?.layer_mut(id)?;
                        row.editable()?;
                        ensure!(valid_name(s(a, "name")), "Enter a valid layer name");
                        row.name = s(a, "name").trim().into();
                    }
                    "aim" => {
                        p.source_mut(&f.source)?.point_at(id, s(a, "anchor"), t)?;
                    }
                    "delete" => {
                        p.source_mut(&f.source)?.remove_layers(&ids)?;
                        p.resync_cuts();
                        out["removed"] = json!(ids);
                    }
                    _ => bail!("Unknown object action"),
                }
            }
            "set_layer" => {
                let row = p.source_mut(&f.source)?.layer_mut(id)?;
                row.set(
                    row.visibility(),
                    t,
                    if a["enabled"].as_bool().context("Choose visibility")? {
                        1.
                    } else {
                        0.
                    },
                )?;
            }
            "transform_objects" => {
                ensure!(
                    matches!(mode, "canvas" | "scene"),
                    "Set canvas or scene coordinates"
                );
                let xyz = |x, y, z| DVec3::new(n(a, x, 0.), n(a, y, 0.), n(a, z, 0.));
                p.source_mut(&f.source)?.transform(
                    &ids,
                    t,
                    aspect,
                    Change {
                        canvas: mode == "canvas",
                        individual: s(a, "pivot") == "individual",
                        delta: xyz("dx", "dy", "dz"),
                        degrees: xyz("rx", "ry", "rz"),
                        factor: n(a, "factor", 1.),
                    },
                )?;
                out["members"] = json!(ids);
            }
            "arrange_layer" => arrange(p.source_mut(&f.source)?.layer_mut(id)?, a, t, aspect, lib)?,
            "place_layer" if !mode.is_empty() => {
                ensure!(matches!(mode, "plane" | "canvas"), "Use plane or canvas");
                if !ids.iter().any(|k| k == id) {
                    ids.push(id.into());
                }
                p.place_layers(&f.source, &ids, mode == "plane")?;
            }
            "place_layer" => {
                p.source_mut(&f.source)?
                    .stack(id, target, s(a, "anchor"), int(a, "offset", 0), t)?
            }
            _ => bail!("Unknown action"),
        }
        Ok(out)
    })
}
