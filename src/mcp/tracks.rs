// SPDX-License-Identifier: MPL-2.0
use super::{scope::Scope, *};
use crate::{keyframes::KeyEdit, timeline::KeyRef};
use std::collections::BTreeSet;
pub(super) mod summary;

pub(super) fn channel(key: &str) -> Result<(&str, &str)> {
    key.split_once('.')
        .filter(|(id, k)| !id.is_empty() && !k.is_empty())
        .context("Use a full group.property ID from list_properties")
}
pub(super) fn keys(e: &mut Editor, a: &Value) -> Result<Value> {
    let pairs = arr(a, "keys");
    let mut selected = BTreeSet::new();
    for key in pairs {
        let (g, k) = channel(s(key, "channel"))?;
        let t = int(key, "frame", -1);
        ensure!(
            (0..e.scene()?.ticks).contains(&t),
            "Key frame is outside this scene"
        );
        selected.insert(KeyRef {
            layer: g.into(),
            property: k.into(),
            time: t,
        });
    }
    ensure!(selected.len() == pairs.len(), "Duplicate keys");
    let action = match s(a, "action") {
        "select" => KeyEdit::Select,
        "copy" => KeyEdit::Copy(int(a, "offset", 0)),
        "move" => KeyEdit::Move(int(a, "offset", 0)),
        "delete" => KeyEdit::Erase,
        "offset_value" => KeyEdit::Offset(a["value"].as_f64().context("Supply a relative value")?),
        "set_value" => KeyEdit::Set(a["value"].as_f64().context("Supply a value")?),
        "ease" => {
            let name = match s(a, "mode") {
                "default" => String::new(),
                "custom" => {
                    let values = arr(a, "points")
                        .iter()
                        .map(|p| p.as_f64().map(|n| n.to_string()))
                        .collect::<Option<Vec<_>>>()
                        .context("Provide four real coordinates")?;
                    ensure!(values.len() == 4, "Specify four Bézier coordinates");
                    format!("bezier({})", values.join(","))
                }
                "" => bail!("Choose an easing preset or custom"),
                other => other.into(),
            };
            KeyEdit::Ease(name)
        }
        _ => bail!("Unknown key action"),
    };
    e.edit_keys(selected, action)?;
    Ok(json!({"count":pairs.len(),"selection":e.focus.selected,"selectedKeys":e.focus.keys.len()}))
}
pub(super) fn track(e: &mut Editor, a: &Value) -> Result<Value> {
    let id = s(a, "channel");
    let (g, k) = channel(id)?;
    let action = s(a, "action");
    let t = int(a, "frame", e.focus.time);
    ensure!(
        (0..e.scene()?.ticks).contains(&t),
        "Frame outside the active scene"
    );
    let last = int(a, "last", -1);
    active_group(e.scene()?, g)?.prop(k).context("Unknown property")?;
    let value = a["value"].as_f64();
    if action == "move" || action == "delete" {
        let op = if action == "move" {
            ensure!(last >= 0, "Specify the destination in last");
            KeyEdit::Move(last - t)
        } else {
            KeyEdit::Erase
        };
        e.edit_keys(
            BTreeSet::from([KeyRef {
                layer: g.into(),
                property: k.into(),
                time: t,
            }]),
            op,
        )?;
    } else {
        let signal = if action == "sound" {
            let request = crate::audio::automation::MusicRequest {
                first: int(a, "first", 0),
                last,
                spacing: int(a, "spacing", 4),
                replace: b(a, "enabled"),
                quiet: a["low"].as_f64().context("Specify low")?,
                loud: a["high"].as_f64().context("Specify high")?,
            };
            Some(request.prepare(e, g, k)?()?)
        } else {
            None
        };
        e.edit("Edit property", |p, f, _| {
            let end = p.source(&f.source).context("Missing Scene")?.ticks;
            let row = p.source_mut(&f.source)?.layer_mut(g)?;
            match action {
                "lock" | "unlock" => {
                    row.locked = action == "lock";
                    for c in row.props.values_mut() {
                        c.track.locked = row.locked;
                    }
                }
                "freeze" => row.freeze(k, f.time)?,
                "static" => {
                    let ctrl = row.prop_mut(k)?;
                    ensure!(
                        ctrl.kind != "text" && ctrl.track.keys.is_empty(),
                        "Freeze animated properties before assigning a static value"
                    );
                    ctrl.set(t, value.context("Specify value")?, false)?;
                }
                "reset" => row.reset_property(k)?,
                "color" => {
                    let code = s(a, "content").trim_start_matches('#');
                    ensure!(code.len() == 6 && code.is_ascii(), "Use #RRGGBB");
                    let rgb = u32::from_str_radix(code, 16)?.to_be_bytes();
                    row.set_color(k, t, [rgb[1], rgb[2], rgb[3]])?;
                }
                "curve" => {
                    let key = s(a, "mode");
                    ensure!(
                        matches!(key, "smooth" | "cubic" | "linear" | "hold"),
                        "Choose a valid interpolation"
                    );
                    let ctrl = row.prop_mut(k)?;
                    ensure!(
                        !ctrl.track.locked && (!ctrl.track.hold || key == "hold"),
                        "This channel is locked or discrete"
                    );
                    ctrl.track.curve = key.into();
                }
                "sound" => {
                    signal.context("No sound")?.apply(row.prop_mut(k)?, end)?;
                }
                _ => bail!("Unknown track edit"),
            }
            f.select(vec![g.into()]);
            f.channel = k.into();
            Ok(())
        })?;
    }
    Ok(json!({"group":g,"channel":id,"action":action}))
}
pub(super) fn reveal(e: &mut Editor, a: &Value) -> Result<Value> {
    let (g, k) = channel(s(a, "channel"))?;
    active_group(e.scene()?, g)?.prop(k).context("Unknown property")?;
    if s(a, "op") == "frame_selection" {
        ensure!(e.focus.primary() == g, "Select the layer first");
    }
    e.focus.select(vec![g.into()]);
    e.focus.channel = k.into();
    Ok(json!({"group":g,"channel":s(a,"channel")}))
}
pub(super) fn instances(e: &Editor, a: &Value) -> Result<Value> {
    let input = s(a, "channel");
    let (g, k) = channel(input)?;
    let layer = active_group(e.scene()?, g)?;
    layer.prop(k).context("Unknown channel")?;
    let template = s(&layer.meta, "template");
    let off = usize::try_from(int(a, "first", 0)).context("Use a nonnegative first index")?;
    ensure!(
        !template.trim().is_empty(),
        "Choose a property on an object with a shared template"
    );
    let scope = Scope::current(e)?;
    let now = scope.origin.saturating_add(e.focus.time);
    let entries = scope.instances(&e.project, now, layer, k)?;
    let count = entries.len();
    let matching = entries.iter().filter(|i| i.matching).count();
    let rows = entries.iter().skip(off).take(100).map(|i| {
        let l = i.layer;
        let c = i.control;
        json!({"id":l.id,"group":l.id,"root":l.id,"name":l.name,"type":summary::kind(l),"source":i.source.id,
            "scene":i.target.path,"sceneName":i.source.name,"frame":i.target.frame,"active":i.active,
            "matching":i.matching,"first":i.first,"last":i.last,
            "channel":c.track.id,"label":c.label,"value":l.caption(),"count":c.track.keys.len(),"keyCount":c.track.keys.len(),
            "locked":l.locked||c.track.locked})
    }).collect::<Vec<_>>();
    Ok(
        json!({"channel":input,"frame":now,"first":off,"type":summary::kind(layer),"template":template,"total":count,
        "matching":matching,"next":if off+rows.len()<count{(off+rows.len())as i64}else{-1},"instances":rows,"results":rows}),
    )
}
pub(super) fn read(e: &Editor, a: &Value, op: &str) -> Result<Value> {
    let sc = e.scene()?;
    let t = int(a, "frame", e.focus.time);
    let group = s(a, "group");
    let scope = Scope::current(e)?;
    let q = s(a, "query").to_lowercase();
    if op == "list_controls" {
        return summary::controls(e, sc, a, &scope, t, &q);
    }
    if op == "list_channels" {
        let mut result = summary::listing(e, &scope);
        result["hint"] = json!("Use list_controls and list_properties in the open Scene.");
        return Ok(result);
    }
    let l = active_group(sc, group)?;
    let (offset, limit) = if op == "list_properties" {
        let offset = int(a, "offset", 0);
        let limit = int(a, "limit", 50);
        ensure!(
            offset >= 0 && (1..=128).contains(&limit),
            "Use a nonnegative offset and a limit from 1 to 128."
        );
        (offset as usize, limit as usize)
    } else {
        (0, usize::MAX)
    };
    let mut count = 0;
    let mut props = vec![];
    for k in &l.order {
        let Some(v) = l.prop(k) else { continue };
        if !q.is_empty() && !format!("{} {}", k, v.label).to_lowercase().contains(&q) {
            continue;
        }
        if count >= offset && count - offset < limit {
            let mut data = property(l, k, v, t, true);
            if let Some(keys) = data["keys"].as_array_mut()
                && (scope.origin != 0 || !scope.layers.is_empty())
            {
                keys.retain_mut(|key| {
                    let at = scope.origin.saturating_add(int(key, "frame", 0));
                    key["frame"] = json!(at);
                    at >= scope.first && at <= scope.last
                });
            }
            for key in ["unit", "help", "handle"] {
                data[key] = json!(s(&v.meta, key));
            }
            data["current"] = json!(v.at(t));
            data["group"] = json!(l.id);
            data["content"] = json!(v.track.text);
            data["currentContent"] = data["content"].clone();
            data["options"] = json!(v.choices());
            data["fromTake"] = json!(b(&v.meta, "fromTake"));
            for key in ["sampleFirst", "sampleCount"] {
                data[key] = json!(int(&v.meta, key, 0));
            }
            props.push(data);
        }
        count += 1;
    }
    let mut result = describe(l, t);
    let info = summary::listing(e, &scope);
    for (k, v) in info.as_object().context("Control listing")? {
        if result.get(k).is_none() {
            result[k] = v.clone();
        }
    }
    result["parts"] = json!(summary::part_ids(l));
    result["instanceRoot"] = json!(l.id);
    result["instanceTemplate"] = json!(s(&l.meta, "template"));
    result["instanceCount"] = json!(summary::template_count(&e.project, l));
    result["attachedEffect"] = json!(l.effect() && !l.owner.is_empty());
    result["isSet"] = json!(sc.is_set);
    summary::details(&mut result, e, sc, l, t);
    for k in [
        "folder",
        "fontId",
        "fontFamily",
        "lookId",
        "mix",
        "description",
        "ranges",
        "optics",
    ] {
        if let Some(v) = l.meta.get(k) {
            result[k] = v.clone();
        }
    }
    result["artSource"] = json!(if l.kind == "text" { l.caption() } else { &l.source });
    result["sceneIn"] = json!(l.offset);
    result["assetId"] = json!(l.asset);
    result["locked"] = json!(l.locked);
    result["frame"] = json!(t + scope.origin);
    result["ownerScene"] = json!(sc.id);
    result["effects"] = json!(
        sc.layers
            .iter()
            .filter(|fx| fx.effect() && sc.effect_owner(fx, t) == l.id)
            .map(|fx| &fx.id)
            .collect::<Vec<_>>()
    );
    result["total"] = json!(count);
    result["offset"] = json!(offset);
    result["more"] = json!(offset + props.len() < count);
    result["next"] = json!(if offset + props.len() < count {
        (offset + props.len()) as i32
    } else {
        -1
    });
    result["channels"] = Value::Array(props);
    Ok(result)
}
