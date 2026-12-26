// SPDX-License-Identifier: MPL-2.0
//! Translate version 1 composition recipes into ordinary declarative edits.
//! No embedded code, engine IDs, editor state or grants survive translation.
use super::*;
use crate::{
    editor::{Editor, Focus},
    packs::Collection,
};
fn bind(key: &str, table: &Aliases) -> Result<String> {
    table
        .get(key)
        .cloned()
        .with_context(|| format!("Unresolved recipe reference {key}"))
}
fn media_ref(key: &str, table: &Aliases, lib: &Catalog) -> Result<String> {
    if lib.entry("packs", key).is_some() {
        Ok(key.into())
    } else {
        bind(key, table)
    }
}
struct Recipe<'a> {
    assets: Aliases,
    scenes: Aliases,
    lib: &'a Catalog,
}
impl Recipe<'_> {
    fn input(&self, local: &Aliases, item: &Value, span: i32) -> Result<Value> {
        allow(
            item,
            "id kind name asset material source inside plane folder text font start sourceIn duration effects values keys curves",
        )?;
        let mut dst = json!({"values":{},"keys":{},"curves":{}});
        let kind = s(item, "kind");
        for k in ["name", "kind", "plane", "text"] {
            if let Some(x) = item.get(k).filter(|x| !x.is_null()) {
                dst[k] = x.clone()
            }
        }
        if kind == "imagePlane" {
            dst["kind"] = json!("image");
            dst["plane"] = json!(true);
        }
        for key in ["material", "asset", "font"] {
            if let Some(x) = item.get(key).filter(|x| !x.is_null()) {
                dst[key] = json!(media_ref(name(x)?, &self.assets, self.lib)?);
            }
        }
        for k in ["values", "keys", "curves"] {
            if item.get(k).is_some() {
                let _ = fields(item, k)?;
                dst[k] = item[k].clone();
            }
        }
        for (field, keys) in fields(item, "keys")? {
            for pt in keys.as_array().context("Expected key rows")? {
                let row = pt
                    .as_array()
                    .filter(|r| matches!(r.len(), 2 | 4))
                    .context("Use [tick,value] and optional slopes")?;
                integer(&row[0], 0, span - 1)?;
            }
            if dst["curves"].get(field).is_none() {
                dst["curves"][field] = json!("linear");
            }
        }
        if let Some(x) = item.get("inside").filter(|x| !x.is_null()) {
            dst["values"]["inCamera"] = json!(bind(name(x)?, local)?)
        }
        let start = integer(item.get("start").unwrap_or(&Value::from(0)), 0, span - 1)?;
        if let Some(x) = item.get("duration") {
            let len = integer(x, 0, span - start)?;
            if len > 0 {
                dst["duration"] = json!(len)
            }
        }
        if start > 0 {
            dst["start"] = json!(start)
        }
        if let Some(x) = item.get("sourceIn") {
            let tick = integer(x, 0, MAX_TICKS)?;
            if tick > 0 {
                dst["sourceIn"] = json!(tick);
            }
        }
        if let Some(x) = item.get("source").filter(|x| !x.is_null()) {
            if kind == "feed" {
                dst["values"]["source"] = json!(bind(name(x)?, local)?);
            } else {
                dst["source"] = json!(bind(name(x)?, &self.scenes)?);
            }
        }
        Ok(dst)
    }
    fn scene(&self, x: &Value, index: usize) -> Result<Value> {
        allow(x, "id name duration width height libraryOnly output layers")?;
        let span = integer(&x["duration"], 1, MAX_TICKS)?;
        let mut dst = json!({"new":format!("s{index}"),"name":x.get("name").unwrap_or(&x["id"]),"duration":span,"layers":[],"effects":[]});
        for key in ["width", "height"] {
            if let Some(v) = x.get(key) {
                dst[key] = v.clone();
            }
        }
        let layers = list(x, "layers")?;
        let mut aliases = Aliases::new();
        ensure!(layers.len() <= 4096, "Scene contains more than 4096 layers");
        for (i, row) in layers.iter().enumerate() {
            if let Some(id) = row.get("id").filter(|v| !v.is_null()) {
                let id = name(id)?;
                ensure!(
                    aliases.insert(id.into(), format!("@l{i}")).is_none(),
                    "Duplicate layer ID {id}"
                );
            }
        }
        let mut folders = BTreeMap::<String, Vec<String>>::new();
        let mut effects = vec![];
        let mut visuals = vec![];
        let output = json!({});
        for (i, item) in std::iter::once(x.get("output").unwrap_or(&output))
            .chain(layers)
            .enumerate()
        {
            let mut body = self.input(&aliases, item, span)?;
            let target = if i == 0 {
                for k in ["kind", "asset", "source", "inside", "plane", "folder"] {
                    ensure!(item.get(k).is_none(), "Scene Output cannot set {k}");
                }
                dst["output"] = body;
                "@output".to_owned()
            } else {
                let key = format!("l{}", i - 1);
                let target = format!("@{key}");
                body["new"] = json!(key);
                if let Some(title) = item.get("folder").filter(|x| !x.is_null()) {
                    folders
                        .entry(name(title)?.into())
                        .or_default()
                        .push(target.clone());
                }
                if item.get("name").is_none()
                    && let Some(id) = item.get("id")
                {
                    body["name"] = id.clone();
                }
                visuals.push(body);
                target
            };
            for effect in list(item, "effects")? {
                let mut fx = self.input(&aliases, effect, span)?;
                ensure!(
                    effects.len() < 4096 && list(effect, "effects")?.is_empty(),
                    "Invalid effect list"
                );
                fx["new"] = json!(format!("fx{}", effects.len()));
                if fx.get("asset").is_some() {
                    fx["kind"] = json!("script");
                }
                fx["values"]["scope"] = json!(target);
                effects.push(fx);
            }
        }
        dst["layers"] = json!(visuals);
        dst["effects"] = json!(effects);
        if !folders.is_empty() {
            dst["folders"] = json!(
                folders
                    .into_iter()
                    .map(|(name, members)| json!({"name":name,"members":members}))
                    .collect::<Vec<_>>()
            );
        }
        Ok(dst)
    }
}
fn translate(root: &Path, folder: &Path, file: &Value, lib: &Catalog) -> Result<Value> {
    ensure!(file["version"] == 1, "Use a version 1 .rekalascene document");
    allow(file, "version assets scenes")?;
    let rows = list(file, "scenes")?;
    ensure!(
        (1..=2000).contains(&rows.len()),
        "A composition needs 1 to 2000 Scenes"
    );
    let mut recipe = Recipe {
        assets: Aliases::new(),
        scenes: Aliases::new(),
        lib,
    };
    let mut out = json!({"version":2,"scenes":[],"assets":{}});
    for (i, (id, path)) in fields(file, "assets")?.enumerate() {
        ensure!(i < 8192 && valid_name(id), "Invalid asset declaration");
        let path = resolve(folder, path.as_str().context("Use relative media paths")?)?;
        let relative = path
            .strip_prefix(root.canonicalize()?)
            .context("Keep the media in the project")?
            .to_str()
            .context("Media path is not UTF-8")?
            .replace('\\', "/");
        let key = format!("a{i}");
        recipe.assets.insert(id.clone(), format!("@{key}"));
        out["assets"][&key] = json!(relative);
    }
    for (i, row) in rows.iter().enumerate() {
        let id = name(&row["id"])?;
        ensure!(
            recipe.scenes.insert(id.into(), format!("@s{i}")).is_none(),
            "Duplicate Scene {id}"
        );
    }
    out["scenes"] = json!(
        rows.iter()
            .enumerate()
            .map(|(i, x)| recipe
                .scene(x, i)
                .with_context(|| format!("Scene {}", s(x, "id"))))
            .collect::<Result<Vec<_>>>()?
    );
    Ok(out)
}
#[derive(Clone, Copy)]
pub enum ImportMode {
    Append,
    Insert,
}
pub fn import(
    p: &mut Project,
    focus: &mut Focus,
    lib: &Catalog,
    root: &Path,
    folder: &Path,
    file: &Value,
    mode: ImportMode,
) -> Result<String> {
    let mut doc = translate(root, folder, file, lib)?;
    let new = pristine(p) || p.source("main").is_none();
    let placements = arr(file, "scenes")
        .iter()
        .enumerate()
        .filter(|(_, row)| !b(row, "libraryOnly"))
        .map(|(i, _)| i)
        .collect::<Vec<_>>();
    // A single shot imported into an empty timeline inherits the project's delivery frame.
    // Linked displays keep their independently authored dimensions.
    if new
        && matches!(mode, ImportMode::Append)
        && placements.as_slice() == [0]
        && let Some(first) = doc["scenes"][0].as_object_mut()
    {
        first.remove("width");
        first.remove("height");
    }
    let mut parent = None;
    if new && (placements.len() > 1 || placements.first().is_some_and(|i| *i != 0)) {
        let mut total = 0;
        let mut rows = vec![];
        for &n in &placements {
            let ticks = int(&arr(file, "scenes")[n], "duration", 0);
            rows.push(json!({"new":format!("shot{n}"),"kind":"scene","source":format!("@s{n}"),"start":total,"duration":ticks}));
            total += ticks;
            ensure!(total <= MAX_TICKS, "Assembly exceeds six hours");
        }
        doc["scenes"].as_array_mut().context("Missing Scenes")?.insert(
            0,
            json!({"new":"assembly","name":"Main scene","duration":total,"layers":rows}),
        );
    } else if !new {
        let id = if matches!(mode, ImportMode::Append) {
            "main"
        } else {
            &focus.source
        };
        let sc = p
            .source(id)
            .filter(|q| !q.is_set)
            .context("Open a Scene before adding a composition")?;
        let at = if matches!(mode, ImportMode::Insert) {
            focus.time
        } else if sc
            .layers
            .iter()
            .all(|l| l.kind == "output" || l.audio() && l.kind == "audio")
        {
            0
        } else {
            sc.ticks
        };
        parent = Some((sc.id.clone(), at));
    }
    let outcome = apply(p, lib, root, &doc, true)?;
    let first = s(&outcome.created["sources"], "@s0").to_owned();
    let mut next = Arc::unwrap_or_clone(outcome.project);
    let selection = if let Some((id, mut at)) = parent.filter(|_| !placements.is_empty()) {
        let mut result = String::new();
        for index in placements {
            let child = s(&outcome.created["sources"], &format!("@s{index}"));
            let sc = next.source(&id).context("Missing composition destination")?;
            let mut l = next.create_layer(lib, sc, "scene", "", "", child)?;
            l.start = at;
            if matches!(mode, ImportMode::Insert) {
                l.length = l.length.min(sc.ticks - at);
            }
            ensure!(
                l.length > 0 && l.end() <= MAX_TICKS,
                "The placement exceeds the Scene limits"
            );
            if result.is_empty() {
                result = l.id.clone();
                focus.time = at;
            }
            at = l.end();
            let sc = next.source_mut(&id)?;
            if at > sc.ticks {
                sc.resize(at)?;
            }
            sc.insert(l);
        }
        if focus.source != id {
            focus.parents.clear();
        }
        focus.source = id;
        focus.select(vec![result.clone()]);
        result
    } else {
        let id = if new && !placements.is_empty() {
            next.source("main").context("Missing imported Scene")?.id.clone()
        } else {
            first
        };
        *focus = Focus {
            source: id.clone(),
            ..Default::default()
        };
        id
    };
    focus.playing = false;
    next.validate()?;
    *p = next;
    Ok(selection)
}
impl Editor {
    pub fn pack_example(&mut self, pack: &Collection) -> Result<String> {
        let [w, h] = self
            .active()
            .map_or([self.project.width, self.project.height], |sc| {
                sc.dimensions(&self.project)
            });
        let mut data = pack.recipe(w as f32 / h.max(1) as f32)?;
        data["scenes"][0]["width"] = json!(w);
        data["scenes"][0]["height"] = json!(h);
        let root = self.root.clone();
        self.edit("Add example", |p, f, l| {
            import(p, f, l, &root, &root, &data, ImportMode::Insert)
        })
    }
    pub fn import_composition(&mut self, file: &Path, timeline: bool) -> Result<String> {
        let ext = if timeline { "json" } else { "rekalascene" };
        ensure!(
            file.extension().is_some_and(|v| v.eq_ignore_ascii_case(ext)) && file.is_file(),
            "Choose a .{ext} file"
        );
        ensure!(
            file.metadata()?.len() <= if timeline { 64 << 20 } else { 128 << 20 },
            "File is too large"
        );
        // Use the same duplicate-field and byte-order-mark rules as compose_project.
        let mut data = super::strict::parse(&std::fs::read(file)?).context("Invalid JSON composition")?;
        let root = self.root.clone();
        let folder = file.parent().context("No recipe directory")?;
        if !timeline {
            return self.edit("Import composition", |p, f, l| {
                import(p, f, l, &root, folder, &data, ImportMode::Append)
            });
        }
        ensure!(data.is_object(), "Expected a timeline object");
        let tracks = if let Some(t) = data.as_object_mut().and_then(|o| o.remove("tracks")) {
            t
        } else {
            json!([])
        };
        let seq = if data.get("sequence").is_some() {
            data["sequence"].take()
        } else {
            data
        };
        ensure!(
            !arr(&seq, "scenes").is_empty() && !arr(&seq, "rigs").is_empty(),
            "Use a timeline containing an editable Scene and objects"
        );
        let p = &self.project;
        let (mut next, _) = Project::decode(
            json!({"projectId":p.id,"title":p.title,"format":2,"sequence":seq,"tracks":tracks}),
        )?;
        next.meta = p.meta.clone();
        for a in &next.assets {
            resolve(&root, s(a, "path"))?;
        }
        let target = next
            .source("main")
            .context("Timeline has no main Scene")?
            .id
            .clone();
        self.edit("Replace timeline", move |p, f, _| {
            *p = next;
            *f = Focus {
                source: target.clone(),
                ..Default::default()
            };
            Ok(target)
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn insert_all_examples_in_all_formats() -> Result<()> {
        let lib = Catalog::load()?;
        for pack in crate::packs::COLLECTIONS {
            for aspect in [16. / 9., 1., 9. / 16.] {
                let mut p = Project::blank("Test");
                let mut focus = Focus::default();
                let dir = Path::new(".");
                let data = pack.recipe(aspect)?;
                import(&mut p, &mut focus, &lib, dir, dir, &data, ImportMode::Insert)
                    .with_context(|| format!("{} {aspect}", pack.name))?;
                let sc = p.source("main").context("Missing example")?;
                assert_eq!(sc.ticks, 240);
                let count = sc.layers.len();
                let (mut q, _) = Project::decode(p.encode(0)?)?;
                assert_eq!(
                    q.source("main").context("Missing saved shot")?.layers.len(),
                    count
                );
                let prior = q.sources.len();
                let placed = import(&mut q, &mut focus, &lib, dir, dir, &data, ImportMode::Insert)?;
                assert!(
                    q.sources.len() > prior && q.source("main").and_then(|sc| sc.layer(&placed)).is_some()
                );
            }
        }
        Ok(())
    }
}
