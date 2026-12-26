// SPDX-License-Identifier: MPL-2.0
//! Shared material definitions and local per-slot edits use the same
//! validated project operations as the Inspector. Only aliases live here.
use super::*;
use crate::surface::{Input, Slot};

fn maps(v: &Value, names: &Aliases) -> Result<Value> {
    let mut out = Object::new();
    for (k, x) in fields(v, "textures")? {
        let value = if x.is_null() {
            Value::Null
        } else {
            json!(lookup(name(x)?, names).with_context(|| format!("textures.{k}"))?)
        };
        out.insert(k.clone(), value);
    }
    Ok(Value::Object(out))
}

fn definition(p: &mut Project, v: &Value, names: &mut Aliases, created: &mut Aliases) -> Result<String> {
    allow(v, "id new name copy shader values textures")?;
    ensure!(
        v.get("new").is_some() != v.get("id").is_some(),
        "Use new to create a material or id to update one"
    );
    let mut patch = json!({"textures":maps(v,names)?});
    for key in ["name", "values"] {
        if let Some(x) = v.get(key) {
            patch[key] = x.clone();
        }
    }
    let shader = v.get("shader").map(|s| lookup(name(s)?, names)).transpose()?;
    if let Some(id) = &shader {
        patch["shader"] = json!(id);
    }
    let id = if let Some(x) = v.get("new") {
        let label = name(x)?;
        let key = alias(label)?;
        ensure!(
            !names.contains_key(&key),
            "Asset or material alias {key} already exists"
        );
        let copy = v.get("copy").map(|x| lookup(name(x)?, names)).transpose()?;
        let title = v.get("name").map(name).transpose()?.unwrap_or(label);
        let id = p.new_material(title, shader.as_deref().unwrap_or_default(), copy.as_deref())?;
        names.insert(key.clone(), id.clone());
        created.insert(key, id.clone());
        id
    } else {
        ensure!(
            v.get("copy").is_none(),
            "Use copy with new, then assign the new material to the chosen slot"
        );
        lookup(name(&v["id"])?, names)?
    };
    p.edit_material(&id, &patch)?;
    Ok(id)
}

pub(super) fn collect(p: &mut Project, doc: &Value, names: &mut Aliases) -> Result<Aliases> {
    let mut created = Aliases::new();
    let mut used = BTreeSet::new();
    for (i, v) in list(doc, "materials")?.iter().enumerate() {
        let id = definition(p, v, names, &mut created).with_context(|| format!("materials[{i}]"))?;
        ensure!(used.insert(id.clone()), "materials[{i}] edits {id} twice");
    }
    Ok(created)
}

// Expand a vector or scalar into the same independently editable channels
// as a human keying a color in the Inspector. Preserve interpolation data.
fn control(row: &Value, input: &Input, i: usize, channel: &str) -> Result<Value> {
    let mut out = json!({});
    let k = &input.id;
    let part = |v: &Value| -> Result<Value> {
        let normalized = input.normalize(v)?;
        Ok(json!(input.scalar(&normalized, i)?))
    };
    if let Some(x) = row["values"].get(k) {
        out["values"][channel] = part(x)?;
    }
    if let Some(x) = row["keys"].get(k) {
        let mut keys = x.as_array().context("Expected a list of keyframes")?.clone();
        for (j, key) in keys.iter_mut().enumerate() {
            let v = key
                .as_array_mut()
                .and_then(|a| a.get_mut(1))
                .with_context(|| format!("Key {j} needs a tick and a value"))?;
            *v = part(v).with_context(|| format!("Key {j}"))?;
        }
        out["keys"][channel] = Value::Array(keys);
    }
    if let Some(x) = row["curves"].get(k) {
        out["curves"][channel] = x.clone();
    }
    Ok(out)
}

impl fields::Fields<'_> {
    pub(super) fn materials(&self, l: &mut Layer, row: &Value) -> Result<()> {
        let mut seen = BTreeSet::new();
        for (key, item) in fields(row, "materials")? {
            let slot = self.project.slot(l, key)?;
            ensure!(
                seen.insert(slot.id.clone()),
                "Slot {} was listed twice",
                slot.name
            );
            self.material_slot(l, &slot, item, row)
                .with_context(|| format!("materials.{key}"))?;
        }
        Ok(())
    }

    fn material_slot(&self, l: &mut Layer, slot: &Slot, item: &Value, row: &Value) -> Result<()> {
        let short = !item.is_object();
        if !short {
            allow(item, "material textures values keys curves")?;
        }
        if let Some(id) = if short { Some(item) } else { item.get("material") } {
            let target = if id.is_null() {
                String::new()
            } else {
                lookup(name(id)?, self.assets)?
            };
            if target != l.slot_material(&slot.id) {
                self.project.bind_slot(l, slot, &target)?;
            }
        }
        if short {
            return Ok(());
        }
        let mut params = BTreeSet::new();
        for k in ["values", "keys", "curves"] {
            for (name, _) in fields(item, k)? {
                params.insert(name);
            }
        }
        if item.get("textures").is_some() {
            let textures = maps(item, self.assets)?;
            if textures.as_object().is_some_and(|obj| {
                obj.iter().any(|(k, v)| {
                    l.meta["slotBindings"][&slot.id]["textures"]
                        .get(k)
                        .unwrap_or(&Value::Null)
                        != v
                })
            }) {
                self.project
                    .slot_patch(l, slot, &json!({"textures":textures}), 0)?;
            } else if !l.slot_material(&slot.id).is_empty() {
                let m = self.project.material(l.slot_material(&slot.id))?;
                let schema = self.project.surface_schema(&m.shader)?;
                for (k, _) in fields(item, "textures")? {
                    schema.texture(k)?;
                }
            }
        }
        if params.is_empty() {
            return Ok(());
        }
        let id = l.slot_material(&slot.id);
        ensure!(!id.is_empty(), "Assign a material before overriding its controls");
        let material = self.project.material(id)?;
        let schema = self.project.surface_schema(&material.shader)?;
        for key in params {
            let input = schema.value(key)?;
            if item["values"].get(key).is_some_and(Value::is_null) {
                ensure!(
                    item["keys"].get(key).is_none() && item["curves"].get(key).is_none(),
                    "Reset {key} or animate it, not both"
                );
                l.override_value(slot, input, &Value::Null, 0, false)?;
                continue;
            }
            if !l.overrides(slot, input) {
                l.override_value(slot, input, material.value(slot, input), 0, false)?;
            }
            for i in 0..input.len() {
                let k = slot.channel(&input.component(i));
                for field in ["values", "keys", "curves"] {
                    ensure!(
                        item[field].get(key).is_none() || row[field].get(&k).is_none(),
                        "Set {field}.{k} only once"
                    );
                }
                let point = control(item, input, i, &k)?;
                self.track(l, &k, &point)
                    .with_context(|| format!("input {key}"))?;
            }
        }
        Ok(())
    }
}

pub(super) fn describe(p: &Project, l: &Layer, x: &mut Value, mode: &str) -> Result<()> {
    for (k, v) in l.bindings() {
        let id = s(v, "material");
        let mut info = json!({"material":id});
        if v.get("textures").is_some() {
            info["textures"] = v["textures"].clone();
        }
        if mode != "structure" {
            let slot = p.slot(l, k)?;
            let m = p.material(id)?;
            let schema = p.surface_schema(&m.shader)?;
            for input in &schema.parameters {
                if !l.overrides(&slot, input) {
                    continue;
                }
                let mut initial = vec![];
                for i in 0..input.len() {
                    let channel = slot.channel(&input.component(i));
                    let prop = l.prop(&channel).context("Missing material channel")?;
                    initial.push(json!(prop.track.initial));
                    if let Some(values) = x["values"].as_object_mut() {
                        values.remove(&channel);
                    }
                    // Color components can each have their own timing. Preserve
                    // those as ordinary track keys instead of resampling.
                    if input.len() == 1 {
                        for field in ["keys", "curves"] {
                            if let Some(a) = x[field].as_object_mut().and_then(|o| o.remove(&channel)) {
                                info[field][&input.id] = a;
                            }
                        }
                    }
                }
                info["values"][&input.id] = if input.len() == 1 {
                    initial.pop().context("Missing value")?
                } else {
                    Value::Array(initial)
                };
            }
        }
        x["materials"][k] = info;
    }
    if let Some(obj) = x.as_object_mut() {
        obj.retain(|k, v| {
            !matches!(k.as_str(), "keys" | "values" | "curves") || v.as_object().is_none_or(|v| !v.is_empty())
        });
    }
    Ok(())
}
