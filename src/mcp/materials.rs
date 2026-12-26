// SPDX-License-Identifier: MPL-2.0
//! Discover before assigning. The edit shortcut compiles to the same
//! project document used by compose_project, including proposals and undo.
use super::*;
use crate::surface::{self, Slot};
use std::collections::BTreeSet;

struct Page {
    offset: usize,
    limit: usize,
}
impl Page {
    fn read(a: &Value) -> Self {
        Self {
            offset: int(a, "offset", 0).max(0) as usize,
            limit: int(a, "limit", 24).clamp(1, 100) as usize,
        }
    }
    fn items(&self, items: Vec<Value>, key: &str) -> Value {
        let count = items.len();
        let next = self.offset + self.limit;
        let mut result = json!({"total":count,"next":if next<count{next as i64}else{-1}});
        result[key] = json!(
            items
                .into_iter()
                .skip(self.offset)
                .take(self.limit)
                .collect::<Vec<_>>()
        );
        result
    }
}
fn matching(mut slots: Vec<Slot>, target: &str) -> Result<Vec<Slot>> {
    if target.is_empty() {
        return Ok(slots);
    }
    if slots.iter().any(|x| x.id == target) {
        slots.retain(|x| x.id == target);
    } else {
        slots.retain(|x| x.name == target);
    }
    ensure!(
        slots.len() == 1,
        "Missing or ambiguous slot {target:?}. List slots and use a stable slot ID"
    );
    Ok(slots)
}
fn model_slots(slots: Vec<Slot>, key: &str, page: &Page) -> Result<Value> {
    Ok(page.items(
        matching(slots, key)?.into_iter().map(|x| json!(x)).collect(),
        "slots",
    ))
}
fn model_user(p: &Project, group: &str, a: &Value, page: &Page) -> Result<Value> {
    let (sc, l) = p.find(group).context("No layer with this group ID")?;
    let tick = int(a, "frame", 0);
    ensure!((0..sc.ticks).contains(&tick), "Use a frame inside {}", sc.name);
    let slots = matching(p.slots(l)?, s(a, "slot"))?;
    let count = slots.len();
    let mut rows = vec![];
    let mut shaders = BTreeSet::new();
    let mut next = -1i64;
    for slot in slots.iter().skip(page.offset).take(page.limit) {
        let mut record = json!({"id":slot.id,"name":slot.name,"original":slot});
        if let Some(binding) = l.binding(&slot.id)? {
            let m = p.material(&binding.material)?;
            shaders.insert(m.shader.clone());
            let schema = p.surface_schema(&m.shader)?;
            record["material"] = json!(binding.material);
            record["shader"] = json!(m.shader);
            record["textures"] = json!(binding.textures);
            record["retained"] = json!(binding.retained.keys().collect::<Vec<_>>());
            for input in &schema.textures {
                let map = binding
                    .textures
                    .get(&input.id)
                    .map_or_else(|| m.texture(input), String::as_str);
                record["resolvedTextures"][&input.id] = json!(map);
            }
            for input in &schema.parameters {
                let key = &input.id;
                record["resolvedValues"][key] = l.slot_value(slot, &m, input, tick);
                if l.overrides(slot, input) {
                    record["overrides"][key]=json!((0..input.len()).filter_map(|i|{
                        let k=slot.channel(&input.component(i));
                        l.prop(&k).map(|c|json!({"channel":c.track.id,"property":k,"keys":c.track.keys.len(),"locked":c.track.locked}))
                    }).collect::<Vec<_>>());
                }
            }
        }
        rows.push(record);
        if rows.len() == page.limit && page.offset + rows.len() < count {
            next = (page.offset + rows.len()) as i64;
        }
    }
    Ok(
        json!({"source":sc.id,"group":l.id,"asset":l.asset,"layer":l.name,"frame":tick,"clock":"source","locked":l.locked,
        "slots":rows,"total":count,"next":next,"shaders":shaders,"fallbackLook":l.meta["lookId"],
        "edit":"Use layers[].materials keyed by slot ID. Read one shader for input names. Local overrides belong only to this slot. Inspect a material ID to see every user."}),
    )
}
fn shader(p: &Project, id: &str) -> Result<Value> {
    let schema = p.surface_schema(id)?;
    Ok(
        json!({"shader":id,"name":p.surface_name(id),"builtIn":surface::builtin_name(id).is_some(),
        "description":p.asset(id).map(|a|s(a,"about")).unwrap_or_default(),
        "inputs":schema,"edit":"Use textures for image IDs and values for parameters. source follows the original slot map for that role. Null clears an override."}),
    )
}
pub(super) fn inspect(e: &Editor, a: &Value) -> Result<Value> {
    let prior = proposals::take(e, a)?;
    let p = prior.map_or(e.project.as_ref(), |q| q.project.as_ref());
    let page = Page::read(a);
    let selected = ["asset", "group", "path", "shader", "material"]
        .into_iter()
        .filter(|k| !s(a, k).is_empty())
        .collect::<Vec<_>>();
    ensure!(
        selected.len() <= 1,
        "Inspect a single model asset, group, path, shader or material"
    );
    let slot = s(a, "slot");
    if let Some(&kind) = selected.first() {
        let id = s(a, kind);
        match kind {
            "group" => return model_user(p, id, a, &page),
            "shader" => return shader(p, id),
            "path" => {
                let path = resolve(&e.root, id)?;
                let ext = path
                    .extension()
                    .and_then(|s| s.to_str())
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                ensure!(
                    matches!(ext.as_str(), "glb" | "vrm") || crate::media::formats::LOOK.accepts(&ext),
                    "Use a project-relative GLB, VRM or Surface .rekalalook here. Import FBX through Assets first"
                );
                if crate::media::formats::LOOK.accepts(&ext) {
                    let h = crate::material::header(&path)?;
                    ensure!(
                        s(&h, "kind") == "surface" && h["surfaceInputs"].is_object(),
                        "Select a portable Surface Rekala Look"
                    );
                    return Ok(json!({"path":id,"inputs":h["surfaceInputs"],"description":h["description"]}));
                }
                let data = surface::model_header(&path)?;
                let mut value = model_slots(serde_json::from_value(data)?, slot, &page)?;
                value["path"] = json!(id);
                return Ok(value);
            }
            "material" => {
                let m = p.material(id)?;
                let mut out = page.items(p.material_usage(id), "users");
                out["name"] = json!(p.asset(id).map(|x| s(x, "name")));
                out["material"] = json!(id);
                out["shader"] = json!(m.shader);
                out["textures"] = json!(m.textures);
                out["values"] = json!(m.values);
                out["retained"] = json!(m.retained.keys().collect::<Vec<_>>());
                out["inputs"] = json!(p.surface_schema(&m.shader)?);
                return Ok(out);
            }
            "asset" => {
                let model = p
                    .asset(id)
                    .filter(|v| s(v, "kind") == "model")
                    .context("Use a model asset ID")?;
                let data = model
                    .get("materialSlots")
                    .context("Reload this model in Assets to index material slots")?;
                let mut value = model_slots(serde_json::from_value(data.clone())?, slot, &page)?;
                value["asset"] = json!(id);
                value["name"] = model["name"].clone();
                return Ok(value);
            }
            _ => bail!("Unknown material query"),
        }
    }
    ensure!(slot.is_empty(), "Specify a model or group for a slot");
    let mut list = vec![];
    for a in &p.assets {
        match s(a,"kind"){
            "model"=>list.push(json!({"id":a["id"],"kind":"model","name":a["name"],"slotCount":arr(a,"materialSlots").len()})),
            "material"=>list.push(json!({"id":a["id"],"kind":"material","name":a["name"],"shader":a["material"]["shader"]})),
            "script" if s(a,"scriptType")=="surface"&&b(a,"gpu")=>list.push(json!({"id":a["id"],"kind":"shader","name":a["name"]})),
            _=>{}
        }
    }
    let mut out = page.items(list, "assets");
    out["builtins"] = json!(surface::BUILTINS.map(|(id, label, _)| json!({"id":id,"name":label})));
    out["version"] = json!(1);
    out["usage"] = json!(
        "Inspect asset or group for real slot IDs, shader for inputs, material for users. Pass proposal to inspect the staged revision. Use compose_project for one editable document."
    );
    Ok(out)
}
impl Session {
    pub(super) fn edit_material(&mut self, e: &mut Editor, a: &Value) -> Result<Value> {
        let mut doc = json!({"version":2,"base":self.base(e,"project","")});
        let action = s(a, "action");
        let name = s(a, "name");
        let target = s(a, "material");
        let group = s(a, "group");
        let slot = s(a, "slot");
        let patch = a.get("patch").cloned().unwrap_or_else(|| json!({}));
        let mut binding = Value::Null;
        let mut definition = patch.clone();
        let mut label = "Edit material";
        let needs_slot = match action {
            "create" | "edit_shared" | "independent" => {
                surface::require_fields(&patch, "shader textures values")?;
                if !name.is_empty() {
                    definition["name"] = json!(name);
                }
                if action == "edit_shared" {
                    ensure!(
                        !target.is_empty() && group.is_empty() && slot.is_empty(),
                        "Use a shared material ID only"
                    );
                    definition["id"] = json!(target);
                    label = "Edit shared material";
                } else {
                    definition["new"] = json!("material");
                    binding = json!("@material");
                    if action == "independent" {
                        ensure!(target.is_empty(), "Choose a bound model slot to make independent");
                        let (_, l) = e.project.find(group).context("Choose a group")?;
                        let key = e.project.slot(l, slot)?;
                        let src = l.slot_material(&key.id);
                        let asset = e
                            .project
                            .asset(src)
                            .context("Assign a material before making an independent copy")?;
                        definition["copy"] = json!(src);
                        if name.is_empty() {
                            definition["name"] = json!(format!(
                                "{} copy",
                                s(asset, "name").chars().take(93).collect::<String>()
                            ));
                        }
                        label = "Make material independent";
                    } else {
                        ensure!(!name.is_empty(), "Name the material");
                        if !target.is_empty() {
                            definition["copy"] = json!(target);
                        }
                        label = "Create material";
                    }
                }
                doc["materials"] = json!([definition]);
                action == "independent" || !group.is_empty() || !slot.is_empty()
            }
            "assign" | "override" | "reset" => {
                ensure!(name.is_empty(), "Name a material when creating or editing it");
                if action == "reset" {
                    ensure!(
                        target.is_empty() && a.get("patch").is_none(),
                        "Reset only takes a layer and slot"
                    );
                } else {
                    surface::require_fields(&patch, "values textures keys curves")?;
                    binding = patch;
                    if action == "assign" {
                        ensure!(!target.is_empty(), "Choose a material to assign");
                        binding["material"] = json!(target);
                    } else {
                        ensure!(
                            target.is_empty() && a.get("patch").is_some(),
                            "Override uses patch on an assigned slot"
                        );
                    }
                }
                true
            }
            _ => bail!("Choose a material operation"),
        };
        if needs_slot {
            let (sc, l) = e.project.find(group).context("Choose the model group ID")?;
            ensure!(!slot.is_empty(), "Choose a slot ID or exact name");
            doc[if sc.is_set { "sets" } else { "scenes" }] =
                json!([{"source":sc.id,"layers":[{"id":l.id,"materials":{(slot):binding}}]}]);
        }
        let query = json!({"action":if b(a,"preview"){"preview"}else{"apply"},"title":label,"document":doc});
        self.compose(e, &query, "compose_project")
    }
}
