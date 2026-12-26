// SPDX-License-Identifier: MPL-2.0
//! Keep control discovery and the Inspector's single-layer query consistent.
//! Attribute data belongs to the layer, timing to the current placement.
use super::*;
use std::collections::HashMap;

pub(crate) use crate::scope::{kind, template_count};

fn visibility(e: &Editor, sc: &Source, l: &Layer, t: i32) -> &'static str {
    if l.v(l.visibility(), t, 1.) <= 0.5 {
        return "Off";
    }
    if !l.visible(t) {
        return "Hidden";
    }
    let opacity = if l.prop("outOpacity").is_some() {
        "outOpacity"
    } else {
        "opacity"
    };
    if l.v(opacity, t, 1.) <= 0.01 {
        return "Faded";
    }
    if let Some(item) = e.project.asset(&l.asset)
        && crate::extensions::scripted(item)
        && !e.project.grants.allowed(&e.root, item)
    {
        return "Hidden";
    }
    if l.kind == "feed"
        && sc
            .camera_for(l, t)
            .and_then(|key| sc.layer(key))
            .is_none_or(|camera| !camera.visible(t))
    {
        return "Hidden";
    }
    if l.effect()
        && sc
            .layer(sc.effect_owner(l, t))
            .is_some_and(|owner| !owner.visible(t))
    {
        return "Hidden";
    }
    "On"
}

pub(super) fn details(row: &mut Value, e: &Editor, sc: &Source, l: &Layer, t: i32) {
    for key in ["component", "layer", "template", "effectType", "artKind"] {
        row[key] = json!(s(&l.meta, key));
    }
    row["type"] = json!(kind(l));
    row["sourceCamera"] = json!(if l.kind == "feed" {
        sc.camera_for(l, t).unwrap_or_default()
    } else {
        s(&l.meta, "sourceCamera")
    });
    row["hybrid"] = json!(l.world() && l.canvas());
    row["assetId"] = json!(l.asset);
    row["addedCameraFeed"] = json!(b(&l.meta, "addedPanel") || l.kind == "feed");
    row["visibilityTrack"] = json!(l.prop(l.visibility()).map_or("", |p| p.track.id.as_str()));
    let state = visibility(e, sc, l, t);
    row["visibility"] = json!(state);
    row["enabled"] = json!(state == "On");
    if !s(&l.meta, "source").is_empty() {
        row["contentSource"] = json!(l.source);
        row["source"] = json!(s(&l.meta, "source"));
    }
    let media = matches!(l.kind.as_str(), "video" | "audio");
    let mut movie = json!({"start":0,"length":0,"speed":0.,"offset":0.,"loop":false,
        "ramp":{"name":"","phase":0.,"span":0.,"points":[]}});
    if media {
        if let Some(map) = l.meta["movie"].as_object() {
            for (k, v) in map {
                movie[k] = v.clone();
            }
        }
        movie["start"] = json!(l.start);
        movie["length"] = json!(l.length);
        movie["speed"] = json!(l.speed);
        movie["offset"] = json!(l.offset);
        movie["loop"] = json!(l.repeat);
    }
    let span = if !media
        && (l.kind == "scene"
            || l.start != 0
            || l.length != sc.ticks
            || int(&l.meta["trim"], "length", 0) > 0)
    {
        l.length
    } else {
        0
    };
    row["movie"] = movie;
    row["trim"] = json!({"start":if media{0}else{l.start},"length":span});
}

pub(super) fn controls(
    e: &Editor,
    sc: &Source,
    a: &Value,
    scope: &Scope,
    t: i32,
    query: &str,
) -> Result<Value> {
    let mut rows = vec![];
    let mut effects = HashMap::<&str, Vec<&Layer>>::new();
    for fx in sc.layers.iter().filter(|x| x.effect()) {
        effects.entry(sc.effect_owner(fx, t)).or_default().push(fx);
    }
    for stack in effects.values_mut() {
        stack.sort_by_key(|l| l.f("order", t, 0.) as i32)
    }
    let summary = s(a, "mode") == "summary";
    for l in &sc.layers {
        if !query.is_empty()
            && !format!("{} {} {} {}", l.kind, l.name, l.id, l.caption())
                .to_lowercase()
                .contains(query)
            && !l.props.values().any(|c| c.label.to_lowercase().contains(query))
        {
            continue;
        }
        let mut row = describe(l, t);
        details(&mut row, e, sc, l, t);
        row["first"] = json!(scope.origin.saturating_add(l.start));
        row["last"] = json!(scope.origin.saturating_add(l.end() - 1));
        row["keyCount"] = json!(l.props.values().map(|v| v.track.keys.len()).sum::<usize>());
        row["propertyCount"] = json!(l.props.len());
        row["animatedCount"] = json!(l.props.values().filter(|p| !p.track.keys.is_empty()).count());
        row["parameters"] = json!(
            l.order
                .iter()
                .filter(|k| k.starts_with("param_"))
                .map(|k| format!("{}.{k}", l.id))
                .collect::<Vec<_>>()
        );
        row["effects"] = json!(
            effects
                .get(l.id.as_str())
                .into_iter()
                .flatten()
                .map(|fx| &fx.id)
                .collect::<Vec<_>>()
        );
        row["position"] = json!(l.xyz(t));
        row["active"] = json!(l.visible(t));
        if l.kind == "text" {
            row["text"] = json!(l.caption().chars().take(200).collect::<String>());
        }
        row["channels"] = if summary {
            json!([])
        } else {
            json!(
                l.order
                    .iter()
                    .map(|k| format!("{}.{k}", l.id))
                    .collect::<Vec<_>>()
            )
        };
        rows.push(row);
    }
    let cameras = sc
        .layers
        .iter()
        .filter(|l| l.kind == "camera")
        .map(|l| l.id.as_str())
        .collect::<Vec<_>>();
    let feeds = sc
        .output()
        .map(|l| l.id.as_str())
        .into_iter()
        .chain(cameras.iter().copied())
        .collect::<Vec<_>>();
    let targets = sc
        .layers
        .iter()
        .filter(|l| !sc.is_set && l.receives_fx())
        .map(|l| l.id.as_str())
        .collect::<Vec<_>>();
    Ok(
        json!({"frame":t.saturating_add(scope.origin),"scene":scope.path,"shot":sc.name,"total":rows.len(),"controls":rows,
       "feeds":feeds,"cameraSources":cameras,"targets":targets}),
    )
}

pub(crate) fn part_ids(l: &Layer) -> &[Value] {
    arr(&l.meta, "parts")
}

pub(super) fn listing(e: &Editor, q: &Scope) -> Value {
    let mut result = json!({
        "frame":q.origin.saturating_add(e.focus.time),"frames":e.project.source(&q.clock).map_or(0,|x|x.ticks),
        "channels":[],"parts":[],"ranges":[],"effects":[],"next":-1,"total":0,"instanceCount":0,
        "showDraft":proposals::pending(e).is_some_and(|(_,stage)|b(&stage.report,"showDraft")),
        "attachedEffect":false,"sceneTexture":false,"isSet":false,"sceneIn":0,"addedCameraFeed":false,"hybrid":false,
        "trim":{"start":0,"length":0},"movie":{"start":0,"length":0,"offset":0.,"speed":0.,"loop":false,"ramp":{"name":"","phase":0,"span":0,"points":[]}},
        "mix":{"stream":0,"detached":false,"solo":false,"guide":false,"link":"","fadeIn":0,"fadeOut":0,"inCurve":"","outCurve":"","next":"","curve":"","duration":0,"align":0},"optics":""
    });
    for k in [
        "name",
        "description",
        "space",
        "source",
        "layer",
        "type",
        "template",
        "assetId",
        "fontId",
        "fontFamily",
        "lookId",
        "setSource",
        "instanceRoot",
        "instanceTemplate",
        "folder",
        "effectType",
        "ownerScene",
        "sourceCamera",
        "artKind",
        "artSource",
    ] {
        result[k] = json!("");
    }
    result
}
