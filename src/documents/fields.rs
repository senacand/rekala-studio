// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::{audio::mix_mut, puppet::Pin, retime::Ramp};

pub(super) const MIX_FIELDS: &str =
    "stream solo guide detached link fadeIn fadeOut inCurve outCurve next curve duration align";
pub(super) struct Fields<'a> {
    pub lib: &'a Catalog,
    pub aliases: &'a Aliases,
    pub assets: &'a Aliases,
    pub project: &'a Project,
    pub links: &'a Bindings,
    pub source: &'a Source,
}
fn easing(v: &Value) -> Result<String> {
    let name = if let Some(c) = v.as_array() {
        ensure!(c.len() == 4, "Use four Bézier coordinates");
        format!(
            "bezier({},{},{},{})",
            num(&c[0])?,
            num(&c[1])?,
            num(&c[2])?,
            num(&c[3])?
        )
    } else {
        v.as_str()
            .context("Specify an easing preset or four Bézier coordinates")?
            .into()
    };
    ensure!(!name.is_empty() && valid_ease(&name), "Unknown easing {name}");
    Ok(name)
}
impl Fields<'_> {
    fn layer(&self, v: &Value) -> Result<String> {
        let id = lookup(v.as_str().context("Layer ID required")?, self.aliases)?;
        ensure!(self.source.layer(&id).is_some(), "Unknown layer {id}");
        Ok(id)
    }
    fn scalar(&self, kind: &str, k: &str, c: &Property, v: &Value) -> Result<f64> {
        if let Some(names) = self.links.refs(kind, k) {
            if k == "inCamera" && v == "canvas" {
                return Ok(0.);
            }
            let id = self.layer(v)?;
            let i = names
                .iter()
                .position(|x| *x == id)
                .context("Unknown effect target or source camera")?;
            let l = self.source.layer(&id).context("Reference missing")?;
            if k == "scope" {
                ensure!(
                    l.receives_fx(),
                    "Only a camera, canvas layer or output can receive effects"
                );
            } else {
                ensure!(l.kind == "camera", "Use a camera in this scene");
            }
            return Ok(i as f64);
        }
        let x = if v.is_boolean() && c.kind == "toggle" {
            if flag(v)? { 1. } else { 0. }
        } else if let Some(name) = v.as_str() {
            c.choices()
                .iter()
                .position(|v| v.as_str() == Some(name))
                .with_context(|| format!("Choose from {:?}", c.choices()))? as f64
        } else {
            num(v)?
        };
        ensure!(
            c.min >= c.max || (x >= c.min - 1e-6 && x <= c.max + 1e-6),
            "{} must be between {} and {}",
            c.label,
            c.min,
            c.max
        );
        ensure!(
            !matches!(&*c.kind, "integer" | "choice" | "toggle" | "enum") || x.fract() == 0.,
            "Use a whole number"
        );
        Ok(x)
    }
    fn keys(&self, kind: &str, k: &str, c: &Property, value: &Value) -> Result<Vec<Key>> {
        let a = value.as_array().context("Expected a list of keyframes")?;
        ensure!(a.len() <= MAX_TICKS as usize, "Too many keyframes");
        let mut prev = i32::MIN;
        let mut keys = Vec::with_capacity(a.len());
        for (i, row) in a.iter().enumerate() {
            let data = row
                .as_array()
                .filter(|a| (2..=5).contains(&a.len()))
                .with_context(|| {
                    format!("Key {i} needs a tick, value, optional slopes and optional easing")
                })?;
            let frame = integer(&data[0], -MAX_TICKS, MAX_TICKS)?;
            ensure!(
                frame > prev,
                "Keyframes must have increasing times. Key {i} at {frame} must follow {prev}"
            );
            prev = frame;
            let mut key = Key::new(
                frame,
                self.scalar(kind, k, c, &data[1])
                    .with_context(|| format!("Key {i}"))?,
            );
            if data.len() >= 4 {
                key.in_slope = num(&data[2])?;
                key.out_slope = num(&data[3])?;
                ensure!(
                    key.in_slope.abs() < 1e6 && key.out_slope.abs() < 1e6,
                    "Slope too large"
                );
            }
            if data.len() % 2 == 1 {
                ensure!(
                    !matches!(&*c.kind, "choice" | "integer" | "enum" | "toggle"),
                    "Switches change in a single step"
                );
                key.ease = easing(data.last().context("Missing easing")?)?;
            }
            keys.push(key);
        }
        Ok(keys)
    }
    pub(super) fn track(&self, l: &mut Layer, k: &str, row: &Value) -> Result<()> {
        let kind = l.kind.as_str();
        let val = if k == "text" && row.get("text").is_some() {
            ensure!(
                kind == "text" && row["values"].get(k).is_none(),
                "Use text once on a text layer"
            );
            row.get("text")
        } else {
            row["values"].get(k)
        };
        let points = row["keys"].get(k);
        let curve = row["curves"].get(k);
        let c = l.props.get_mut(k).with_context(|| {
            format!("Unknown property {k} on {kind}. Read the schema for available properties")
        })?;
        let mut tr = c.track.clone();
        if c.kind == "text" {
            ensure!(
                points.is_none() && curve.is_none(),
                "Text changes use separate layers"
            );
            let content = val.and_then(Value::as_str).context("Expected a string")?;
            crate::model::validate_content(k, content)?;
            if tr.text != content {
                tr.text = content.replace("\r\n", "\n").replace('\r', "\n");
            }
        } else {
            if let Some(value) = val {
                let lit = self.links.literal_from(&l.source, &l.owner, kind, k, tr.initial);
                if *value != lit {
                    tr.initial = self.scalar(kind, k, c, value)?;
                    if k == "scope" && kind == "effect" {
                        l.owner = self.layer(value)?;
                    }
                    if k == "source" && kind == "feed" {
                        l.source = self.layer(value)?;
                    }
                }
            }
            if let Some(v) = curve {
                let next = v.as_str().context("Expected a curve name")?;
                ensure!(next == tr.curve || valid_ease(next), "Unknown curve {next}");
                tr.curve = next.into();
            }
            if let Some(a) = points {
                tr.keys = self.keys(kind, k, c, a)?;
                ensure!(
                    !tr.keys.is_empty() || val.is_some(),
                    "Clearing keys requires a static value"
                );
            }
            if k == "scope" && kind == "effect" && !tr.keys.is_empty() {
                if !l.owner.is_empty()
                    && let Some(index) = self.links.targets.iter().position(|id| id == &l.owner)
                {
                    tr.initial = index as f64;
                }
                l.owner.clear();
            }
        }
        if tr != c.track {
            ensure!(!c.track.locked, "Locked property {}", c.label);
            ensure!(
                tr.extra.get("recording").is_none_or(Value::is_null),
                "A recording owns this property"
            );
            c.track = tr;
            if kind == "text" && k == "text" {
                l.source = c.track.text.clone();
            }
        }
        Ok(())
    }
    fn timing(&self, l: &mut Layer, row: &Value, added: bool) -> Result<()> {
        if let Some(v) = row.get("start") {
            l.start = integer(v, -MAX_TICKS, MAX_TICKS)?;
        }
        if let Some(v) = row.get("duration") {
            l.length = integer(v, 1, MAX_TICKS)?;
        } else if added && l.start > 0 {
            l.length = l.length.min((self.source.ticks - l.start).max(1));
        }
        if row.get("start").is_some() || row.get("duration").is_some() {
            ensure!(
                l.kind != "output" && l.end() > 0 && l.start < self.source.ticks,
                "Layer falls outside this timeline"
            );
        }
        if let Some(v) = row.get("sourceIn") {
            ensure!(
                b(&l.meta, "sceneTexture") || matches!(&*l.kind, "scene" | "audio" | "video"),
                "This layer does not use sourceIn"
            );
            let x = num(v)?;
            ensure!(
                x.abs() <= MAX_TICKS as f64,
                "Source position outside supported range"
            );
            l.offset = x;
            if added && l.kind == "scene" && row.get("duration").is_none() {
                let child = self.project.source(&l.source).context("Missing nested Scene")?;
                ensure!(
                    x >= 0. && x < child.ticks as f64,
                    "Source in must be inside the nested Scene"
                );
                l.length = l.length.min((child.ticks as f64 - x).ceil() as i32);
            }
        }
        if row.get("speed").is_some() || row.get("loop").is_some() || row.get("ramp").is_some() {
            ensure!(
                matches!(&*l.kind, "audio" | "video"),
                "Speed, loop and ramp require audio or video"
            );
            if let Some(x) = row.get("speed") {
                let rate = num(x)?;
                ensure!(
                    (0.05..=8.).contains(&rate.abs()),
                    "Use a speed between 0.05× and 8×"
                );
                l.speed = rate;
            }
            if let Some(x) = row.get("loop") {
                l.repeat = flag(x)?;
            }
            if let Some(x) = row.get("ramp") {
                if x.is_object() {
                    allow(x, "mode span phase points")?;
                }
                let ramp = Ramp::from_document(x, l.length)?;
                if Some(&ramp) != l.ramp().as_ref() {
                    l.put_ramp(ramp)?;
                }
            }
        }
        if let Some(mix) = row.get("audio") {
            ensure!(l.audio(), "Layer has no audio controls");
            allow(mix, MIX_FIELDS)?;
            for (key, value) in fields(row, "audio")? {
                let value = match &**key {
                    "solo" | "guide" | "detached" => json!(flag(value)?),
                    "stream" => json!(integer(value, 0, 1024)?),
                    "fadeIn" | "fadeOut" | "duration" => json!(integer(value, 0, MAX_TICKS)?),
                    "align" => json!(integer(value, -1, 1)?),
                    "link" | "next" if value.is_null() || value == "" => json!(""),
                    "link" | "next" => {
                        let id = self.layer(value)?;
                        ensure!(id != l.id, "Cannot link audio to itself");
                        json!(id)
                    }
                    _ => json!(value.as_str().context("Choose an audio curve")?),
                };
                if l.meta["mix"][key] != value {
                    mix_mut(l)[key] = value;
                }
            }
        }
        Ok(())
    }
    pub fn update(&self, l: &mut Layer, row: &Value, added: bool) -> Result<()> {
        allow(
            row,
            "id new kind name asset source material materials plane caption font family start duration sourceIn speed loop ramp audio values text keys curves pins",
        )?;
        if let Some(t) = row.get("kind") {
            let expected = t.as_str().context("Enter an object type")?;
            let imported = l.effect() && !l.asset.is_empty() && lookup(expected, self.assets)? == l.asset;
            ensure!(
                kind_of(l) == expected
                    || imported
                    || self.source.is_set && expected == "setPreview" && l.kind == "output",
                "Cannot change a layer's type"
            );
        }
        if let Some(x) = row.get("name")
            && x != &l.name
        {
            l.name = name(x)?.into();
        }
        if let Some(x) = row.get("plane") {
            let world = flag(x)?;
            ensure!(!self.source.is_set || world, "A Set only accepts 3D placements");
            if world != l.world() {
                l.place(world)?;
            }
        }
        if let Some(pins) = row.get("pins") {
            let list = pins.as_array().context("Use an array of puppet pins")?;
            let pins = list
                .iter()
                .map(|v| {
                    allow(v, "id name bind")?;
                    Pin::parse(v)
                })
                .collect::<Result<Vec<_>>>()?;
            l.set_pins(&pins)?;
        }
        if let Some(mat) = row.get("material") {
            let id = if mat.is_null() {
                String::new()
            } else {
                lookup(name(mat)?, self.assets)?
            };
            if id != s(&l.meta, "lookId") {
                self.project.assign_material(self.lib, l, &id)?;
            }
        }
        if let Some(font) = row.get("font") {
            let id = if font.is_null() {
                String::new()
            } else {
                lookup(name(font)?, self.assets)?
            };
            if id != s(&l.meta, "fontId") {
                ensure!(
                    l.kind == "text"
                        && (id.is_empty() || self.project.asset(&id).is_some_and(|x| s(x, "kind") == "font")),
                    "Choose a font for a text layer"
                );
                l.meta_mut()["fontId"] = json!(id);
                l.meta_mut()["fontFamily"] = json!("");
            }
        }
        if let Some(v) = row.get("family") {
            let family = v.as_str().context("Font family required")?;
            if family != s(&l.meta, "fontFamily") {
                ensure!(row.get("font").is_none(), "Choose font or family");
                l.set_face(None, family)?;
            }
        }
        if let Some(v) = row.get("caption") {
            ensure!(l.kind == "text", "Captions must be text");
            if b(&l.meta, "caption") != flag(v)? {
                l.meta_mut()["caption"] = v.clone();
            }
        }
        self.materials(l, row)?;
        self.timing(l, row, added)?;
        let mut keys = BTreeSet::new();
        for field in ["values", "keys", "curves"] {
            for (k, _) in fields(row, field)? {
                keys.insert(k.as_str());
            }
        }
        if row.get("text").is_some() {
            keys.insert("text");
        }
        for key in keys {
            let field = ["values", "keys", "curves"]
                .into_iter()
                .find(|field| row[*field].get(key).is_some())
                .unwrap_or("values");
            self.track(l, key, row)
                .with_context(|| format!("{field}.{key} ({})", l.name))?;
        }
        Ok(())
    }
}
impl Bindings {
    fn literal_from(&self, src: &str, owner: &str, kind: &str, key: &str, x: f64) -> Value {
        if key == "scope" && !owner.is_empty() {
            return json!(owner);
        }
        if key == "source" && kind == "feed" && !src.is_empty() {
            return json!(src);
        }
        if let Some(r) = self.refs(kind, key) {
            if x == 0. && key == "inCamera" {
                return json!("canvas");
            }
            if let Some(id) = r.get(x as usize) {
                return json!(id);
            }
        }
        json!(x)
    }
}
