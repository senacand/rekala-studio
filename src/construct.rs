// SPDX-License-Identifier: MPL-2.0
//! Native layer factories. UI, paste and automation all start with the same controls.
use crate::{animation::MAX_TICKS, model::*};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::sync::Arc;

pub mod kinds;

pub fn title_for(kind: &str) -> &'static str {
    kinds::find(kind).map_or("Object", |k| k.title)
}
impl Catalog {
    fn add_defaults(&self, r: &mut Layer, kind: &str) -> Result<()> {
        let spec = self
            .entry("controls", kind)
            .with_context(|| format!("No control definitions for {kind}"))?;
        for c in arr(spec, "params") {
            r.add_control(s(c, "id"), c, None)
        }
        Ok(())
    }
    pub fn create(&self, kind: &str, name: &str, ticks: i32) -> Result<Layer> {
        ensure!((1..=MAX_TICKS).contains(&ticks), "Choose a duration above zero");
        let caption = if name.is_empty() { title_for(kind) } else { name };
        let short;
        let name = if kind == "text" {
            short = caption
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .chars()
                .filter(|v| !v.is_control())
                .take(60)
                .collect::<String>();
            if short.is_empty() {
                title_for(kind)
            } else {
                short.as_str()
            }
        } else {
            caption
        };
        ensure!(valid_name(name), "Choose a short name for this layer");
        let kinds::Defaults {
            ty,
            space,
            component,
            art,
            controls,
            prefix,
        } = kinds::find(kind)
            .with_context(|| format!("Unknown object type {kind}"))?
            .defaults()
            .context("Add effects through a layer's effect stack")?;
        let mut r = Layer {
            id: uid(prefix),
            name: name.into(),
            kind: kind.into(),
            space: space.into(),
            length: ticks,
            speed: 1.,
            meta: Arc::new(json!({"type":ty,"component":component,"artKind":art,"source":"@studio"})),
            ..Default::default()
        };
        self.add_defaults(&mut r, controls)?;
        if kind == "plane" {
            r.props.remove("sizeZ");
            r.order.retain(|k| k != "sizeZ");
            for (key, value) in [
                ("rx", 90.),
                ("y", 0.),
                ("sizeX", 4.),
                ("sizeY", 4.),
                ("r", 0.76),
                ("g", 0.76),
                ("b", 0.76),
            ] {
                let field = r.prop_mut(key)?;
                field.track.initial = value;
                Arc::make_mut(&mut field.meta)["value"] = json!(value);
                if key.starts_with("size") {
                    field.label = if key == "sizeX" { "Width" } else { "Height" }.into();
                    field.step = 0.005;
                }
            }
            r.add_prop("lit", "Receive light", 1., 0., 1., "toggle");
        }
        if kind == "text" {
            r.set_text("text", caption)?;
        }
        if matches!(kind, "video" | "scene") {
            self.add_defaults(&mut r, "audio")?;
        }
        if kind == "scene" {
            r.set("width", 0, 32. / 9.)?;
            r.set("height", 0, 2.)?;
        }
        if matches!(kind, "set" | "model" | "script") {
            for c in ["r", "g", "b"] {
                r.set(c, 0, 1.)?;
            }
            r.set("y", 0, 0.)?;
        }
        if kind == "set" {
            r.props.retain(|k, _| {
                !matches!(
                    k.as_str(),
                    "subject" | "r" | "g" | "b" | "castShadow" | "sizeX" | "sizeY" | "sizeZ"
                )
            });
            r.order.retain(|k| r.props.contains_key(k));
            r.add_prop("phase", "Loop offset", 0., -1e6, 1e6, "integer");
        }
        Ok(r)
    }
    pub fn effect(&self, kind: &str, owner: &str, ticks: i32) -> Result<Layer> {
        let spec = self
            .entry("effects", kind)
            .with_context(|| format!("Unknown effect {kind}"))?;
        let mut r = Layer {
            id: uid("fx"),
            kind: "effect".into(),
            space: "effect".into(),
            name: s(spec, "name").into(),
            owner: owner.into(),
            speed: 1.,
            length: ticks,
            meta: Arc::new(
                json!({"type":"CameraEffect","effectType":kind,"description":s(spec,"description"),"template":s(spec,"name")}),
            ),
            ..Default::default()
        };
        r.effect_controls();
        for c in arr(spec, "params") {
            r.add_control(s(c, "id"), c, None);
        }
        Ok(r)
    }
}
impl Layer {
    fn effect_controls(&mut self) {
        self.add_prop("enabled", "Enabled", 1., 0., 1., "toggle");
        self.add_prop("scope", "Apply to", 0., 0., 1024., "integer");
        self.add_prop("order", "Effect order", 0., -999., 999., "integer");
        self.add_prop("fxRegion", "Affect", 0., 0., 2., "integer");
    }
    pub fn caption(&self) -> &str {
        if self.prop("text").is_some() {
            self.text("text")
        } else {
            &self.source
        }
    }
    pub fn meta_mut(&mut self) -> &mut Value {
        let v = Arc::make_mut(&mut self.meta);
        if !v.is_object() {
            *v = json!({})
        }
        v
    }
}
impl Layer {
    pub fn script_controls(&mut self, asset: &Value) {
        for param in arr(asset, "parameters") {
            self.add_control(&format!("param_{}", s(param, "id")), param, None);
        }
    }
    fn rig_controls(&mut self, asset: &Value) {
        for (index, name) in arr(asset, "joints").iter().enumerate() {
            let name = name.as_str().unwrap_or("Bone");
            for (id, label) in [
                ("rx", "Rotation X"),
                ("ry", "Rotation Y"),
                ("rz", "Rotation Z"),
                ("x", "Position X"),
                ("y", "Position Y"),
                ("z", "Position Z"),
            ] {
                let rot = id.starts_with('r');
                let limit = if rot { 7200. } else { 1000. };
                self.add_control(&format!("j{index}{id}"),&json!({"label":format!("{name} · {label}"),"bone":name,"step":if rot{0.2}else{0.001},"min":-limit,"max":limit}),None);
            }
        }
        for (index, name) in arr(asset, "morphs").iter().enumerate() {
            self.add_prop(
                &format!("m{index}"),
                name.as_str().unwrap_or("Shape"),
                0.,
                0.,
                100.,
                "number",
            );
        }
    }
}
impl Project {
    pub fn effect_layer(&self, lib: &Catalog, code: &str, owner: &str, ticks: i32) -> Result<Layer> {
        let Some(a) = self.asset(code) else {
            return lib.effect(code, owner, ticks);
        };
        let lut = s(a, "kind") == "lut";
        ensure!(lut || s(a, "scriptType") == "effect", "Choose a LUT or effect");
        let mut r = Layer {
            id: uid("fx"),
            asset: code.into(),
            kind: "effect".into(),
            space: "effect".into(),
            name: s(a, "name").into(),
            owner: owner.into(),
            speed: 1.,
            length: ticks,
            meta: Arc::new(
                json!({"type":"CameraEffect","effectType":if lut{"lut"}else{"script"},"description":s(a,"about")}),
            ),
            ..Default::default()
        };
        r.effect_controls();
        if lut {
            r.add_prop("strength", "Strength", 1., 0., 1., "number")
        } else {
            r.script_controls(a)
        }
        Ok(r)
    }
    pub fn add_source(&mut self, catalog: &Catalog, name: &str, is_set: bool, ticks: i32) -> Result<String> {
        ensure!(valid_name(name), "Enter a name");
        ensure!((1..=MAX_TICKS).contains(&ticks), "Choose a duration above zero");
        let id = uid("source");
        let mut sc = Source {
            id: id.clone(),
            name: name.into(),
            ticks,
            is_set,
            meta: Arc::new(json!({})),
            ..Default::default()
        };
        sc.insert(catalog.create("output", "Scene Output", ticks)?);
        self.sources.push(Arc::new(sc));
        Ok(id)
    }
    pub fn create_layer(
        &self,
        lib: &Catalog,
        sc: &Source,
        kind: &str,
        name: &str,
        asset: &str,
        source: &str,
    ) -> Result<Layer> {
        let mut row = if kind.starts_with("pack_") {
            lib.pack_object(kind, name, sc.ticks)?
        } else if kind == "script" && lib.entry("packs", asset).is_some() {
            let mut layer = lib.pack_object(asset, name, sc.ticks)?;
            ensure!(layer.canvas(), "Select a 2D collection item");
            let [w, h] = sc.dimensions(self);
            layer.set("width", 0, 2. * f64::from(w) / f64::from(h.max(1)))?;
            layer
        } else if kind == "script" {
            let a = self.asset(asset).context("Choose an imported Scripted Object")?;
            let two = match s(a, "scriptType") {
                "2d" => true,
                "3d" => false,
                _ => bail!("Choose a 2D or 3D Scripted Object"),
            };
            let mut l = lib.create(if two { "image" } else { "script" }, name, sc.ticks)?;
            l.asset = asset.into();
            l.kind = "script".into();
            if name.is_empty() {
                l.name = s(a, "name").into();
            }
            if two {
                l.meta_mut()["artKind"] = json!("script2d");
            }
            l.meta_mut()["component"] = json!(if two { "script2d" } else { "script3d" });
            l.script_controls(a);
            l
        } else {
            lib.create(kind, name, sc.ticks)?
        };
        if !source.is_empty() && row.world() && kind != "set" && kind != "camera" && !row.light() {
            ensure!(
                self.source(source)
                    .is_some_and(|child| !child.is_set && child.id != sc.id),
                "Choose another Scene as the texture"
            );
            row.source = source.into();
            row.meta_mut()["sceneTexture"] = json!(true);
        }
        if sc.is_set {
            ensure!(
                kinds::accepts_placement(true, &row.kind),
                "A Set cannot contain a camera, feed or audio. Use a Scene for those layers"
            );
            row.space = "world".into();
        }
        if matches!(kind, "scene" | "set") {
            let src = self.source(source).context("Select a source")?;
            ensure!(
                sc.id != src.id && src.is_set == (kind == "set"),
                "Invalid scene or Set reference"
            );
            row.source = src.id.clone();
            if name.is_empty() {
                row.name = src.name.clone();
            }
            if !src.is_set {
                let [w, h] = src.dimensions(self);
                let [sw, sh] = sc.dimensions(self);
                let ratio = f64::from(w) / f64::from(h.max(1));
                let height = 2. * (f64::from(sw) / f64::from(sh.max(1)) / ratio.max(0.001)).min(1.);
                row.set("width", 0, ratio * height)?;
                row.set("height", 0, height)?;
                row.length = src.ticks;
            }
        }
        if kind == "feed" {
            ensure!(
                sc.layer(source).is_some_and(|l| l.kind == "camera"),
                "Choose an existing camera"
            );
            row.source = source.into();
        }
        if matches!(kind, "model" | "audio" | "image" | "video") {
            let data = self.asset(asset).context("Choose an imported file")?;
            row.asset = asset.into();
            if matches!(kind, "image" | "video") {
                row.source = s(data, "path").into();
            }
            if name.is_empty() {
                row.name = s(data, "name").into();
            }
            if kind == "model" {
                row.rig_controls(data);
                row.meta_mut()["template"] = json!(asset);
            }
            if matches!(kind, "audio" | "video") {
                row.length = int(data, "frames", sc.ticks).max(1);
            }
            if matches!(kind, "video" | "image") {
                let ratio = n(data, "width", 16.) / n(data, "height", 9.).max(1.);
                let [w, h] = sc.dimensions(self);
                let size = 2. * (f64::from(w) / f64::from(h.max(1)) / ratio.max(0.001)).min(1.);
                row.set("width", 0, size * ratio)?;
                row.set("height", 0, size)?;
            }
        }
        if row.world() {
            row.projection_controls();
        }
        Ok(row)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalogs_are_usable() -> Result<()> {
        let lib = Catalog::load()?;
        for kind in kinds::ALL {
            if kind.is_layer() {
                let r = lib.create(kind.id, "", 50)?;
                assert!(!r.props.is_empty());
            }
        }
        for k in lib.all("effects") {
            lib.effect(s(k, "id"), "", 10)?;
        }
        assert_eq!(lib.all("effects").len(), 140);
        Ok(())
    }
    #[test]
    fn incompatible_and_recursive_placements() -> Result<()> {
        let lib = Catalog::load()?;
        let mut p = Project::blank("Blank");
        let id = p.add_source(&lib, "A", false, 300)?;
        let set = p.add_source(&lib, "B", true, 60)?;
        assert!(
            p.create_layer(&lib, p.source(&set).context("B")?, "camera", "", "", "")
                .is_err()
        );
        for (parent, child, kind) in [(&id, &set, "set"), (&set, &id, "scene")] {
            let row = p.create_layer(&lib, p.source(parent).context("parent")?, kind, "", "", child)?;
            p.source_mut(parent)?.insert(row);
        }
        assert!(p.validate().is_err());
        Ok(())
    }
}
