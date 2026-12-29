// SPDX-License-Identifier: MPL-2.0
//! Compact reads omit defaults. A full read is lossless for editable fields.
use super::*;
use crate::{construct::kinds, timeline::Cut};
fn descriptor(l: &Layer, bindings: &Bindings, k: &str, c: &Property) -> Value {
    let mut data = json!({"label":c.label,"type":c.kind});
    if c.kind == "text" {
        data["field"] = json!(if k == "text" && l.kind == "text" {
            "text".into()
        } else {
            format!("values.{k}")
        });
        data["maxLength"] = json!(if k == "text" { 16384 } else { 512 });
        data["default"] = json!(s(&c.meta, "text"));
    } else {
        data["default"] = bindings.literal(
            l,
            k,
            n(&c.meta, "start", n(&c.meta, "value", c.track.initial)),
            true,
        );
        if let Some(names) = bindings.refs(&l.kind, k) {
            let mut list = names.to_vec();
            if k == "inCamera"
                && let Some(t) = list.first_mut()
            {
                *t = "canvas".into()
            }
            if k == "source" && !list.is_empty() {
                list.remove(0);
            }
            data["references"] = json!(list);
        } else {
            data["min"] = json!(c.min);
            data["max"] = json!(c.max);
            data["step"] = json!(c.step);
            if !c.choices().is_empty() {
                data["options"] = json!(c.choices());
            }
        }
    }
    for field in ["unit", "help", "handle"] {
        if !s(&c.meta, field).is_empty() {
            data[field] = c.meta[field].clone();
        }
    }
    data
}
pub fn schema(p: &Project, lib: &Catalog, a: &Value) -> Result<Value> {
    let kind = s(a, "kind");
    let aid = s(a, "asset");
    let mid = s(a, "material");
    let q = s(a, "query").to_lowercase();
    let offset = int(a, "offset", 0).max(0) as usize;
    let limit = int(a, "limit", 250).clamp(1, 2500) as usize;
    let sc = p.source("main").or_else(|| p.sources.first().map(Arc::as_ref));
    let bindings = sc.map(Bindings::of).unwrap_or_default();
    if matches!(
        kind,
        "image" | "imagePlane" | "model" | "audio" | "video" | "script"
    ) {
        ensure!(!aid.is_empty(), "Select an asset from list_assets");
    }
    if !aid.is_empty() {
        ensure!(
            p.asset(aid).is_some() || lib.entry("packs", aid).is_some(),
            "Choose an imported asset"
        );
    }
    if !mid.is_empty() {
        ensure!(
            p.asset(mid).is_some() || lib.pack_material(mid).is_some(),
            "Choose an imported material"
        );
    }
    let is_effect = lib.entry("effects", kind).is_some() && kinds::find(kind).is_none()
        || p.asset(kind)
            .is_some_and(|v| s(v, "scriptType") == "effect" || s(v, "kind") == "lut");
    let mut l = if is_effect {
        p.effect_layer(lib, kind, "", 300)?
    } else if lib.entry("packs", kind).is_some() {
        lib.pack_object(kind, "", 300)?
    } else if !aid.is_empty() && sc.is_some() {
        p.create_layer(lib, sc.context("Open a source first")?, kind, "", aid, "")?
    } else {
        lib.create(kind, "", 300)?
    };
    if !mid.is_empty() {
        p.assign_material(lib, &mut l, mid)?;
    }
    let keys = l
        .order
        .iter()
        .filter_map(|k| l.prop(k).map(|v| (k, v)))
        .filter(|(k, c)| q.is_empty() || format!("{} {}", k, c.label).to_lowercase().contains(&q))
        .collect::<Vec<_>>();
    let properties = keys
        .iter()
        .skip(offset)
        .take(limit)
        .map(|(k, c)| {
            let mut item = descriptor(&l, &bindings, k, c);
            if let Some(data) = item.as_object_mut()
                && data.remove("references").is_some()
            {
                let (target, key) = match k.as_str() {
                    "scope" => ("@output, camera or flat layer", "@output"),
                    "inCamera" => ("canvas or camera", "canvas"),
                    _ => ("camera", "@lens"),
                };
                data.insert("target".into(), json!(target));
                data.insert("default".into(), json!(key));
            }
            ((*k).clone(), item)
        })
        .collect::<Object>();
    let mut example = json!({"new":"item","kind":kind});
    if kind == "output" {
        example = json!({"values":{"ambient":0.65}});
    }
    if !aid.is_empty() {
        example["asset"] = json!(aid);
    }
    if kind == "text" {
        example["text"] = json!("Title");
    }
    if matches!(kind, "scene" | "set") {
        example["source"] = json!(if kind == "set" { "@environment" } else { "@child" });
    }
    if !mid.is_empty() {
        example["material"] = json!(mid);
    }
    if kind == "feed" {
        example["values"] = json!({"source":"@lens"});
    }
    if is_effect {
        example["values"] = json!({"scope":"@output"});
    }
    let gate = if l.prop("enabled").is_some() {
        Some("enabled")
    } else if l.prop("visible").is_some() {
        Some("visible")
    } else {
        None
    };
    let trim = matches!(kind, "set" | "audio" | "video" | "imagePlane") || l.canvas() && kind != "camera";
    Ok(
        json!({"kind":kind,"timing":{"trim":trim,"gate":gate,"media":matches!(kind,"audio"|"video"),"audio":l.audio()},"section":if is_effect{"effects"}else if kind=="output"{"output"}else{"layers"},"example":example,
        "properties":properties,"total":keys.len(),"offset":offset,"next":if offset+properties.len()<keys.len(){(offset+properties.len())as i64}else{-1},"more":offset+properties.len()<keys.len(),"ticksPerSecond":60}),
    )
}
fn row(l: &Layer, sc: &Source, bindings: &Bindings, mode: &str, notes: &mut Vec<Value>) -> Value {
    let mut x = json!({"id":l.id,"name":l.name,"kind":kind_of(l)});
    if !l.asset.is_empty() {
        x["asset"] = json!(&l.asset)
    }
    if b(&l.meta, "sceneTexture")
        || matches!(&*l.kind, "scene" | "set")
        || l.kind == "audio" && !l.source.is_empty() && l.asset.is_empty()
    {
        x["source"] = json!(&l.source);
    }
    if l.world()
        && matches!(
            &*l.kind,
            "video" | "image" | "text" | "scene" | "ellipse" | "solid" | "feed"
        )
    {
        x["plane"] = json!(true);
    }
    for (key, attr) in [
        ("material", "lookId"),
        ("font", "fontId"),
        ("family", "fontFamily"),
    ] {
        if !s(&l.meta, attr).is_empty() {
            x[key] = l.meta[attr].clone();
        }
    }
    if b(&l.meta, "caption") {
        x["caption"] = json!(true);
    }
    if !arr(&l.meta, "pins").is_empty() {
        x["pins"] = json!(l.pins().iter().map(|p| p.describe()).collect::<Vec<_>>());
    }
    let timed = matches!(&*l.kind, "video" | "audio" | "scene");
    if timed || l.length != sc.ticks || l.start != 0 {
        x["start"] = json!(l.start);
        x["duration"] = json!(l.length);
    }
    if timed {
        x["sourceIn"] = json!(l.offset);
        if l.kind != "scene" {
            x["loop"] = json!(l.repeat);
            x["speed"] = json!(l.speed);
        }
        if let Some(r) = l.ramp() {
            x["ramp"] = json!({"mode":r.name,"points":r.points,"phase":r.phase,"span":r.span});
        }
    }
    if l.audio()
        && let Some(mix) = l.meta.get("mix").and_then(Value::as_object)
    {
        let fields = mix
            .iter()
            .filter(|(k, _)| super::fields::MIX_FIELDS.split_whitespace().any(|s| s == *k))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect::<Object>();
        if !fields.is_empty() {
            x["audio"] = Value::Object(fields);
        }
    }
    let mut vals = Object::new();
    let mut keys = Object::new();
    let mut curves = Object::new();
    let mut specs = Object::new();
    let mut locked = vec![];
    let mut animated = vec![];
    for (k, c) in &l.props {
        if c.track.locked || l.locked {
            locked.push(k);
        }
        if mode == "schema" {
            specs.insert(k.clone(), descriptor(l, bindings, k, c));
        }
        let tr = &c.track;
        if c.kind == "text" {
            if k == "text" && l.kind == "text" {
                x["text"] = json!(l.caption());
            } else if mode != "structure" {
                vals.insert(k.clone(), json!(tr.text));
            }
            continue;
        }
        let common = matches!(
            k.as_str(),
            "x" | "y"
                | "z"
                | "rx"
                | "ry"
                | "rz"
                | "gainDb"
                | "scale"
                | "opacity"
                | "visible"
                | "enabled"
                | "fov"
                | "intensity"
                | "beam"
                | "source"
                | "scope"
                | "order"
                | "strength"
                | "width"
                | "height"
                | "inCamera"
        );
        let default = n(&c.meta, "start", n(&c.meta, "value", 0.));
        if matches!(mode, "schema" | "full")
            || common && mode != "structure"
            || matches!(&**k, "scope" | "source")
            || mode == "compact" && tr.initial != default
        {
            vals.insert(k.clone(), bindings.literal(l, k, tr.initial, true));
        }
        if !tr.keys.is_empty() {
            animated.push(k);
            if mode != "structure" {
                let points = tr
                    .keys
                    .iter()
                    .map(|pt| {
                        let mut a = vec![json!(pt.frame), bindings.literal(l, k, pt.value, false)];
                        if pt.in_slope != 0. || pt.out_slope != 0. {
                            a.extend([json!(pt.in_slope), json!(pt.out_slope)]);
                        }
                        if !pt.ease.is_empty() {
                            a.push(json!(pt.ease));
                        }
                        Value::Array(a)
                    })
                    .collect();
                keys.insert(k.clone(), Value::Array(points));
            }
        }
        if mode != "structure"
            && !tr.curve.is_empty()
            && (!tr.keys.is_empty() || tr.curve != s(&c.meta, "curve") && !s(&c.meta, "curve").is_empty())
        {
            curves.insert(k.clone(), json!(tr.curve));
        }
    }
    for (k, v) in [("values", vals), ("keys", keys), ("curves", curves)] {
        if !v.is_empty() {
            x[k] = Value::Object(v);
        }
    }
    if !locked.is_empty() || !animated.is_empty() || !specs.is_empty() {
        let mut n = json!({"id":l.id});
        if l.pin_target() && mode == "schema" {
            n["puppet"] = json!({"maxPins":crate::puppet::PIN_LIMIT,"pins":l.pins().iter().map(|p|p.describe()).collect::<Vec<_>>()});
        }
        if !locked.is_empty() {
            n["locked"] = json!(locked);
        }
        if !animated.is_empty() {
            n["animated"] = json!(animated);
        }
        if !specs.is_empty() {
            n["properties"] = Value::Object(specs);
        }
        notes.push(n);
    }
    x
}
fn transition(c: Cut) -> Value {
    let mut v = json!({"kind":c.kind,"duration":c.ticks(),"smooth":c.smooth,"align":c.align});
    if !c.incoming.is_empty() {
        v["to"] = json!(c.incoming);
    }
    if !c.outgoing.is_empty() {
        v["from"] = json!(c.outgoing);
    }
    if !c.asset_id.is_empty() {
        v["asset"] = json!(c.asset_id);
    }
    if !c.settings.is_empty() {
        v["values"] = Value::Object(
            c.settings
                .into_iter()
                .map(|k| (s(&k, "id").into(), k["value"].clone()))
                .collect(),
        );
    }
    v
}
pub fn description(
    p: &Project,
    sc: &Source,
    mode: &str,
    group: &str,
    notes: &mut Vec<Value>,
) -> Result<Value> {
    let mut obj = json!({"source":sc.id});
    if group.is_empty() {
        obj["name"] = json!(sc.name);
        obj["duration"] = json!(sc.ticks);
        if sc.is_set {
            obj["isSet"] = json!(true);
        } else {
            obj["width"] = json!(sc.width);
            obj["height"] = json!(sc.height);
        }
        if mode == "index" {
            return Ok(obj);
        }
        if let Some(grid) = sc
            .meta
            .get("beatGrid")
            .or_else(|| sc.meta.get("beats"))
            .filter(|v| !arr(v, "ticks").is_empty() || n(v, "bpm", 0.) > 0.)
        {
            obj["beats"] = grid.clone();
        }
        if !sc.folders.is_empty() {
            obj["folders"] = json!(
                sc.folders
                    .iter()
                    .map(|f| json!({"id":f.id,"name":f.name,"members":f.members}))
                    .collect::<Vec<_>>()
            );
        }
        let cuts = p
            .cuts()
            .into_iter()
            .filter(|c| sc.layer(&c.incoming).is_some() || sc.layer(&c.outgoing).is_some())
            .map(transition)
            .collect::<Vec<_>>();
        if !cuts.is_empty() {
            obj["transitions"] = Value::Array(cuts);
        }
    } else {
        ensure!(
            sc.layer(group).is_some(),
            "No layer with ID {group} in {}",
            sc.name
        );
    }
    let mut layers = vec![];
    let mut effects = vec![];
    let bindings = Bindings::of(sc);
    for l in &sc.layers {
        if !group.is_empty() && group != l.id {
            continue;
        }
        let mut item = row(l, sc, &bindings, mode, notes);
        if l.bindings().next().is_some() {
            materials::describe(p, l, &mut item, mode)?;
        }
        if l.kind == "output" {
            obj[if sc.is_set { "preview" } else { "output" }] = item;
        } else if l.effect() {
            effects.push(item);
        } else {
            layers.push(item);
        }
    }
    if !layers.is_empty() {
        obj["layers"] = Value::Array(layers);
    }
    if !effects.is_empty() {
        obj["effects"] = Value::Array(effects);
    }
    Ok(obj)
}
pub fn read_project(p: &Project, stamp: &str, mode: &str) -> Result<Value> {
    let mode = if mode.is_empty() { "index" } else { mode };
    ensure!(
        matches!(mode, "index" | "structure" | "compact" | "full" | "schema"),
        "Unknown project read mode"
    );
    let mut scenes = vec![];
    let mut sets = vec![];
    let mut notes = vec![];
    let mut index = vec![];
    for sc in &p.sources {
        if pristine(p) {
            break;
        }
        let obj = description(p, sc, mode, "", &mut notes)?;
        if sc.is_set {
            sets.push(obj);
        } else {
            scenes.push(obj);
        }
        let uses = p
            .sources
            .iter()
            .flat_map(|src| src.layers.iter())
            .filter(|l| l.source == sc.id && matches!(l.kind.as_str(), "scene" | "set" | "audio"))
            .count();
        index.push(json!({"source":sc.id,"uses":uses,"name":sc.name,"duration":sc.ticks,"isSet":sc.is_set,"objects":sc.layers.len().saturating_sub(1)}));
    }
    let format = json!({"width":p.width,"height":p.height,"fps":Rate::from_code(p.rate)?.fps()});
    let main = p.source("main").filter(|_| !pristine(p)).map(|x| x.id.as_str());
    let assets=p.assets.iter().map(|a|json!({"id":a["id"],"name":a["name"],"kind":a["kind"],"path":a["path"],"linked":crate::media::links::external(a),"fileName":crate::media::links::file_label(a).rsplit(['/','\\']).next(),"frames":a["frames"],"width":a["width"],"height":a["height"],"scriptType":a["scriptType"]})).collect::<Vec<_>>();
    let mut document = json!({"version":VERSION,"base":stamp,"format":format,"scenes":scenes,"sets":sets});
    if mode != "index" {
        let definitions=p.assets.iter().filter(|a|s(a,"kind")=="material").map(|a|{
            let m=&a["material"];
            json!({"id":a["id"],"name":a["name"],"shader":m["shader"],"textures":m.get("textures").cloned().unwrap_or(json!({})),"values":m.get("values").cloned().unwrap_or(json!({}))})
        }).collect::<Vec<_>>();
        if !definitions.is_empty() {
            document["materials"] = json!(definitions);
        }
    }
    Ok(json!({"document":document,"mode":mode,
        "edit":"Send revision and document to compose_project. The first Scene in a new project becomes the main Scene. Reference a new Scene or Set with @name. Reuse existing assets by ID, including linked videos. Supply new project-relative paths under assets. Omitted sources and fields stay unchanged. Use preview for a proposal or apply for one undoable edit.",
        "projectId":p.id,"project":p.title,"ticksPerSecond":60,"clock":"source","main":main,"index":index,
        "sourceCount":index.len(),"assetCount":assets.len(),"assets":assets,"notes":notes,"kinds":kinds::ALL.iter().filter(|k|k.is_layer()).map(|k|k.id).collect::<Vec<_>>()}))
}
pub fn read_scene(p: &Project, source: &str, stamp: &str, mode: &str, group: &str) -> Result<Value> {
    let mode = if mode.is_empty() { "compact" } else { mode };
    ensure!(
        matches!(mode, "structure" | "compact" | "full" | "schema"),
        "Unknown scene read mode"
    );
    let mut notes = vec![];
    let mut d = if source == "new" {
        json!({"source":"new"})
    } else {
        description(
            p,
            p.source(source).context("Unknown scene or Set")?,
            mode,
            group,
            &mut notes,
        )?
    };
    d["version"] = json!(VERSION);
    d["base"] = json!(stamp);
    let set = p.source(source).is_some_and(|sc| sc.is_set);
    let canvas = if set {
        Value::Null
    } else {
        let [width, height] = p
            .source(source)
            .map_or([p.width, p.height], |sc| sc.dimensions(p));
        json!({"width":width,"height":height})
    };
    Ok(json!({"document":d,"isSet":set,"canvas":canvas,"mode":mode,
        "reviewTool":if set{"review_set"}else{"review_scene"},
        "edit":"Address existing layers by id. Add a layer with new and reference it by @name. Use @output for Scene Output. Each keys array replaces that property's keys. Omitted fields stay unchanged. Use remove to delete and order for the front-to-back stack.","source":d["source"],"ticksPerSecond":60,"clock":"source","notes":notes,"projectId":p.id,"project":p.title}))
}
