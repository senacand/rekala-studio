// SPDX-License-Identifier: MPL-2.0
//! Fill in controls introduced after the artist last saved a project.
//! Only add absent fields. Explicit channel ranges, keyframes, initial values,
//! rig metadata and external properties remain authoritative.
use super::*;

pub(super) struct Fields {
    types: Vec<Value>,
}
impl Fields {
    pub fn load() -> Result<Self> {
        let source = include_str!("../../catalog/controls.json");
        Ok(Self {
            types: serde_json::from_str(source.trim_start_matches('\u{feff}'))?,
        })
    }

    fn add(&self, l: &mut Layer, kind: &str, allowed: impl Fn(&str) -> bool) {
        let Some(template) = self.types.iter().find(|v| s(v, "kind") == kind) else {
            return;
        };
        for field in arr(template, "params") {
            let k = s(field, "id");
            if !allowed(k) || l.props.contains_key(k) {
                continue;
            }
            l.add_control(k, field, None);
        }
    }
    pub fn fill(&self, l: &mut Layer, doc: &Project, set: bool) {
        match l.kind.as_str(){
            "output" if !set => self.add(l,"output",|k|k=="backgroundAlpha"),
            "point"|"spot" => self.add(l,if l.kind=="spot"{"spot"}else{"point"},|k|matches!(k,"beam"|"coneAngle"|"coneSoft")),
            "directional"=>self.add(l,"directional",|k|k.starts_with("shadow")),
            "feed"=>self.add(l,"feed",|k|k.starts_with("clip")),
            "camera"=>self.add(l,"camera",|k|k.starts_with("outClip")||matches!(k,"defocus"|"focusDistance"|"focusRange"|"near"|"far"|"backgroundMode")),
            "effect" if !l.props.contains_key("fxRegion") => l.add_control("fxRegion",&json!({"label":"Affect","kind":"choice","min":0,"max":2,"value":0,"choices":["Whole image","Subject","Background"]}),None),
            _=>{}
        }
        let component = s(&l.meta, "component");
        if l.world() && (matches!(s(&l.meta, "type"), "Mesh" | "Model") || component == "script3d") {
            let axis = !matches!(l.kind.as_str(), "imagePlane" | "plane" | "floor")
                && !b(&l.meta, "slimMesh")
                && !b(&l.meta, "sceneTexture");
            self.add(l, "cube", |k| {
                matches!(k, "castShadow" | "renderLayer" | "subject")
            });
            if axis {
                for axis in ["X", "Y", "Z"] {
                    let key = format!("size{axis}");
                    if !l.props.contains_key(&key) {
                        l.add_control(&key,&json!({"label":format!("Scale {axis}"),"step":0.005,"min":0.001,"max":100,"value":1}),None);
                    }
                }
            }
        }
        let flat = matches!(
            l.kind.as_str(),
            "text" | "solid" | "ellipse" | "image" | "video" | "scene"
        ) || s(&l.meta, "component") == "script2d";
        if !flat {
            return;
        }
        let base = match l.kind.as_str() {
            "ellipse" => "ellipse",
            "solid" => "solid",
            "text" => "text",
            "video" => "video",
            _ => "image",
        };
        let image = matches!(l.kind.as_str(), "image" | "video");
        self.add(l, base, |k| {
            k.starts_with("clip")
                || matches!(
                    k,
                    "flipX" | "flipY" | "round" | "feather" | "shortCorner" | "thickness"
                )
                || !set && matches!(k, "inCamera" | "afterLayer")
                || image && matches!(k, "channel" | "invert")
        });
        if l.kind == "video" && !l.props.contains_key("holdFrame") {
            let frames = doc
                .asset(&l.asset)
                .map_or(MAX_TICKS, |v| int(v, "frames", MAX_TICKS));
            l.add_prop(
                "holdFrame",
                "Freeze frame",
                -1.,
                -1.,
                f64::from(frames.saturating_sub(1).max(0)),
                "integer",
            );
        }
        if l.kind == "text" {
            self.add(l, "text", |k| {
                !matches!(
                    k,
                    "visible"
                        | "text"
                        | "x"
                        | "y"
                        | "z"
                        | "rx"
                        | "ry"
                        | "rz"
                        | "scale"
                        | "width"
                        | "height"
                        | "r"
                        | "g"
                        | "b"
                        | "opacity"
                        | "blend"
                        | "weight"
                        | "align"
                        | "inCamera"
                        | "afterLayer"
                )
            });
            if l.bitmap_font(doc) {
                l.enable_alternates();
            }
        }
    }
}

/// Older files serialized Smooth even on untouched properties. Only upgrade
/// the implicit default. Preserve existing motion and any control-defined curve.
pub(super) fn unanimated_tracks(layer: &mut Layer) {
    for p in layer.props.values_mut() {
        let t = &mut p.track;
        if t.keys.is_empty()
            && !t.hold
            && matches!(t.curve.as_str(), "" | "smooth")
            && s(&p.meta, "curve").is_empty()
        {
            t.curve = Property::default_curve(&p.meta, t.hold).into();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn existing_type_gets_new_controls_exactly_once() -> Result<()> {
        let mut p = Project::blank("First");
        p.assets.push(Arc::new(
            json!({"id":"custom","kind":"font","path":"Assets/type.rekalafont"}),
        ));
        let mut l = Layer {
            kind: "text".into(),
            id: "layer".into(),
            space: "screen".into(),
            meta: Arc::new(json!({"fontId":"custom"})),
            ..Default::default()
        };
        l.add_prop("letters", "Reveal", 0.25, 0., 1., "number");
        let fields = Fields::load()?;
        fields.fill(&mut l, &p, false);
        assert_eq!(l.f("letters", 0, 1.), 0.25);
        assert_eq!(l.f("leading", 0, 0.), 1.);
        for id in ["capital", "letterSeed", "wander", "readUnit", "highlight"] {
            assert!(l.prop(id).is_some());
        }
        let once = l.clone();
        fields.fill(&mut l, &p, false);
        assert_eq!(once, l);
        Ok(())
    }
    #[test]
    fn legacy_models_have_three_independent_scales() -> Result<()> {
        let p = Project::blank("First");
        let mut l = Layer {
            kind: "model".into(),
            id: "hero".into(),
            space: "world".into(),
            meta: Arc::new(json!({"type":"Model"})),
            ..Default::default()
        };
        l.add_prop("sizeX", "Width", 2., 0.001, 100., "number");
        Fields::load()?.fill(&mut l, &p, false);
        assert_eq!(l.f("sizeX", 0, 0.), 2.);
        assert_eq!(l.f("sizeY", 0, 0.), 1.);
        assert_eq!(l.f("sizeZ", 0, 0.), 1.);
        Ok(())
    }

    #[test]
    fn manual_keys_are_linear_before_and_after_reset() -> Result<()> {
        let catalog = Catalog::load()?;
        for kind in ["text", "cube", "camera"] {
            let mut layer = catalog.create(kind, "Motion", 100)?;
            for _ in 0..2 {
                let x = layer.prop_mut("x")?;
                x.track.toggle(0)?;
                x.set(0, 0., false)?;
                x.set(40, 1., false)?;
                assert_eq!(x.track.curve, "linear");
                assert_eq!(x.at(10), 0.25);
                assert_eq!(x.at(30), 0.75);
                x.track.curve = "smooth".into();
                assert_eq!(x.at(10), 0.15625);
                layer.reset_property("x")?;
            }
        }
        let mut toggle = Property::from_control(&json!({"kind":"toggle"}), "title.visible", None);
        toggle.set(0, 0., true)?;
        toggle.set(40, 1., true)?;
        assert_eq!(toggle.at(39), 0.);
        assert_eq!(toggle.at(40), 1.);
        Ok(())
    }

    #[test]
    fn only_untouched_legacy_curves_change() -> Result<()> {
        let cat = Catalog::load()?;
        let mut doc = Project::blank("Original");
        let source = doc.add_source(&cat, "Main", false, 100)?;
        let mut layer = cat.create("cube", "Model", 100)?;
        for key in ["x", "y", "z"] {
            layer.prop_mut(key)?.track.curve = "smooth".into();
        }
        let x = layer.prop_mut("x")?;
        x.set(0, 0., true)?;
        x.set(40, 1., true)?;
        let id = layer.id.clone();
        doc.source_mut(&source)?.insert(layer);
        let mut saved = doc.encode(1)?;
        let (authored, _) = Project::decode(saved.clone())?;
        let untouched = authored
            .source(&source)
            .and_then(|s| s.layer(&id))
            .context("Model")?;
        assert_eq!(untouched.prop("y").context("Y")?.track.curve, "smooth");
        saved
            .as_object_mut()
            .context("Document")?
            .remove("linearKeyDefaults");
        let (mut legacy, _) = Project::decode(saved)?;
        let old = legacy.source_mut(&source)?.layer_mut(&id)?;
        assert_eq!(old.prop_mut("x")?.at(10), 0.15625);
        assert_eq!(old.prop_mut("y")?.track.curve, "linear");
        let z = old.prop_mut("z")?;
        z.set(0, 0., true)?;
        z.set(40, 1., true)?;
        assert_eq!(z.at(10), 0.25);
        Ok(())
    }
}
