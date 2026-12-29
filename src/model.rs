// SPDX-License-Identifier: MPL-2.0
//! Shared, renderer-independent scene graph for the UI, stdio and background exports.
use crate::animation::*;
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, HashSet},
    path::{Path, PathBuf},
    sync::Arc,
};

pub fn uid(prefix: &str) -> String {
    format!("{prefix}_{:.12}", uuid::Uuid::new_v4().simple().to_string())
}
pub fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or_default()
}
pub fn n(v: &Value, k: &str, d: f64) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or(d)
}
pub fn int(v: &Value, k: &str, d: i32) -> i32 {
    v.get(k)
        .and_then(Value::as_i64)
        .and_then(|x| i32::try_from(x).ok())
        .unwrap_or(d)
}
pub fn b(v: &Value, k: &str) -> bool {
    v.get(k).and_then(Value::as_bool) == Some(true)
}
pub fn arr<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    v.get(k).and_then(Value::as_array).map_or(&[], |x| x.as_slice())
}
pub fn valid_name(t: &str) -> bool {
    !t.trim().is_empty() && t.chars().count() <= 100 && !t.chars().any(char::is_control)
}
pub fn slug(t: &str) -> String {
    let safe: String = t
        .chars()
        .filter(|c| !c.is_control() && !"<>:\"/\\|?*".contains(*c))
        .take(120)
        .collect();
    let safe = safe.trim().trim_matches('.').trim();
    if safe.is_empty() {
        "Untitled".into()
    } else {
        safe.into()
    }
}
pub fn relative(path: &str) -> Result<PathBuf> {
    ensure!(
        !path.is_empty()
            && !path.contains(':')
            && !path.contains('\0')
            && !path
                .split(['/', '\\'])
                .any(|p| p.is_empty() || p == "." || p == ".."),
        "Use a project-relative file path"
    );
    let p = PathBuf::from(path.replace('\\', "/"));
    ensure!(
        p.components()
            .all(|q| matches!(q, std::path::Component::Normal(_))),
        "Path outside project"
    );
    Ok(p)
}
pub fn resolve(root: &Path, path: &str) -> Result<PathBuf> {
    let file = root
        .join(relative(path)?)
        .canonicalize()
        .with_context(|| format!("Missing file {path}"))?;
    ensure!(
        file.starts_with(root.canonicalize()?) && file.is_file(),
        "File is outside project {path}"
    );
    Ok(file)
}
pub const CATALOGS: [(&str, &str); 9] = [
    ("recipes", include_str!("../catalog/recipes.json")),
    ("grades", include_str!("../catalog/grades.json")),
    ("controls", include_str!("../catalog/controls.json")),
    ("effects", include_str!("../catalog/effects.json")),
    ("transitions", include_str!("../catalog/cuts.json")),
    ("styles", include_str!("../catalog/styles.json")),
    ("motion", include_str!("../catalog/motion.json")),
    ("packs", include_str!("../catalog/packs.json")),
    ("actions", include_str!("../catalog/actions.json")),
];
#[derive(Clone)]
pub struct Catalog(pub BTreeMap<&'static str, Vec<Value>>);
impl Catalog {
    pub fn load() -> Result<Self> {
        let mut data = BTreeMap::new();
        for (name, source) in CATALOGS {
            data.insert(
                name,
                serde_json::from_str(source.trim_start_matches('\u{feff}'))
                    .with_context(|| format!("Invalid {name} catalog"))?,
            );
        }
        Ok(Self(data))
    }
    pub fn all(&self, table: &str) -> &[Value] {
        self.0.get(table).map_or(&[], Vec::as_slice)
    }
    pub fn entry(&self, table: &str, key: &str) -> Option<&Value> {
        self.all(table)
            .iter()
            .find(|x| s(x, if table == "controls" { "kind" } else { "id" }) == key)
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Property {
    pub label: String,
    pub kind: String,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub meta: Arc<Value>,
    pub track: Track,
}
pub fn validate_content(k: &str, text: &str) -> Result<()> {
    if k.starts_with("param_") {
        ensure!(
            text.chars().count() <= 512 && !text.chars().any(char::is_control),
            "Use a single line of up to 512 characters"
        );
    } else {
        ensure!(
            text.len() <= 65536 && text.chars().count() <= 16384,
            "Text is too long"
        );
        ensure!(
            text.chars()
                .all(|c| !c.is_control() || matches!(c, '\n' | '\t' | '\r')),
            "Unsupported control character"
        );
    }
    Ok(())
}
impl Property {
    pub fn choices(&self) -> &[Value] {
        let options = arr(&self.meta, "options");
        if options.is_empty() {
            arr(&self.meta, "choices")
        } else {
            options
        }
    }
    /// A control may declare its own easing. Manual keys on continuous
    /// properties move at constant speed unless the user chooses a curve.
    pub(crate) fn default_curve(v: &Value, hold: bool) -> &str {
        let curve = s(v, "curve");
        if hold {
            "hold"
        } else if curve.is_empty() || !valid_ease(curve) {
            "linear"
        } else {
            curve
        }
    }

    pub fn from_control(v: &Value, id: &str, track: Option<Track>) -> Self {
        let mut kind = s(v, "kind").to_owned();
        if kind.is_empty() {
            kind = "number".into()
        }
        let flat = matches!(kind.as_str(), "integer" | "toggle" | "choice" | "enum" | "text");
        let start = n(v, "start", n(v, "value", 0.));
        let tick = track.unwrap_or_else(|| Track {
            id: id.into(),
            initial: start,
            text: s(v, "text").into(),
            curve: Self::default_curve(v, flat).into(),
            hold: flat,
            ..Default::default()
        });
        Self {
            label: s(v, "label").into(),
            kind,
            min: n(v, "min", -1e6),
            max: n(v, "max", 1e6),
            step: n(v, "step", if flat { 1. } else { 0.01 }),
            meta: Arc::new(v.clone()),
            track: tick,
        }
    }
    pub fn at(&self, t: i32) -> f64 {
        let v = self.track.at(t);
        if self.min < self.max {
            v.clamp(self.min, self.max)
        } else {
            v
        }
    }
    pub fn set(&mut self, t: i32, mut v: f64, key: bool) -> Result<()> {
        ensure!(self.kind != "text" && v.is_finite(), "Invalid numeric value");
        if matches!(self.kind.as_str(), "integer" | "toggle" | "enum" | "choice") {
            v = v.round()
        }
        if self.min < self.max {
            v = v.clamp(self.min, self.max)
        }
        self.track.set(t, v, key)
    }
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Folder {
    pub id: String,
    pub name: String,
    pub members: Vec<String>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layer {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub space: String,
    pub asset: String,
    pub source: String,
    pub owner: String,
    pub folder: String,
    pub start: i32,
    pub length: i32,
    pub offset: f64,
    pub speed: f64,
    pub repeat: bool,
    pub locked: bool,
    pub props: BTreeMap<String, Property>,
    pub order: Vec<String>,
    pub meta: Arc<Value>,
}
impl Layer {
    fn validate(&self, is_set: bool) -> Result<()> {
        ensure!(
            self.length > 0
                && self.length <= MAX_TICKS
                && self.start.unsigned_abs() <= MAX_TICKS as u32
                && self.offset.is_finite()
                && self.speed.is_finite(),
            "Invalid timing for {}",
            self.name
        );
        if is_set {
            ensure!(
                self.kind != "camera" && !self.canvas() && self.kind != "audio",
                "Sets contain 3D objects, lights and surfaces only"
            );
        }
        for c in self.props.values() {
            ensure!(
                c.track.keys.windows(2).all(|pair| pair[0].frame < pair[1].frame),
                "Unordered or duplicate keys in {}",
                c.track.id
            );
            ensure!(
                c.min.is_finite()
                    && c.max.is_finite()
                    && c.track.initial.is_finite()
                    && c.track.keys.iter().all(|k| k.value.is_finite()
                        && k.frame.unsigned_abs() <= MAX_TICKS as u32
                        && valid_ease(&k.ease)),
                "Invalid track {}",
                c.track.id
            );
        }
        Ok(())
    }
    pub fn prop(&self, k: &str) -> Option<&Property> {
        self.props.get(k)
    }
    pub fn prop_mut(&mut self, k: &str) -> Result<&mut Property> {
        ensure!(!self.locked, "Layer is locked");
        self.props
            .get_mut(k)
            .with_context(|| format!("Unknown property {k}"))
    }
    pub fn v(&self, k: &str, t: i32, d: f64) -> f64 {
        self.props.get(k).map_or(d, |c| c.at(t))
    }
    pub fn f(&self, k: &str, t: i32, d: f32) -> f32 {
        self.v(k, t, d as f64) as f32
    }
    pub fn text(&self, k: &str) -> &str {
        self.prop(k).map_or("", |p| &p.track.text)
    }
    pub fn xyz(&self, t: i32) -> glam::Vec3 {
        glam::Vec3::new(self.f("x", t, 0.), self.f("y", t, 0.), self.f("z", t, 0.))
    }
    pub fn rgb(&self, t: i32) -> [f32; 3] {
        [self.f("r", t, 1.), self.f("g", t, 1.), self.f("b", t, 1.)]
    }
    pub fn end(&self) -> i32 {
        self.start.saturating_add(self.length)
    }
    pub fn layer_time(&self, t: i32) -> f64 {
        self.retimed(f64::from(t)).0
    }
    pub fn video_tick(&self, t: i32, span: i32) -> i32 {
        let hold = self.f("holdFrame", t, -1.).round() as i32;
        if hold >= 0 {
            hold.min((span - 1).max(0))
        } else {
            self.time(t, span)
        }
    }
    pub fn time(&self, t: i32, span: i32) -> i32 {
        let f = self.layer_time(t).floor() as i32;
        if self.repeat || self.kind == "set" {
            f.rem_euclid(span.max(1))
        } else {
            f.clamp(0, span.saturating_sub(1).max(0))
        }
    }
    pub fn visible(&self, t: i32) -> bool {
        t >= self.start && t < self.end() && self.v(self.visibility(), t, 1.) >= 0.5
    }
    pub fn visibility(&self) -> &'static str {
        if self.props.contains_key("enabled") {
            "enabled"
        } else {
            "visible"
        }
    }
    pub fn world(&self) -> bool {
        self.space == "world" || self.space == "3d" || self.kind == "camera"
    }
    pub fn effect(&self) -> bool {
        self.kind == "effect"
    }
    /// Screen artwork keeps its local effect stack when projected onto a 3D plane.
    pub fn receives_fx(&self) -> bool {
        self.canvas()
            || self.kind == "output"
            || self.world()
                && matches!(
                    self.kind.as_str(),
                    "video"
                        | "scene"
                        | "image"
                        | "imagePlane"
                        | "text"
                        | "solid"
                        | "ellipse"
                        | "script2d"
                        | "script"
                )
                && s(&self.meta, "component") != "script3d"
    }
    pub fn surface_crop(&self) -> bool {
        self.world()
            && !self.camera_rect()
            && self.receives_fx()
            && ["clipLeft", "clipTop", "clipRight", "clipBottom"]
                .iter()
                .all(|k| self.prop(k).is_some())
    }
    /// A layer with its own movable, trimmable span in the timeline.
    /// Effects use their enable tracks. Scene Output spans the entire Scene.
    pub fn has_clip(&self) -> bool {
        self.kind != "output" && !self.effect()
    }
    /// A Scene mapped as a texture does not participate in sequence edits.
    pub fn picture_clip(&self) -> bool {
        self.kind == "video" || self.kind == "scene" && !self.displays_scene()
    }
    pub fn canvas(&self) -> bool {
        self.space == "screen" || self.kind == "camera" || self.kind == "feed"
    }
    pub fn audio(&self) -> bool {
        matches!(self.kind.as_str(), "audio" | "video" | "scene") && self.props.contains_key("gainDb")
    }
    pub fn light(&self) -> bool {
        matches!(self.kind.as_str(), "point" | "spot" | "directional")
    }
    pub fn set_id(&mut self, id: &str) {
        self.id = id.into();
        for (k, p) in &mut self.props {
            p.track.id = format!("{id}.{k}");
        }
    }
    pub fn add_prop(&mut self, k: &str, label: &str, val: f64, lo: f64, hi: f64, kind: &str) {
        self.add_control(
            k,
            &json!({"label":label,"start":val,"min":lo,"max":hi,"kind":kind}),
            None,
        )
    }
    pub fn add_control(&mut self, k: &str, c: &Value, tr: Option<Track>) {
        if !self.props.contains_key(k) {
            self.order.push(k.into())
        }
        self.props.insert(
            k.into(),
            Property::from_control(c, &format!("{}.{k}", self.id), tr),
        );
    }
    pub fn set(&mut self, k: &str, t: i32, v: f64) -> Result<()> {
        self.prop_mut(k)?.set(t, v, false)
    }
    pub fn set_text(&mut self, k: &str, text: &str) -> Result<()> {
        validate_content(k, text)?;
        let p = self.prop_mut(k)?;
        ensure!(
            !p.track.locked && p.kind == "text",
            "Property does not accept text"
        );
        p.track.text = text.into();
        if k == "text" && self.kind == "text" {
            self.source = text.into();
        }
        Ok(())
    }
    pub fn rename_copy(&mut self) {
        self.set_id(&uid("obj"));
        self.name = format!("{} copy", self.name);
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Source {
    pub id: String,
    pub name: String,
    pub is_set: bool,
    pub ticks: i32,
    pub width: u32,
    pub height: u32,
    pub layers: Vec<Arc<Layer>>,
    pub folders: Vec<Folder>,
    pub meta: Arc<Value>,
}
impl Source {
    pub fn layer(&self, id: &str) -> Option<&Layer> {
        self.layers.iter().find(|r| r.id == id).map(Arc::as_ref)
    }
    pub fn layer_mut(&mut self, id: &str) -> Result<&mut Layer> {
        self.layers
            .iter_mut()
            .find(|r| r.id == id)
            .map(Arc::make_mut)
            .with_context(|| format!("Layer {id} does not exist"))
    }
    pub fn effect_owner<'a>(&'a self, r: &'a Layer, t: i32) -> &'a str {
        if !r.owner.is_empty() {
            return &r.owner;
        }
        let slot = r.f("scope", t, 0.).round() as usize;
        arr(&self.meta, "targets")
            .get(slot)
            .and_then(|v| v.as_str())
            .or_else(|| self.output().map(|x| x.id.as_str()))
            .unwrap_or_default()
    }
    pub fn effect_stack(&self, owner: &str, t: i32) -> Vec<&Layer> {
        let mut stack = self
            .layers
            .iter()
            .filter(|x| x.effect() && self.effect_owner(x, t) == owner)
            .map(Arc::as_ref)
            .collect::<Vec<_>>();
        stack.sort_by_key(|l| l.f("order", t, 0.) as i32);
        stack
    }
    pub fn output(&self) -> Option<&Layer> {
        self.layers.iter().find(|r| r.kind == "output").map(Arc::as_ref)
    }
    pub fn dimensions(&self, d: &Project) -> [u32; 2] {
        if self.width > 0 && self.height > 0 {
            [self.width, self.height]
        } else {
            [d.width, d.height]
        }
    }
    /// The end of picture edits excludes the guide track, titles, and Scene Output.
    pub fn sequence_end(&self) -> i32 {
        self.layers
            .iter()
            .filter(|v| v.picture_clip())
            .map(|l| l.end())
            .max()
            .unwrap_or(0)
    }
    pub fn insert_picture(&mut self, r: Layer) {
        if !r.picture_clip() {
            self.insert(r);
            return;
        }
        let index = self
            .layers
            .iter()
            .position(|v| v.picture_clip() || v.kind == "camera")
            .unwrap_or(self.layers.len());
        self.layers.insert(index, Arc::new(r));
    }
    pub fn insert(&mut self, r: Layer) {
        let pos = usize::from(self.layers.first().is_some_and(|l| l.kind == "output"));
        self.layers.insert(pos, Arc::new(r));
    }
    pub fn resize(&mut self, ticks: i32) -> Result<()> {
        ensure!((1..=MAX_TICKS).contains(&ticks), "Invalid scene length");
        for r in &mut self.layers {
            if r.kind == "output"
                || r.start == 0
                    && r.length == self.ticks
                    && !matches!(r.kind.as_str(), "video" | "audio" | "scene")
            {
                Arc::make_mut(r).length = ticks;
            }
        }
        self.ticks = ticks;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Project {
    pub grants: crate::extensions::Grants,
    pub(crate) media_files: crate::media::links::MediaFiles,
    pub id: String,
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub rate: i32,
    pub sources: Vec<Arc<Source>>,
    pub assets: Vec<Arc<Value>>,
    pub meta: Arc<Value>,
    pub seq: Arc<Value>,
}
impl Project {
    pub fn blank(title: &str) -> Self {
        Self {
            grants: Default::default(),
            media_files: Default::default(),
            id: uuid::Uuid::new_v4().simple().to_string(),
            title: title.to_string(),
            width: 3840,
            height: 2160,
            rate: 60,
            sources: vec![],
            assets: vec![],
            meta: Arc::new(json!({})),
            seq: Arc::new(json!({})),
        }
    }
    pub fn source(&self, id: &str) -> Option<&Source> {
        if id == "main" {
            return self.sources.iter().find(|r| !r.is_set).map(Arc::as_ref);
        }
        self.sources.iter().find(|r| r.id == id).map(Arc::as_ref)
    }
    pub fn source_mut(&mut self, id: &str) -> Result<&mut Source> {
        self.sources
            .iter_mut()
            .find(|r| if id == "main" { !r.is_set } else { r.id == id })
            .map(Arc::make_mut)
            .with_context(|| format!("Scene or Set {id} does not exist"))
    }
    pub fn find(&self, id: &str) -> Option<(&Source, &Layer)> {
        self.sources
            .iter()
            .find_map(|r| r.layer(id).map(|l| (r.as_ref(), l)))
    }
    pub fn asset(&self, id: &str) -> Option<&Value> {
        self.assets.iter().find(|a| s(a, "id") == id).map(Arc::as_ref)
    }
    /// Validate a pointer sample against the already validated document it
    /// was cloned from. Shared scenes and layers cannot have changed. Recheck
    /// the whole graph if IDs, source links, dimensions or assets are edited.
    pub(crate) fn validate_drag(&self, base: &Self) -> Result<()> {
        if (self.width, self.height, self.rate) != (base.width, base.height, base.rate)
            || self.sources.len() != base.sources.len()
            || self.assets.len() != base.assets.len()
            || !self
                .assets
                .iter()
                .zip(&base.assets)
                .all(|(a, b)| Arc::ptr_eq(a, b))
        {
            return self.validate();
        }
        let mut bindings = false;
        for (sc, old) in self.sources.iter().zip(&base.sources) {
            if Arc::ptr_eq(sc, old) {
                continue;
            }
            if sc.id != old.id
                || sc.is_set != old.is_set
                || sc.ticks != old.ticks
                || sc.width != old.width
                || sc.height != old.height
                || sc.layers.len() != old.layers.len()
            {
                return self.validate();
            }
            for (layer, prior) in sc.layers.iter().zip(&old.layers) {
                if Arc::ptr_eq(layer, prior) {
                    continue;
                }
                if layer.id != prior.id
                    || layer.kind != prior.kind
                    || layer.source != prior.source
                    || layer.asset != prior.asset
                    || layer.references_source() != prior.references_source()
                {
                    return self.validate();
                }
                layer.validate(sc.is_set)?;
                bindings |= layer.meta.get("slotBindings").is_some();
            }
        }
        if bindings {
            self.validate_surfaces()?;
        }
        Ok(())
    }

    /// Validated snapshots use copy-on-write. Skip shared subtrees when
    /// deciding whether to redraw, mark a project dirty, or record an undo.
    pub(crate) fn same_snapshot(&self, other: &Self) -> bool {
        let Self {
            grants,
            media_files: _,
            id,
            title,
            width,
            height,
            rate,
            sources,
            assets,
            meta,
            seq,
        } = self;
        id == &other.id
            && title == &other.title
            && width == &other.width
            && height == &other.height
            && rate == &other.rate
            && grants == &other.grants
            && sources.len() == other.sources.len()
            && assets.len() == other.assets.len()
            && sources.iter().zip(&other.sources).all(|(a, b)| {
                if Arc::ptr_eq(a, b) {
                    return true;
                }
                let Source {
                    id,
                    name,
                    is_set,
                    ticks,
                    width,
                    height,
                    layers,
                    folders,
                    meta,
                } = a.as_ref();
                id == &b.id
                    && name == &b.name
                    && is_set == &b.is_set
                    && ticks == &b.ticks
                    && width == &b.width
                    && height == &b.height
                    && layers.len() == b.layers.len()
                    && layers
                        .iter()
                        .zip(&b.layers)
                        .all(|(row, other)| Arc::ptr_eq(row, other) || row == other)
                    && folders == &b.folders
                    && (Arc::ptr_eq(meta, &b.meta) || meta == &b.meta)
            })
            && (Arc::ptr_eq(meta, &other.meta) || meta == &other.meta)
            && (Arc::ptr_eq(seq, &other.seq) || seq == &other.seq)
            && assets
                .iter()
                .zip(&other.assets)
                .all(|(a, b)| Arc::ptr_eq(a, b) || a == b)
    }

    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.width >= 2 && self.height >= 2 && self.width <= 8192 && self.height <= 8192,
            "Frame size is out of range"
        );
        Rate::from_code(self.rate)?;
        ensure!(
            self.sources.len() <= 4096 && self.assets.len() <= 8192,
            "Project is too large"
        );
        let mut ids = HashSet::new();
        for a in &self.assets {
            crate::media::links::validate(a)?;
            ensure!(
                !s(a, "id").is_empty() && ids.insert(s(a, "id")),
                "Duplicate asset"
            );
        }
        for sc in &self.sources {
            ensure!(
                !sc.id.is_empty() && ids.insert(&sc.id),
                "Duplicate scene {}",
                sc.name
            );
            ensure!(
                (1..=MAX_TICKS).contains(&sc.ticks),
                "Invalid duration for {}",
                sc.name
            );
            ensure!(
                sc.width <= 8192 && sc.height <= 8192,
                "Invalid frame size for {}",
                sc.name
            );
            for r in &sc.layers {
                ensure!(!r.id.is_empty() && ids.insert(&r.id), "Duplicate layer {}", r.id);
                r.validate(sc.is_set)?;
            }
        }
        self.validate_surfaces()?;
        let mut depth = BTreeMap::new();
        for src in &self.sources {
            self.graph(src, &mut vec![], &mut depth)?;
        }
        Ok(())
    }
    fn graph<'a>(
        &'a self,
        src: &'a Source,
        visiting: &mut Vec<&'a str>,
        memo: &mut BTreeMap<&'a str, usize>,
    ) -> Result<usize> {
        if let Some(d) = memo.get(src.id.as_str()) {
            return Ok(*d);
        }
        ensure!(visiting.len() < 32, "Nesting depth exceeds 32");
        if visiting.contains(&src.id.as_str()) {
            bail!("A Scene or Set cannot contain itself. Cycle in {}", src.name)
        }
        visiting.push(&src.id);
        let mut depth = 1;
        for l in src.layers.iter().filter(|l| l.references_source()) {
            let child = self
                .source(&l.source)
                .with_context(|| format!("Unknown source on {}", l.name))?;
            ensure!(
                (l.kind == "set") == child.is_set,
                "Source type mismatch for {}",
                l.name
            );
            depth = depth.max(1 + self.graph(child, visiting, memo)?);
        }
        ensure!(depth <= 32, "Nesting depth exceeds 32");
        visiting.pop();
        memo.insert(&src.id, depth);
        Ok(depth)
    }
}
