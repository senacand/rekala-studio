// SPDX-License-Identifier: MPL-2.0
//! First-party collections. Every insertion yields ordinary editable layers.
pub mod pose;
pub mod shapes;
use crate::{
    editor::{Editor, Focus},
    model::*,
    timeline::Cut,
};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::sync::Arc;
pub struct Collection {
    pub id: &'static str,
    pub name: &'static str,
    pub hint: &'static str,
    pub cover: &'static [u8],
    recipes: [&'static str; 3],
}
impl Collection {
    pub fn example(&self) -> String {
        format!("pack_example_{}", self.id)
    }
    pub fn recipe(&self, aspect: f32) -> Result<Value> {
        let profile = if aspect < 0.94 {
            2
        } else if aspect < 1.55 {
            1
        } else {
            0
        };
        Ok(serde_json::from_str(self.recipes[profile])?)
    }
}
macro_rules! collection {
    ($id:literal,$name:literal,$hint:literal) => {
        Collection {
            id: $id,
            name: $name,
            hint: $hint,
            cover: include_bytes!(concat!("../assets/packs/", $id, ".png")),
            recipes: [
                include_str!(concat!("../assets/packs/", $id, ".rekalascene")),
                include_str!(concat!("../assets/packs/", $id, "-square.rekalascene")),
                include_str!(concat!("../assets/packs/", $id, "-tall.rekalascene")),
            ],
        }
    };
}
pub const COLLECTIONS: &[Collection] = &[
    collection!(
        "paper",
        "Paper theatre",
        "Ink, folded notes, stars and drawn paths"
    ),
    collection!(
        "glass",
        "Through glass",
        "Curved lenses, focus, reflections and shutters"
    ),
    collection!(
        "signal",
        "Lost signal",
        "Tape interference, split ink and wavering rings"
    ),
    collection!("sky", "Skylight", "Moving skies, rain and lighting"),
    collection!(
        "heart",
        "Heart club",
        "Heart lights, dancing pearls and stage accents"
    ),
    collection!(
        "velvet",
        "Velvet orbit",
        "Cards, metallic edges, deep reds and gold"
    ),
];
impl Catalog {
    pub fn pack_object(&self, kind: &str, name: &str, ticks: i32) -> Result<Layer> {
        let item = self.entry("packs", kind).context("Unknown collection object")?;
        let label = if name.is_empty() { s(item, "name") } else { name };
        let mut l = match s(item, "kind") {
            "mesh" => {
                let mut obj = self.create("cube", label, ticks)?;
                obj.kind = kind.into();
                obj.meta_mut()["component"] = json!(kind);
                for id in ["r", "g", "b", "scale"] {
                    obj.set(id, 0, 1.)?;
                }
                obj.set("y", 0, 0.5)?;
                obj
            }
            "2d" => {
                let mut obj = self.create("image", label, ticks)?;
                obj.kind = "script".into();
                obj.asset = kind.into();
                obj.meta_mut()["artKind"] = json!("script2d");
                obj.meta_mut()["component"] = json!("script2d");
                obj.set("width", 0, 32. / 9.)?;
                obj.set("height", 0, 2.)?;
                obj
            }
            _ => bail!("Choose a 2D or 3D collection object"),
        };
        for c in arr(item, "params") {
            l.add_control(s(c, "id"), c, None);
        }
        l.meta_mut()["template"] = json!(kind);
        l.meta_mut()["description"] = item["about"].clone();
        Ok(l)
    }
    pub fn pack_material(&self, id: &str) -> Option<Value> {
        let item = self.entry("packs", id)?;
        if !matches!(s(item, "kind"), "world" | "surface") {
            return None;
        }
        let params = arr(item, "params")
            .iter()
            .map(|p| {
                let mut q = p.clone();
                q["id"] = json!(s(p, "id").trim_start_matches("material_"));
                q
            })
            .collect::<Vec<_>>();
        Some(
            json!({"id":id,"name":item["name"],"gpu":true,"scriptType":item["kind"],"parameters":params,"kind":"script"}),
        )
    }
}
impl Project {
    pub fn assign_material(&self, lib: &Catalog, l: &mut Layer, id: &str) -> Result<()> {
        let builtin = lib.pack_material(id);
        let asset = if id.is_empty() {
            None
        } else {
            Some(
                builtin
                    .as_ref()
                    .or_else(|| self.asset(id))
                    .context("Choose a built-in material or imported Rekala Look")?,
            )
        };
        l.set_material(asset)
    }
}

#[derive(Default)]
pub struct Request<'a> {
    pub code: &'a str,
    pub target: &'a str,
    pub name: &'a str,
    pub content: &'a str,
    pub outgoing: &'a str,
    pub incoming: &'a str,
    pub duration: i32,
    pub replace: bool,
}
impl<'a> From<&'a Value> for Request<'a> {
    fn from(v: &'a Value) -> Self {
        Self {
            code: s(v, "kind"),
            target: s(v, "group"),
            name: s(v, "name"),
            content: s(v, "content"),
            incoming: s(v, "incoming"),
            outgoing: s(v, "outgoing"),
            duration: int(v, "duration", 0),
            replace: b(v, "enabled"),
        }
    }
}
impl Catalog {
    pub fn packs(&self, args: &Value) -> Value {
        let set = s(args, "source");
        let query = s(args, "query").to_lowercase();
        let code = s(args, "kind");
        let all = self.all("packs");
        let matches = |id: &str| set.is_empty() || set == id;
        let collections=COLLECTIONS.iter().filter(|c|matches(c.id)).map(|c|
            json!({"id":c.id,"name":c.name,"hint":c.hint,"example":c.example(),"count":all.iter().filter(|x|s(x,"pack")==c.id).count()})).collect::<Vec<_>>();
        let items=all.iter().filter(|it|{
            matches(s(it,"pack"))&&(code.is_empty()||s(it,"id")==code)&&(query.is_empty()||
                ["id","name","kind","collection","about"].iter().any(|k|s(it,k).to_lowercase().contains(&query)))
        }).map(|it|{
            let id=s(it,"id");let kind=s(it,"kind");
            let target=match kind{"effect"|"stack"|"surface"=>"group","world"=>"Scene Output","transition"=>"outgoing and/or incoming",_=>"new object"};
            let mut v=json!({"id":id,"pack":it["pack"],"kind":kind,"name":it["name"],"duration":it["duration"],"target":target});
            let preset=self.entry("recipes",id);
            if let Some(cut)=preset.and_then(|d|d.get("transition")){v["transition"]=cut.clone();}
            if !code.is_empty(){
                v["about"]=it["about"].clone();v["effects"]=json!(preset.map_or(&[][..],|p|arr(p,"effects")));
                let params=arr(self.entry("effects",id).unwrap_or(it),"params");
                v["parameters"]=json!(params.iter().map(|p|{
                    let mut out=p.clone();if out.get("start").is_none(){out["start"]=p["value"].clone();}out
                }).collect::<Vec<_>>());
            }
            v
        }).collect::<Vec<_>>();
        json!({"workspace":true,"collections":collections,"items":items})
    }
}
fn align_beat(row: &mut Layer, code: &str, tick: i32) -> Result<()> {
    let lag = match code {
        "pack_pinFlash" => 0.09,
        "pack_heartBurst" => 0.017,
        _ => return Ok(()),
    };
    let period = row.v("param_period", tick, 1.).max(0.001);
    row.set("param_phase", tick, lag - (f64::from(tick) / 60.) % period)
}
fn configure(pass: &Value, fx: &mut Layer, t: i32, ticks: i32, aspect: f64) -> Result<()> {
    if let Some(settings) = pass["settings"].as_object() {
        for (k, v) in settings {
            let p = fx.prop_mut(k)?;
            let factor = if s(pass, "id") == "pack_orbitType"
                && matches!(k.as_str(), "param_radius" | "param_height")
            {
                (aspect / 0.92).min(1.)
            } else {
                1.
            };
            let values = v.as_array().context("An effect needs values")?;
            let first = values
                .first()
                .and_then(Value::as_f64)
                .context("No starting value for this effect")?;
            p.set(t, first * factor, false)?;
            if values.len() > 1 {
                let count = values.len().min(ticks.max(1) as usize);
                for i in 0..count {
                    let u = i as f64 / (count - 1).max(1) as f64;
                    let pos = u * (values.len() - 1) as f64;
                    let lo = pos.floor() as usize;
                    let a = values
                        .get(lo)
                        .and_then(Value::as_f64)
                        .context("Invalid preset key")?;
                    let b = values.get(lo + 1).and_then(Value::as_f64).unwrap_or(a);
                    let tick = t + (u * f64::from(ticks - 1)).round() as i32;
                    p.set(tick, (a + (b - a) * pos.fract()) * factor, true)?;
                }
            }
        }
    }
    Ok(())
}
fn gate(row: &mut Layer, field: &str, t: i32, len: i32, total: i32) -> Result<()> {
    let p = row.prop_mut(field)?;
    if t > 0 {
        p.set(0, 0., false)?;
        p.set(0, 0., true)?;
    }
    p.set(t, 1., true)?;
    if t + len < total {
        p.set(t + len, 0., true)?;
    }
    Ok(())
}
impl Editor {
    pub fn apply_pack(&mut self, r: &Request<'_>) -> Result<String> {
        if let Some(c) = COLLECTIONS.iter().find(|c| c.example() == r.code) {
            ensure!(
                r.duration == 0
                    && !r.replace
                    && [r.name, r.target, r.content, r.outgoing, r.incoming]
                        .iter()
                        .all(|v| v.is_empty()),
                "Use the example ID on its own. You can edit the inserted Scene."
            );
            return self.pack_example(c);
        }
        let root = self.root.clone();
        self.edit("Apply preset", |p, f, lib| {
            let id = insert(p, f, lib, r)?;
            if r.code == "pack_voiceNote" {
                let row = p
                    .source(&f.source)
                    .and_then(|sc| sc.layer(&id))
                    .context("Missing voice note")?;
                let t = row.start;
                let last = row.end() - 1;
                let data = if let Some((guide, offset)) = crate::audio::guide(p, f)
                    && t + offset < guide.end()
                    && last + offset >= guide.start
                {
                    crate::audio::amplitude(p, &root, f, t, last, ((row.length + 126) / 127).max(1), 0., 1.)?
                } else {
                    vec![]
                };
                let row = p.source_mut(&f.source)?.layer_mut(&id)?;
                let progress = row.prop_mut("param_progress")?;
                progress.track.curve = "linear".into();
                progress.set(t, 0., true)?;
                if last > t {
                    progress.set(last, 1., true)?;
                }
                let level = row.prop_mut("param_level")?;
                for (time, value) in data {
                    level.set(time, value, true)?;
                }
            }
            Ok(id)
        })
    }
}
fn insert(p: &mut Project, f: &mut Focus, lib: &Catalog, r: &Request<'_>) -> Result<String> {
    let item = lib
        .entry("packs", r.code)
        .context("Choose an item from the library")?;
    let kind = s(item, "kind");
    let preset = lib.entry("recipes", r.code);
    let adds = matches!(kind, "mesh" | "type" | "2d");
    ensure!(
        r.name.is_empty() || adds && valid_name(r.name),
        "Only new layers take a name"
    );
    ensure!(
        r.content.is_empty()
            || kind == "type"
                && !r.content.trim().is_empty()
                && r.content.chars().count() <= 512
                && !r
                    .content
                    .chars()
                    .any(|c| c.is_control() && !matches!(c, '\n' | '\r')),
        "Use up to 512 characters for a text preset"
    );
    ensure!(
        r.target.is_empty() == !matches!(kind, "effect" | "stack" | "surface"),
        "Supply a target for effects, stacks and materials only"
    );
    ensure!(r.duration >= 0, "Choose a positive duration");
    ensure!(
        kind == "transition" || r.outgoing.is_empty() && r.incoming.is_empty(),
        "Only transitions take incoming or outgoing layers"
    );
    let sc = p.source(&f.source).context("Open a Scene or Set")?;
    let t = f.time;
    let total = sc.ticks;
    ensure!(
        !sc.is_set || matches!(kind, "mesh" | "surface" | "2d"),
        "This preset needs a Scene with a canvas"
    );
    let default_ticks = int(item, "duration", 0);
    if kind == "transition" {
        let cut = Cut {
            kind: preset
                .map(|v| s(v, "transition"))
                .context("Missing transition")?
                .into(),
            outgoing: r.outgoing.into(),
            incoming: r.incoming.into(),
            smooth: true,
            ..Default::default()
        };
        let duration = if r.duration > 0 {
            r.duration
        } else {
            [r.outgoing, r.incoming]
                .iter()
                .filter_map(|k| sc.layer(k))
                .fold(default_ticks, |v, l| v.min(l.length))
        };
        p.transition(&f.source, lib, cut, duration)?;
        return Ok(format!("{}|{}", r.outgoing, r.incoming));
    }
    if matches!(kind, "world" | "surface") {
        ensure!(r.duration == 0, "Animate Use material to limit its duration");
        let target = if kind == "world" {
            sc.output()
        } else {
            sc.layer(r.target)
        }
        .context("Select a compatible layer")?;
        let current = s(&target.meta, "lookId");
        ensure!(
            current.is_empty() || current == r.code || r.replace,
            "This layer already has a material. Confirm replacement first."
        );
        let mut layer = target.clone();
        p.assign_material(lib, &mut layer, r.code)?;
        let id = layer.id.clone();
        *p.source_mut(&f.source)?.layer_mut(&id)? = layer;
        f.select(vec![id.clone()]);
        return Ok(id);
    }
    ensure!(
        (0..total).contains(&t) && r.duration <= total - t,
        "Keep the preset inside the Scene"
    );
    let span = if r.duration > 0 {
        r.duration
    } else {
        default_ticks.min(total - t)
    };
    let [w, h] = sc.dimensions(p);
    let aspect = f64::from(w) / f64::from(h.max(1));
    let mut owner = r.target.to_string();
    let mut primary = None;
    if adds {
        let label = if r.name.is_empty() {
            s(item, "name")
        } else {
            r.name
        };
        let mut added = match kind {
            "type" => {
                let mut row = p.create_layer(lib, sc, "text", label, "", "")?;
                let content = if r.content.is_empty() {
                    s(item, "name")
                } else {
                    r.content
                };
                row.set_text("text", &content.replace('|', "\n"))?;
                let note = r.code == "pack_postIt";
                let msg = r.code == "pack_incoming";
                row.set("weight", 0, if msg { 550. } else { 760. })?;
                row.set(
                    "width",
                    0,
                    (aspect * 1.48).min(if note {
                        1.02
                    } else if msg {
                        1.36
                    } else {
                        2.34
                    }),
                )?;
                row.set(
                    "height",
                    0,
                    if msg {
                        0.106
                    } else if note {
                        0.22
                    } else if r.code == "pack_typeDial" {
                        (aspect * 0.218).min(0.31)
                    } else {
                        0.31
                    },
                )?;
                if note && aspect < 0.85 {
                    row.set("scale", 0, (aspect * 1.12).max(0.1))?;
                }
                owner = row.id.clone();
                row
            }
            "2d" => p.create_layer(lib, sc, "script", label, r.code, "")?,
            _ => p.create_layer(lib, sc, r.code, label, "", "")?,
        };
        align_beat(&mut added, r.code, t)?;
        if kind == "mesh" {
            if r.duration > 0 {
                gate(&mut added, "visible", t, span, total)?;
            }
        } else {
            added.start = t;
            added.length = if r.duration > 0 || r.code == "pack_voiceNote" {
                span
            } else {
                total - t
            };
        }
        primary = Some(added.id.clone());
        if added.world() {
            f.workspace = crate::editor::Workspace::World;
        }
        p.source_mut(&f.source)?.insert(added);
    } else {
        let row = sc.layer(&owner).context("Choose a target for the effect")?;
        ensure!(
            !row.locked && row.receives_fx(),
            "Select an unlocked camera, 2D layer or Scene Output"
        );
    }
    let sc = p.source(&f.source).context("Missing source")?;
    let mut order = sc
        .layers
        .iter()
        .filter(|l| l.effect() && sc.effect_owner(l, t) == owner)
        .map(|l| l.v("order", t, 0.))
        .fold(-1., f64::max)
        + 1.;
    let single = [json!({"id":r.code})];
    let passes = if kind == "effect" {
        &single[..]
    } else {
        preset.map_or(&[][..], |v| arr(v, "effects"))
    };
    for pass in passes {
        ensure!(
            order <= 999.,
            "Lower the order of the last effect before adding a new one"
        );
        let code = s(pass, "id");
        let mut fx = p.effect_layer(lib, code, &owner, total)?;
        fx.set("order", 0, order)?;
        order += 1.;
        align_beat(&mut fx, code, t)?;
        configure(pass, &mut fx, t, span, aspect)?;
        if kind != "type" && span > 0 {
            gate(&mut fx, "enabled", t, span, total)?;
        }
        if primary.is_none() {
            primary = Some(fx.id.clone());
        }
        p.source_mut(&f.source)?.layers.push(Arc::new(fx));
    }
    let id = primary.context("This preset contains no layers")?;
    f.select(vec![id.clone()]);
    Ok(id)
}

/// Build a tiny, private Scene using the same insertion logic as a drop.
/// No user document, files, executable scripts, or undo state are involved.
pub(crate) fn swatch(lib: &Catalog, code: &str, tick: i32) -> Result<(Project, String)> {
    let mut p = Project::blank("Preview");
    p.width = 192;
    p.height = 108;
    let source = p.add_source(lib, "Preview", false, 7200)?;
    let mut focus = Focus {
        source: source.clone(),
        ..Default::default()
    };
    let item = lib.entry("packs", code).context("Unknown pack item")?;
    let kind = s(item, "kind");
    let output = p
        .source(&source)
        .and_then(Source::output)
        .context("Missing preview output")?
        .id
        .clone();
    let mut target = String::new();
    let mut request = Request {
        code,
        ..Default::default()
    };
    if matches!(kind, "stack" | "effect") {
        target = output.clone();
    }
    if matches!(kind, "2d" | "type") {
        p.source_mut(&source)?
            .layer_mut(&output)?
            .set("backgroundAlpha", 0, 0.)?;
    }
    if matches!(kind, "mesh" | "surface" | "world") {
        let sc = p.source_mut(&source)?;
        let mut camera = lib.create("camera", "Preview camera", sc.ticks)?;
        let seconds = f64::from(tick) / 60.;
        let distance = match code {
            "pack_glider" => 2.72,
            "pack_cardFlight" => 3.65,
            "pack_rain" => 2.5,
            "pack_arcade" => 4.3,
            "pack_meter" => 2.24,
            _ => 3.22,
        };
        let eye = match code {
            "pack_phone" => 0.48 + 0.75 * (1.8 * seconds).sin(),
            "pack_arcade" => 0.94,
            _ => 0.31,
        };
        for (key, value) in [
            ("x", eye),
            ("z", -distance),
            ("y", 0.78),
            ("aimY", 0.),
            ("fov", 48.),
            ("near", 0.04),
        ] {
            camera.set(key, 0, value)?;
        }
        sc.insert(camera);
        if kind == "mesh" {
            let clear = if code == "pack_phone" {
                [0.298, 0.405, 0.557]
            } else {
                [0.077, 0.082, 0.126]
            };
            let stage = sc.layer_mut(&output)?;
            for (name, component) in ["r", "g", "b"].into_iter().zip(clear) {
                stage.set(name, 0, component)?;
            }
            stage.set("ambient", 0, 0.57)?;
        }
        if kind == "surface" {
            sc.insert(lib.create("directional", "Light", sc.ticks)?);
            let mut ball = lib.create("sphere", "Preview", sc.ticks)?;
            ball.set("scale", 0, 1.37)?;
            ball.set("y", 0, 0.)?;
            target = ball.id.clone();
            sc.insert(ball);
        }
    }
    request.target = &target;
    if kind == "type" {
        request.content = "Aa";
    }
    let id = insert(&mut p, &mut focus, lib, &request)?;
    if code == "pack_voiceNote" {
        let row = p.source_mut(&source)?.layer_mut(&id)?;
        row.set("param_progress", 0, (f64::from(tick) * 0.39 / 60.).fract())?;
        let level = row.prop_mut("param_level")?;
        for frame in 0..64 {
            let i = f64::from(frame);
            level.set(
                frame,
                (0.50 * (0.72 * i).cos() + 0.37 * (0.28 * i).sin()).abs() + 0.04,
                true,
            )?;
        }
    }
    if kind == "mesh" {
        let row = p.source_mut(&source)?.layer_mut(&id)?;
        row.set("y", 0, 0.)?;
    }
    Ok((p, id))
}
