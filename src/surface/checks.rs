// SPDX-License-Identifier: MPL-2.0
//! Material reference traversal is shared by project validation, deletion,
//! archiving and material import. Inactive shader settings own resources too.
use super::*;
use crate::animation::{MAX_TICKS, Track, valid_ease};

fn textures(v: &Value) -> impl Iterator<Item = &str> {
    v.get("textures")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter_map(|(_, v)| v.as_str())
        .filter(|id| !texture_default(id))
}
fn dependencies(v: &Value) -> impl Iterator<Item = &str> {
    textures(v).chain(
        v.get("retained")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
            .flat_map(|(id, entry)| {
                std::iter::once(id.as_str())
                    .filter(|id| builtin_name(id).is_none())
                    .chain(textures(entry))
            }),
    )
}
pub fn asset_refs(a: &Value) -> impl Iterator<Item = &str> {
    let m = &a["material"];
    std::iter::once(s(m, "shader"))
        .filter(|id| !id.is_empty() && builtin_name(id).is_none())
        .chain(dependencies(m))
}
pub fn layer_refs(l: &Layer) -> impl Iterator<Item = &str> {
    l.bindings()
        .flat_map(|(_, v)| std::iter::once(s(v, "material")).chain(dependencies(v)))
}
pub fn remap_retained(v: &mut Value, map: &BTreeMap<String, String>) {
    if let Some(fields) = v.get_mut("retained").and_then(Value::as_object_mut) {
        *fields = std::mem::take(fields)
            .into_iter()
            .map(|(id, x)| (map.get(&id).cloned().unwrap_or(id), x))
            .collect();
    }
}
pub(crate) fn remap_material(v: &mut Value, map: &BTreeMap<String, String>) {
    let one = |x: &mut Value| {
        if let Some(id) = x.as_str().and_then(|id| map.get(id)) {
            *x = json!(id);
        }
    };
    if let Some(id) = v.get_mut("shader") {
        one(id);
    }
    let maps = |table: &mut Value| {
        if let Some(obj) = table.get_mut("textures").and_then(Value::as_object_mut) {
            for x in obj.values_mut() {
                one(x);
            }
        }
    };
    maps(v);
    if let Some(fields) = v.get_mut("retained").and_then(Value::as_object_mut) {
        for x in fields.values_mut() {
            maps(x);
        }
    }
    remap_retained(v, map);
}

fn check_track(t: &Track, input: &Input) -> Result<()> {
    let valid = |v: f64| {
        v.is_finite()
            && v >= input.min - 1e-6
            && v <= input.max + 1e-6
            && (!matches!(input.kind.as_str(), "choice" | "enum" | "integer" | "toggle")
                || v.fract().abs() < 1e-6)
    };
    ensure!(
        valid(t.initial)
            && t.keys.len() <= MAX_TICKS as usize
            && t.keys.windows(2).all(|p| p[0].frame < p[1].frame)
            && t.keys.iter().all(|k| valid(k.value)
                && k.frame.unsigned_abs() <= MAX_TICKS as u32
                && k.in_slope.is_finite()
                && k.out_slope.is_finite()
                && valid_ease(&k.ease)),
        "Invalid keyframe or value for {}",
        input.label
    );
    Ok(())
}
impl Project {
    fn valid_maps(&self, schema: &Schema, maps: &Textures) -> Result<()> {
        for (k, id) in maps {
            schema.texture(k)?;
            ensure!(
                texture_default(id) || self.asset(id).is_some_and(|a| s(a, "kind") == "image"),
                "Missing image {id} for {k}"
            );
        }
        Ok(())
    }
    fn valid_settings(&self, schema: &Schema, values: &Values, textures: &Textures) -> Result<()> {
        self.valid_maps(schema, textures)?;
        for (k, v) in values {
            schema.value(k)?.normalize(v)?;
        }
        Ok(())
    }
    pub(crate) fn validate_surfaces(&self) -> Result<()> {
        let mut materials = BTreeMap::new();
        let mut shaders = BTreeMap::new();
        for a in self.assets.iter().filter(|a| s(a, "kind") == "material") {
            let id = s(a, "id");
            ensure!(
                id.starts_with("material_")
                    && inputs::identifier(id)
                    && s(a, "path") == format!("Assets/Materials/{id}.mvmat")
                    && valid_name(s(a, "name")),
                "Invalid material name or path {id}"
            );
            let m = Material::from_asset(a)?;
            ensure!(
                m.retained.len() <= 256 && !m.retained.contains_key(&m.shader),
                "Invalid shader history"
            );
            for key in std::iter::once(&m.shader).chain(m.retained.keys()) {
                if !shaders.contains_key(key) {
                    shaders.insert(key.clone(), self.surface_schema(key)?);
                }
                let schema = shaders.get(key).context("Missing material layout")?;
                if let Some(stored) = m.retained.get(key) {
                    self.valid_settings(schema, &stored.values, &stored.textures)?;
                } else {
                    self.valid_settings(schema, &m.values, &m.textures)
                        .with_context(|| format!("Material {}", s(a, "name")))?;
                }
            }
            materials.insert(id, m.shader);
        }
        for l in self.sources.iter().flat_map(|sc| &sc.layers) {
            let Some(data) = l.meta.get("slotBindings") else {
                continue;
            };
            let entries = data.as_object().context("Invalid material slots")?;
            if entries.is_empty() {
                continue;
            }
            let slots = self.slots(l)?;
            let mut seen = BTreeSet::new();
            for (id, value) in entries {
                let slot = slots
                    .iter()
                    .find(|slot| slot.id == *id)
                    .with_context(|| format!("Missing {id} on {}", l.name))?;
                let binding: Binding = serde_json::from_value(value.clone())?;
                let key = materials
                    .get(binding.material.as_str())
                    .with_context(|| format!("Missing material {} on {}", binding.material, l.name))?;
                let schema = shaders.get(key).context("Invalid surface layout")?;
                self.valid_maps(schema, &binding.textures)?;
                for p in &schema.parameters {
                    if !l.overrides(slot, p) {
                        continue;
                    }
                    for i in 0..p.len() {
                        let field = slot.channel(&p.component(i));
                        let prop = l.prop(&field).context("Incomplete local override")?;
                        check_track(&prop.track, p)?;
                        seen.insert(field);
                    }
                }
                ensure!(
                    binding.retained.len() <= 256 && !binding.retained.contains_key(key),
                    "Invalid slot history"
                );
                for (shader, saved) in &binding.retained {
                    if !shaders.contains_key(shader) {
                        shaders.insert(shader.clone(), self.surface_schema(shader)?);
                    }
                    let old = shaders.get(shader).context("Unknown retained shader")?;
                    self.valid_maps(old, &saved.textures)?;
                    for (k, group) in &saved.tracks {
                        let p = old.value(k)?;
                        ensure!(group.len() == p.len(), "Invalid stored color");
                        for t in group {
                            check_track(t, p)?;
                        }
                    }
                }
            }
            for (k, p) in &l.props {
                ensure!(
                    s(&p.meta, "slot").is_empty() || !k.starts_with("mat_") || seen.contains(k),
                    "Stale material control {k} on {}",
                    l.name
                );
            }
        }
        Ok(())
    }
}
