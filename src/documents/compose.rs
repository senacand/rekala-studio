// SPDX-License-Identifier: MPL-2.0
//! Allocate definitions first. Resolve references and tracks on a private copy
//! next. Only validated results can become an undoable editor transaction.
use super::*;
use crate::{media, timeline::Cut};

pub struct Outcome {
    pub project: Arc<Project>,
    pub created: Value,
    pub review: String,
    pub scopes: Vec<String>,
    pub changes: Vec<Value>,
}
#[derive(Default)]
struct Names {
    sources: Aliases,
    assets: Aliases,
    groups: BTreeMap<String, Aliases>,
}
fn header(
    p: &mut Project,
    lib: &Catalog,
    row: &Value,
    set: bool,
    whole: bool,
    names: &mut Names,
) -> Result<String> {
    allow(
        row,
        if whole {
            "new source name duration isSet width height beats output preview layers effects folders remove order transitions"
        } else {
            "version base source name duration isSet width height beats output preview layers effects folders remove order transitions"
        },
    )?;
    if let Some(is_set) = row.get("isSet") {
        ensure!(
            flag(is_set)? == set,
            "Place Set definitions under sets and Scenes under scenes"
        );
    }
    if set {
        ensure!(
            !["width", "height", "output"].iter().any(|k| row.get(k).is_some()),
            "A Set has no output image. Use preview for lighting"
        );
    } else {
        ensure!(row.get("preview").is_none(), "Only Sets use preview");
    }
    let new = row.get("new");
    let target = s(row, "source");
    ensure!(
        new.is_some() != row.get("source").is_some(),
        "Use new for a new source or source to edit one"
    );
    let duration = row
        .get("duration")
        .map(|x| integer(x, 1, MAX_TICKS))
        .transpose()?;
    let title = row.get("name").map(name).transpose()?;
    let id = if new.is_some() || !whole && target == "new" {
        let id = p.add_source(
            lib,
            title.unwrap_or(if set { "Set" } else { "Scene" }),
            set,
            duration.unwrap_or(300),
        )?;
        if let Some(tag) = new {
            let key = alias(name(tag)?)?;
            ensure!(
                names.sources.insert(key.clone(), id.clone()).is_none(),
                "Duplicate source name {key}"
            );
        }
        id
    } else {
        p.source(target)
            .with_context(|| format!("Unknown source {target}"))?
            .id
            .clone()
    };
    let sc = p.source_mut(&id)?;
    ensure!(sc.is_set == set, "Cannot convert a Scene to a Set or vice versa");
    if let Some(title) = title {
        sc.name = title.into();
    }
    if let Some(length) = duration
        && length != sc.ticks
    {
        sc.resize(length)?;
    }
    for (k, dim) in [("width", &mut sc.width), ("height", &mut sc.height)] {
        if let Some(v) = row.get(k) {
            *dim = integer(v, 0, 8192)? as u32;
        }
    }
    ensure!(
        (sc.width == 0 && sc.height == 0) || (sc.width >= 2 && sc.height >= 2),
        "Use a width and height together"
    );
    if let Some(grid) = row.get("beats") {
        allow(grid, "bpm anchor ticks")?;
        let mut obj = sc
            .meta
            .get("beatGrid")
            .or_else(|| sc.meta.get("beats"))
            .filter(|x| x.is_object())
            .cloned()
            .unwrap_or_else(|| json!({"bpm":0,"anchor":0,"ticks":[]}));
        if let Some(x) = grid.get("bpm") {
            let bpm = num(x)?;
            ensure!((0.0..=1000.).contains(&bpm), "Invalid tempo");
            obj["bpm"] = json!(bpm);
        }
        if let Some(x) = grid.get("anchor") {
            obj["anchor"] = json!(integer(x, 0, MAX_TICKS)?);
        }
        if grid.get("ticks").is_some() {
            let mut prev = -1;
            for t in list(grid, "ticks")? {
                let at = integer(t, 0, sc.ticks - 1)?;
                ensure!(at > prev, "Beats must be ordered");
                prev = at;
            }
            obj["ticks"] = grid["ticks"].clone();
        }
        sc.put_beats(serde_json::from_value(obj)?)?;
    }
    Ok(id)
}
fn catalog(p: &mut Project, root: &Path, doc: &Value, names: &mut Names) -> Result<()> {
    let mut inputs = fields(doc, "assets")?.collect::<Vec<_>>();
    inputs.sort_by_key(|(_, v)| {
        v.as_str()
            .is_some_and(|x| crate::media::formats::MATERIAL.matches(x))
    });
    for (key, path) in inputs {
        let key = alias(key)?;
        let path = path
            .as_str()
            .context("Use a project-relative asset path")?
            .replace('\\', "/");
        relative(&path)?;
        if let Some(existing) = p
            .assets
            .iter()
            .find(|a| s(a, "path") == path && s(a, "kind") == "material")
        {
            names.assets.insert(key, s(existing, "id").to_string());
            continue;
        }
        let file = resolve(root, &path).context("Use a project-relative path inside the project folder")?;
        // Files in the project already belong to the artist. A proposal never copies or executes them.
        let id = if let Some(a) = p.assets.iter().find(|a| s(a, "path") == path) {
            s(a, "id").to_owned()
        } else {
            let mut a = media::analyze(&file).with_context(|| format!("Read asset {path}"))?;
            if s(&a, "kind") == "material" {
                names.assets.insert(key, p.register_material(a)?);
                continue;
            }
            let id = s(&a, "id").to_owned();
            a["path"] = json!(path);
            if s(&a, "kind") == "video" {
                media::links::fingerprint(&mut a, &file)?;
            } else {
                a["hash"] = json!(media::digest(&file)?);
            }
            p.assets.push(Arc::new(a));
            id
        };
        names.assets.insert(key, id);
    }
    Ok(())
}
fn make_layer(p: &Project, lib: &Catalog, sc: &Source, row: &Value, names: &Names) -> Result<Layer> {
    let kind = name(&row["kind"])?;
    let title = s(row, "name");
    let asset = lookup(s(row, "asset"), &names.assets)?;
    let source = lookup(s(row, "source"), &names.sources)
        .with_context(|| format!("Unknown scene or Set {}", s(row, "source")))?;
    ensure!(
        source != sc.id || !matches!(kind, "scene" | "set" | "audio"),
        "A source cannot contain itself"
    );
    ensure!(
        !matches!(kind, "output" | "effect"),
        "Use the dedicated output or effects section"
    );
    if kind == "feed" {
        ensure!(
            !sc.is_set && row["values"]["source"].is_string(),
            "Put the camera ID in values.source"
        );
        return lib.create(kind, title, sc.ticks);
    }
    if kind == "audio" && !source.is_empty() {
        ensure!(asset.is_empty() && !sc.is_set, "Use one audio source in a Scene");
        let child = p
            .source(&source)
            .filter(|s| !s.is_set && s.id != sc.id)
            .context("Choose a different Scene for audio")?;
        let mut layer = lib.create("audio", title, child.ticks)?;
        layer.source = child.id.clone();
        if title.is_empty() {
            layer.name = child.name.clone();
        }
        return Ok(layer);
    }
    ensure!(
        source.is_empty()
            || matches!(
                kind,
                "scene" | "set" | "cube" | "sphere" | "cylinder" | "floor" | "plane" | "model"
            )
            || kind.starts_with("pack_"),
        "Unexpected source on {kind}"
    );
    if !asset.is_empty() && !(kind == "script" && lib.entry("packs", &asset).is_some()) {
        let data = p
            .asset(&asset)
            .with_context(|| format!("Unknown asset {asset}"))?;
        let ty = s(data, "kind");
        ensure!(
            ty == kind || kind == "audio" && ty == "video" || kind == "script" && ty == "look",
            "Cannot use {ty} as {kind}"
        );
    }
    let mut l = p.create_layer(lib, sc, kind, title, &asset, &source)?;
    if kind == "script" {
        ensure!(!asset.is_empty(), "Select a project script");
        l.asset = asset;
    }
    Ok(l)
}
fn layout(sc: &mut Source, doc: &Value, aliases: &Aliases) -> Result<()> {
    if doc.get("order").is_some() {
        let list = list(doc, "order")?
            .iter()
            .map(|x| lookup(name(x)?, aliases))
            .collect::<Result<Vec<_>>>()?;
        let mut items = sc
            .layers
            .iter()
            .filter(|l| !l.effect() && l.kind != "output")
            .map(|l| (l.id.clone(), l.clone()))
            .collect::<BTreeMap<_, _>>();
        ensure!(
            list.len() == items.len(),
            "List every remaining layer once, front to back. Omit output and effects"
        );
        for (slot, id) in sc
            .layers
            .iter_mut()
            .filter(|l| !l.effect() && l.kind != "output")
            .zip(list)
        {
            let target = items
                .remove(&id)
                .with_context(|| format!("Missing or repeated layer {id} in order"))?;
            ensure!(
                !slot.locked || target.id == slot.id,
                "Unlock {} before moving it",
                slot.name
            );
            *slot = target;
        }
    }
    if doc.get("folders").is_some() {
        let mut used = BTreeSet::new();
        let mut ids = BTreeSet::new();
        let mut groups = vec![];
        for item in list(doc, "folders")? {
            allow(item, "id name members")?;
            let id = if item.get("id").is_some() {
                name(&item["id"])?.to_string()
            } else {
                uid("folder")
            };
            ensure!(ids.insert(id.clone()), "Duplicate folder {id}");
            let members = list(item, "members")?
                .iter()
                .map(|v| lookup(name(v)?, aliases))
                .collect::<Result<Vec<_>>>()?;
            ensure!(!members.is_empty(), "Folders require at least one layer");
            for k in &members {
                ensure!(
                    used.insert(k.clone()) && sc.layer(k).is_some_and(|l| l.kind != "output" && !l.effect()),
                    "Unknown or repeated folder member {k}"
                );
            }
            let extra = sc
                .folders
                .iter()
                .find(|g| g.id == id)
                .map(|g| g.extra.clone())
                .unwrap_or_default();
            groups.push(Folder {
                id,
                name: name(&item["name"])?.into(),
                members,
                extra,
            });
        }
        if sc.folders != groups {
            for l in &mut sc.layers {
                let folder = groups
                    .iter()
                    .find(|g| g.members.contains(&l.id))
                    .map_or("", |g| &*g.id);
                if folder != l.folder {
                    ensure!(!l.locked, "Unlock {} before changing its folder", l.name);
                    Arc::make_mut(l).folder = folder.into();
                }
            }
            sc.folders = groups;
        }
    }
    Ok(())
}
fn write_cuts(
    p: &mut Project,
    lib: &Catalog,
    id: &str,
    doc: &Value,
    aliases: &Aliases,
    names: &Names,
) -> Result<()> {
    if doc.get("transitions").is_none() {
        return Ok(());
    }
    let sc = p.source(id).context("Invalid Scene")?;
    let mut cuts = p.cuts();
    let mut keep = vec![];
    for row in list(doc, "transitions")? {
        allow(row, "from to duration kind smooth align asset values")?;
        let mut cut = Cut {
            incoming: lookup(s(row, "to"), aliases)?,
            outgoing: lookup(s(row, "from"), aliases)?,
            kind: name(&row["kind"])?.into(),
            align: row
                .get("align")
                .map(|v| integer(v, -1, 1))
                .transpose()?
                .unwrap_or(0),
            smooth: row.get("smooth").map(flag).transpose()?.unwrap_or(true),
            ..Default::default()
        };
        let length = integer(&row["duration"], 1, MAX_TICKS)?;
        if cut.kind == "script" {
            cut.asset_id = lookup(name(&row["asset"])?, &names.assets)?;
            ensure!(p.asset(&cut.asset_id).is_some(), "Transition script missing");
            for (key, v) in fields(row, "values")? {
                cut.settings.push(json!({"id":key,"value":num(v)?}));
            }
        } else {
            ensure!(
                lib.entry("transitions", &cut.kind).is_some() || cut.kind == "mix",
                "Unknown transition {}",
                cut.kind
            );
        }
        cut.anchor(sc, length)?;
        ensure!(
            !keep.iter().any(|c: &Cut| c.first <= cut.last
                && c.last >= cut.first
                && (c.includes(&cut.incoming) || c.includes(&cut.outgoing))),
            "Overlapping transitions"
        );
        keep.push(cut);
    }
    let owned = |c: &Cut| sc.layer(&c.outgoing).is_some() || sc.layer(&c.incoming).is_some();
    if cuts.iter().filter(|c| owned(c)).eq(keep.iter()) {
        return Ok(());
    }
    cuts.retain(|c| !owned(c));
    cuts.extend(keep);
    p.set_cuts(&cuts);
    Ok(())
}
fn populate(
    p: &mut Project,
    lib: &Catalog,
    id: &str,
    doc: &Value,
    names: &mut Names,
    path: &str,
) -> Result<()> {
    let mut target = p.source(id).context("Invalid source")?.clone();
    let remove = list(doc, "remove")?
        .iter()
        .map(|val| Ok(name(val)?.to_string()))
        .collect::<Result<Vec<_>>>()?;
    if !remove.is_empty() {
        // A declarative removal can be paired with a reroute in the same transaction.
        // Cascading like the interactive Delete command would destroy those rows.
        let ids = remove.iter().collect::<BTreeSet<_>>();
        ensure!(ids.len() == remove.len(), "Duplicate removal");
        for gid in &remove {
            let row = target
                .layer(gid)
                .with_context(|| format!("Unknown layer {gid}"))?;
            ensure!(row.kind != "output", "Cannot remove the source output");
            row.editable()?;
        }
        let cuts = p.cuts();
        if cuts.iter().any(|c| remove.iter().any(|k| c.includes(k))) {
            ensure!(
                doc.get("transitions").is_some(),
                "Remove or replace transitions involving the deleted layer in this proposal"
            );
            p.set_cuts(
                &cuts
                    .into_iter()
                    .filter(|c| !remove.iter().any(|k| c.includes(k)))
                    .collect::<Vec<_>>(),
            );
        }
        for l in &target.layers {
            if ids.contains(&l.id) {
                continue;
            }
            let (dep, field, bucket) = if l.kind == "feed" {
                (l.source.as_str(), "source", "layers")
            } else if l.effect() {
                (target.effect_owner(l, 0), "scope", "effects")
            } else {
                continue;
            };
            if remove.iter().any(|k| k == dep) {
                ensure!(
                    list(doc, bucket)?.iter().any(|row| s(row, "id") == l.id
                        && (row["values"].get(field).is_some() || row["keys"].get(field).is_some())),
                    "Please remove or reassign {} before deleting its source",
                    l.name
                );
            }
        }
        target.layers.retain(|r| !ids.contains(&r.id));
        for group in &mut target.folders {
            group.members.retain(|key| !ids.contains(key));
        }
        target.folders.retain(|group| !group.members.is_empty());
    }
    let mut aliases = Aliases::new();
    let output = target.output().context("Missing source output")?.id.clone();
    aliases.insert("@output".into(), output.clone());
    let mut edits = vec![];
    let mut fresh = vec![];
    let mut seen = BTreeSet::new();
    if let Some(row) = doc.get(if target.is_set { "preview" } else { "output" }) {
        if let Some(k) = row.get("id") {
            ensure!(k == &output, "This output belongs to another scene");
        }
        ensure!(row.get("new").is_none(), "An output already exists");
        edits.push((output.clone(), row, false, format!("{path}output")));
        seen.insert(output.clone());
    }
    let mut orders = BTreeMap::<String, i32>::new();
    for l in &target.layers {
        if l.effect() {
            let val = l.v("order", 0, 0.) as i32;
            orders
                .entry(target.effect_owner(l, 0).to_string())
                .and_modify(|v| *v = (*v).max(val))
                .or_insert(val);
        }
    }
    for key in ["layers", "effects"] {
        let is_fx = key == "effects";
        if is_fx && target.is_set {
            ensure!(list(doc, key)?.is_empty(), "Apply camera effects in a Scene");
        }
        for (index, row) in list(doc, key)?.iter().enumerate() {
            let location = format!("{path}{key}[{index}]");
            let new = row.get("new");
            ensure!(
                new.is_some() != row.get("id").is_some(),
                "{key}[{index}] needs id or new"
            );
            let gid = if let Some(tag) = new {
                let key = alias(name(tag)?)?;
                let l = if !is_fx {
                    make_layer(p, lib, &target, row, names)
                        .with_context(|| format!("{location} (new layer {key})"))?
                } else {
                    let owner = if let Some(t) = row["values"].get("scope") {
                        lookup(name(t)?, &aliases)?
                    } else {
                        output.clone()
                    };
                    ensure!(
                        target.layer(&owner).is_some_and(|l| l.receives_fx()),
                        "Choose an output, camera or 2D layer for effect {key}"
                    );
                    let kind = name(&row["kind"])?;
                    let asset = lookup(s(row, "asset"), &names.assets)?;
                    let code = if matches!(kind, "lut" | "script") {
                        asset
                    } else {
                        lookup(kind, &names.assets)?
                    };
                    let mut fx = p.effect_layer(lib, &code, &owner, target.ticks)?;
                    let order = orders.entry(owner).or_insert(-1);
                    *order = int(&row["values"], "order", order.saturating_add(1));
                    fx.set("order", 0, f64::from(*order))?;
                    fx
                };
                let lid = l.id.clone();
                ensure!(
                    aliases.insert(key.clone(), lid.clone()).is_none(),
                    "Duplicate layer alias {key}"
                );
                if is_fx {
                    target.layers.push(Arc::new(l));
                } else {
                    fresh.push(Arc::new(l));
                }
                lid
            } else {
                let gid = name(&row["id"])?.to_string();
                let l = target
                    .layer(&gid)
                    .with_context(|| format!("Unknown layer {gid}"))?;
                ensure!(
                    l.kind != "output" && l.effect() == is_fx,
                    "Use the right section for {}",
                    l.name
                );
                if let Some(a) = row.get("asset") {
                    ensure!(
                        lookup(name(a)?, &names.assets)? == l.asset,
                        "Replace the layer to switch media"
                    );
                }
                if let Some(src) = row.get("source") {
                    ensure!(
                        lookup(name(src)?, &names.sources)? == l.source,
                        "Replace the layer to change source"
                    );
                }
                gid
            };
            ensure!(seen.insert(gid.clone()), "Edit {gid} only once");
            edits.push((gid, row, new.is_some(), location));
        }
        if !fresh.is_empty() {
            target.layers.splice(1..1, fresh.drain(..));
        }
    }
    let links = Bindings::of(&target);
    let read = target.clone();
    let info = fields::Fields {
        lib,
        aliases: &aliases,
        assets: &names.assets,
        project: p,
        source: &read,
        links: &links,
    };
    for (gid, row, added, location) in edits {
        let prev = read.layer(&gid).context("Layer missing")?;
        let l = target.layer_mut(&gid)?;
        info.update(l, row, added)
            .map_err(|e| anyhow::anyhow!("{location}.{e:#}"))?;
        ensure!(!l.locked || prev == l, "{} is locked", l.name);
    }
    layout(&mut target, doc, &aliases)?;
    if target.layers.iter().any(|l| {
        l.kind == "feed"
            || l.effect() && !l.prop("scope").is_none_or(|p| p.track.keys.is_empty())
            || l.v("inCamera", 0, 0.) > 0.
    }) {
        let meta = Arc::make_mut(&mut target.meta);
        if meta.get("feeds").is_none()
            || !read
                .layers
                .iter()
                .all(|l| l.kind != "camera" || arr(meta, "feeds").contains(&json!(l.id)))
        {
            meta["feeds"] = json!(&links.feeds);
        }
        if meta.get("targets").is_none() || links.targets.len() > arr(meta, "targets").len() {
            meta["targets"] = json!(&links.targets);
        }
    }
    target.compact_routes()?;
    target.initialize_links();
    *p.source_mut(id)? = target;
    write_cuts(p, lib, id, doc, &aliases, names)?;
    // Check the final cut list, so an author can remove a transition and
    // project its layer in one document. Do this before resync drops bad cuts.
    let after = p.source(id).context("Invalid source")?;
    let projected = after
        .layers
        .iter()
        .filter(|l| l.world() && l.can_place() && read.layer(&l.id).is_some_and(Layer::canvas));
    let mut cuts = None;
    for layer in projected {
        crate::spatial::check_projection(layer, cuts.get_or_insert_with(|| p.cuts()))?;
    }
    aliases.remove("@output");
    if !aliases.is_empty() {
        names.groups.insert(id.into(), aliases);
    }
    Ok(())
}
fn property_summary(p: &Property) -> String {
    if p.track.keys.is_empty() {
        return if p.kind == "text" {
            p.track.text.chars().take(120).collect()
        } else {
            p.track.initial.to_string()
        };
    }
    let mut desc = p
        .track
        .keys
        .iter()
        .take(6)
        .map(|key| format!("{}f  {} {}", key.frame, key.value, key.ease))
        .collect::<Vec<_>>()
        .join(", ");
    if p.track.keys.len() > 6 {
        desc.push_str(&format!(" … {} keys", p.track.keys.len()));
    }
    desc
}
pub fn changes(before: &Project, after: &Project) -> Vec<Value> {
    let mut rows = vec![];
    if (before.width, before.height, before.rate) != (after.width, after.height, after.rate) {
        rows.push(json!({"field":"format","width":after.width,"height":after.height,"rate":after.rate}));
    }
    for a in after.assets.iter().filter(|a| before.asset(s(a, "id")).is_none()) {
        rows.push(json!({"field":"asset","name":a["name"]}));
    }
    for a in after.assets.iter().filter(|a| s(a, "kind") == "material") {
        let id = s(a, "id");
        if let Some(old) = before.asset(id)
            && old != a.as_ref()
        {
            rows.push(json!({"field":"material","id":id,"name":a["name"],"shader":a["material"]["shader"],"users":after.material_usage(id)}));
        }
    }
    for sc in &after.sources {
        let Some(old) = before.source(&sc.id) else {
            rows.push(json!({"field":"create","source":sc.id,"name":sc.name,"objects":sc.layers.len().saturating_sub(1),"isSet":sc.is_set}));
            for l in &sc.layers {
                if l.kind != "output" {
                    rows.push(json!({"field":"add","source":sc.id,"group":l.id,"name":l.name}));
                }
            }
            continue;
        };
        if old == sc.as_ref() {
            continue;
        }
        let mut count = 0;
        for l in &sc.layers {
            let prev = old.layer(&l.id);
            if prev == Some(l) {
                continue;
            }
            let tracks = l
                .order
                .iter()
                .filter(|k| prev.is_none_or(|a| a.prop(k) != l.prop(k)))
                .collect::<Vec<_>>();
            if let Some(existing) = prev {
                let route = if l.kind == "feed" {
                    Some(("source", existing.source.as_str(), l.source.as_str()))
                } else if l.effect() {
                    Some(("scope", old.effect_owner(existing, 0), sc.effect_owner(l, 0)))
                } else {
                    None
                };
                if let Some((field, a, b)) = route
                    && a != b
                {
                    rows.push(
                        json!({"field":field,"source":sc.id,"group":l.id,"name":l.name,"before":a,"after":b}),
                    );
                    count += 1;
                }
                for key in &tracks {
                    if route.is_some_and(|(field, a, b)| key.as_str() == field && a != b)
                        && l.prop(key).is_none_or(|v| v.track.keys.is_empty())
                    {
                        continue;
                    }
                    let was = existing.prop(key);
                    let now = l.prop(key);
                    let differs = was.map(|c| &c.track.keys) != now.map(|c| &c.track.keys);
                    let field = if differs {
                        format!("{key}.keys")
                    } else {
                        key.to_string()
                    };
                    rows.push(json!({"field":field,"source":sc.id,"group":l.id,"name":l.name,
                        "before":was.map(property_summary),"after":now.map(property_summary)}));
                    count += 1;
                }
                if !tracks.is_empty()
                    && l.name == existing.name
                    && (l.start, l.length, l.locked, &l.asset, &l.owner)
                        == (
                            existing.start,
                            existing.length,
                            existing.locked,
                            &existing.asset,
                            &existing.owner,
                        )
                    && (l.kind == "text" || l.source == existing.source)
                {
                    continue;
                }
            }
            rows.push(json!({"field":if prev.is_none(){"add"}else{"edit"},"source":sc.id,"group":l.id,"name":l.name,"properties":tracks}));
            count += 1;
        }
        for l in &old.layers {
            if sc.layer(&l.id).is_none() {
                rows.push(json!({"field":"remove","source":sc.id,"group":l.id,"name":l.name}));
                count += 1;
            }
        }
        if count == 0 {
            rows.push(json!({"field":"source","source":sc.id,"name":sc.name}));
        }
    }
    if before.cuts() != after.cuts() {
        rows.push(json!({"field":"transitions"}));
    }
    rows
}
pub fn apply(base: &Project, lib: &Catalog, root: &Path, doc: &Value, whole: bool) -> Result<Outcome> {
    ensure!(doc["version"] == VERSION, "Use document version 2");
    let mut p = base.clone();
    let mut names = Names::default();
    let mut materials = Aliases::new();
    let mut edits = vec![];
    if whole {
        allow(doc, "version base format assets materials scenes sets")?;
        if let Some(format) = doc.get("format") {
            allow(format, "width height fps")?;
            if let Some(w) = format.get("width") {
                p.width = integer(w, 2, 8192)? as u32;
            }
            if let Some(h) = format.get("height") {
                p.height = integer(h, 2, 8192)? as u32;
            }
            if let Some(fps) = format.get("fps") {
                p.rate = Rate::code(num(fps)?)?;
            }
        }
        if pristine(base)
            && (list(doc, "scenes")?.first().or(list(doc, "sets")?.first()))
                .is_some_and(|r| r.get("new").is_some())
        {
            p.sources.clear();
        }
        let mut used = BTreeSet::new();
        for (field, set) in [("scenes", false), ("sets", true)] {
            for (i, row) in list(doc, field)?.iter().enumerate() {
                let id = header(&mut p, lib, row, set, true, &mut names)
                    .with_context(|| format!("{field}[{i}]"))?;
                ensure!(used.insert(id.clone()), "Each scene must appear once");
                edits.push((id, row, format!("{field}[{i}].")));
            }
        }
        catalog(&mut p, root, doc, &mut names)?;
        materials = materials::collect(&mut p, doc, &mut names.assets)?;
    } else {
        let set = doc
            .get("isSet")
            .map(flag)
            .transpose()?
            .unwrap_or_else(|| p.source(s(doc, "source")).is_some_and(|x| x.is_set));
        if s(doc, "source") == "new" && pristine(&p) {
            p.sources.clear();
        }
        let id = header(&mut p, lib, doc, set, false, &mut names)?;
        edits.push((id, doc, String::new()));
    }
    for (id, row, path) in &edits {
        populate(&mut p, lib, id, row, &mut names, path).with_context(|| format!("Source {id}"))?;
    }
    if !edits.is_empty() && !p.cuts().is_empty() {
        p.resync_cuts();
    }
    p.validate()?;
    let changes = changes(base, &p);
    let mut scopes = edits.into_iter().map(|(id, _, _)| id).collect::<Vec<_>>();
    for change in changes.iter().filter(|x| s(x, "field") == "material") {
        for user in arr(change, "users") {
            let id = s(user, "source").to_string();
            if !scopes.contains(&id) {
                scopes.push(id);
            }
        }
    }
    let main = p.source("main").map(|x| x.id.clone());
    if scopes.is_empty()
        && let Some(id) = main.clone()
    {
        scopes.push(id);
    }
    let review = if scopes.len() == 1 {
        scopes.first().cloned()
    } else {
        main
    }
    .or_else(|| scopes.first().cloned())
    .unwrap_or_default();
    let created = if whole {
        names.assets.retain(|k, _| !materials.contains_key(k));
        let mut result = json!({"sources":names.sources,"assets":names.assets,"layers":names.groups});
        if !materials.is_empty() {
            result["materials"] = json!(materials);
        }
        result
    } else {
        json!(names.groups.remove(&review).unwrap_or_default())
    };
    Ok(Outcome {
        project: Arc::new(p),
        created,
        review,
        scopes,
        changes,
    })
}
