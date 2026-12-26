// SPDX-License-Identifier: MPL-2.0
//! Data that is shared belongs to the material. Values driven by a Scene's
//! clock are ordinary properties on that Scene's layer. Shader switches keep
//! dormant channels outside the timeline until their shader is restored.
use super::*;
use crate::animation::Track;

pub type Textures = BTreeMap<String, String>;
pub type Values = BTreeMap<String, Value>;

#[derive(Clone, Default, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub textures: Textures,
    pub values: Values,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Material {
    pub shader: String,
    #[serde(default)]
    pub textures: Textures,
    #[serde(default)]
    pub values: Values,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub retained: BTreeMap<String, Settings>,
}
#[derive(Clone, Default, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Dormant {
    pub textures: Textures,
    pub tracks: BTreeMap<String, Vec<Track>>,
}
#[derive(Clone, Default, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Binding {
    pub material: String,
    pub textures: Textures,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub retained: BTreeMap<String, Dormant>,
}

/// Match exact stable IDs before considering semantics. Ambiguous roles
/// deliberately remain unassigned.
fn matches<'a, T>(
    old: &'a [T],
    new: &'a [T],
    id: impl Fn(&T) -> &str,
    role: impl Fn(&T) -> &str,
    compatible: impl Fn(&T, &T) -> bool,
) -> Vec<(&'a T, &'a T)> {
    let mut taken = BTreeSet::new();
    let mut matched = BTreeSet::new();
    let mut result = vec![];
    for to in new {
        if let Some(from) = old.iter().find(|p| id(p) == id(to) && compatible(p, to)) {
            taken.insert(id(from));
            matched.insert(id(to));
            result.push((from, to));
        }
    }
    for to in new {
        if matched.contains(id(to)) || role(to).is_empty() {
            continue;
        }
        let mut candidates = old
            .iter()
            .filter(|p| !taken.contains(id(p)) && role(p) == role(to) && compatible(p, to));
        let Some(from) = candidates.next() else {
            continue;
        };
        if candidates.next().is_some()
            || new
                .iter()
                .filter(|p| !matched.contains(id(p)) && role(p) == role(from) && compatible(from, p))
                .count()
                != 1
        {
            continue;
        }
        taken.insert(id(from));
        result.push((from, to));
    }
    result
}
pub(super) struct Correspondence<'a> {
    pub values: Vec<(&'a Input, &'a Input)>,
    maps: Vec<(&'a TextureInput, &'a TextureInput)>,
}
impl<'a> Correspondence<'a> {
    pub fn between(old: &'a Schema, new: &'a Schema) -> Self {
        Self {
            values: matches(
                &old.parameters,
                &new.parameters,
                |i| &i.id,
                |i| &i.role,
                Input::compatible,
            ),
            maps: matches(&old.textures, &new.textures, |i| &i.id, |i| &i.role, |_, _| true),
        }
    }
    pub fn maps(&self, prev: &Textures, restored: &mut Textures) {
        for (from, to) in &self.maps {
            if let Some(value) = prev.get(&from.id) {
                restored.insert(to.id.clone(), value.clone());
            } else {
                restored.remove(&to.id);
            }
        }
    }
}
impl Material {
    pub fn new(shader: &str) -> Self {
        Self {
            shader: shader.into(),
            textures: Textures::new(),
            values: Values::new(),
            retained: BTreeMap::new(),
        }
    }
    pub fn from_asset(a: &Value) -> Result<Self> {
        ensure!(s(a, "kind") == "material", "Choose an MV material");
        serde_json::from_value(a["material"].clone()).context("Invalid MV material")
    }
    pub fn value<'a>(&'a self, slot: &'a Slot, input: &'a Input) -> &'a Value {
        input.resolve(self.values.get(&input.id), slot)
    }
    pub fn texture<'a>(&'a self, input: &'a TextureInput) -> &'a str {
        self.textures
            .get(&input.id)
            .map_or(input.default.as_str(), String::as_str)
    }
    pub(super) fn switch(&mut self, id: &str, pairs: &Correspondence<'_>) {
        let current = Settings {
            textures: std::mem::take(&mut self.textures),
            values: std::mem::take(&mut self.values),
        };
        let mut restored = self.retained.remove(id).unwrap_or_default();
        pairs.maps(&current.textures, &mut restored.textures);
        for (from, to) in &pairs.values {
            // A narrower shader could not have represented this stored value.
            // Its default must not erase the original on the return journey.
            if restored
                .values
                .get(&to.id)
                .is_some_and(|v| from.normalize(v).is_err())
            {
                continue;
            }
            if let Some(value) = current.values.get(&from.id) {
                if let Ok(value) = to.normalize(value) {
                    restored.values.insert(to.id.clone(), value);
                }
            } else {
                restored.values.remove(&to.id);
            }
        }
        self.retained
            .insert(std::mem::replace(&mut self.shader, id.into()), current);
        self.textures = restored.textures;
        self.values = restored.values;
    }
}
pub fn parameters<'a>(patch: &'a Value, key: &str) -> Result<impl Iterator<Item = (&'a String, &'a Value)>> {
    let map = patch
        .get(key)
        .map(|x| {
            x.as_object()
                .with_context(|| format!("{key} must map input names to settings"))
        })
        .transpose()?;
    Ok(map.into_iter().flatten())
}
pub fn require_fields(value: &Value, permitted: &str) -> Result<()> {
    for name in value.as_object().context("Expected an object")?.keys() {
        ensure!(
            permitted.split_whitespace().any(|k| k == name),
            "Unexpected material field {name:?}"
        );
    }
    Ok(())
}
pub(super) fn patch_maps(
    project: &Project,
    schema: &Schema,
    settings: &mut Textures,
    patch: &Value,
) -> Result<()> {
    for (key, value) in parameters(patch, "textures")? {
        schema.texture(key)?;
        if value.is_null() {
            settings.remove(key);
        } else {
            let id = value
                .as_str()
                .context("Use an image asset ID or null to reset the texture")?;
            ensure!(
                texture_default(id) || project.asset(id).is_some_and(|a| s(a, "kind") == "image"),
                "Texture {key} needs an image asset. Received {id:?}"
            );
            settings.insert(key.clone(), id.to_string());
        }
    }
    Ok(())
}
impl Input {
    fn resolve<'a>(&'a self, explicit: Option<&'a Value>, slot: &'a Slot) -> &'a Value {
        explicit
            .or_else(|| slot.values.get(&self.role).filter(|v| self.normalize(v).is_ok()))
            .unwrap_or(&self.default)
    }
}

/// Borrow only the current shader inputs. Decoding a complete material or
/// binding in a draw loop would also deserialize every inactive animation.
#[derive(Clone, Copy)]
pub struct MaterialView<'a> {
    pub shader: &'a str,
    data: &'a Value,
}
impl MaterialView<'_> {
    pub fn value<'a>(&'a self, slot: &'a Slot, input: &'a Input) -> &'a Value {
        input.resolve(self.data["values"].get(&input.id), slot)
    }
    pub fn texture<'a>(&'a self, input: &'a TextureInput) -> &'a str {
        self.data["textures"]
            .get(&input.id)
            .and_then(Value::as_str)
            .unwrap_or(&input.default)
    }
}

impl Project {
    pub fn active_material(&self, id: &str) -> Result<MaterialView<'_>> {
        let a = self
            .asset(id)
            .filter(|a| s(a, "kind") == "material")
            .with_context(|| format!("Missing material {id}"))?;
        let data = &a["material"];
        let shader = data["shader"].as_str().context("Choose a material shader")?;
        Ok(MaterialView { shader, data })
    }
    pub fn material(&self, id: &str) -> Result<Material> {
        Material::from_asset(
            self.asset(id)
                .with_context(|| format!("Missing material {id:?}"))?,
        )
    }
    pub fn material_assignments<'a>(
        &'a self,
        id: &'a str,
    ) -> impl Iterator<Item = (&'a Source, &'a Layer, &'a str)> {
        self.sources.iter().flat_map(move |sc| {
            sc.layers.iter().flat_map(move |l| {
                l.bindings().filter_map(move |(slot, data)| {
                    (s(data, "material") == id).then_some((sc.as_ref(), l.as_ref(), slot.as_str()))
                })
            })
        })
    }
    pub fn material_usage(&self, id: &str) -> Vec<Value> {
        self.material_assignments(id).map(|(sc,l,slot)|json!({"source":sc.id,"scene":sc.name,"isSet":sc.is_set,"group":l.id,"layer":l.name,"slot":slot})).collect()
    }
    pub fn new_material(&mut self, name: &str, shader: &str, copy: Option<&str>) -> Result<String> {
        ensure!(valid_name(name), "Choose a material name of up to 100 characters");
        let mut m = if let Some(src) = copy {
            self.material(src)?
        } else {
            Material::new(if shader.is_empty() { "lit" } else { shader })
        };
        if !shader.is_empty() && m.shader != shader {
            let from = self.surface_schema(&m.shader)?;
            let to = self.surface_schema(shader)?;
            m.switch(shader, &Correspondence::between(&from, &to));
        }
        self.surface_schema(&m.shader)?;
        let id = uid("material");
        self.assets.push(Arc::new(json!({"id":id,"kind":"material","name":name,"path":format!("Assets/Materials/{id}.mvmat"),"material":m})));
        Ok(id)
    }
    /// Build all affected layer revisions privately. No half-migrated model
    /// can be observed by an undo snapshot, render job or another MCP client.
    pub fn edit_material(&mut self, id: &str, patch: &Value) -> Result<()> {
        require_fields(patch, "name shader textures values")?;
        let mut m = self.material(id)?;
        let next = patch
            .get("shader")
            .map(|x| x.as_str().context("Use a shader ID"))
            .transpose()?
            .unwrap_or(&m.shader)
            .to_owned();
        let schema = self.surface_schema(&next)?;
        let mut asset = self.asset(id).context("Missing material")?.clone();
        if let Some(name) = patch.get("name") {
            ensure!(
                name.as_str().is_some_and(valid_name),
                "Choose a material name of up to 100 characters"
            );
            asset["name"] = name.clone();
        }
        let mut changes = vec![];
        if m.shader != next {
            let prior = self.surface_schema(&m.shader)?;
            let pairs = Correspondence::between(&prior, &schema);
            for sc in &self.sources {
                for layer in &sc.layers {
                    let mut edited = None;
                    for (slot, _) in layer.bindings().filter(|(_, v)| s(v, "material") == id) {
                        let slot = self.slot(layer, slot)?;
                        let l = edited.get_or_insert_with(|| layer.as_ref().clone());
                        l.remap_slot(&slot, &m.shader, &next, &prior, &schema, &pairs)?;
                    }
                    if let Some(l) = edited {
                        changes.push((sc.id.clone(), l));
                    }
                }
            }
            m.switch(&next, &pairs);
        }
        patch_maps(self, &schema, &mut m.textures, patch)?;
        for (k, v) in parameters(patch, "values")? {
            let param = schema.value(k)?;
            if v.is_null() {
                m.values.remove(k);
            } else {
                m.values.insert(k.clone(), param.normalize(v)?);
            }
        }
        ensure!(
            m.retained.len() <= 256,
            "This material has too many previous shader layouts"
        );
        asset["material"] = serde_json::to_value(m)?;
        for (sc, l) in changes {
            let owner = l.id.clone();
            *self.source_mut(&sc)?.layer_mut(&owner)? = l;
        }
        *self
            .assets
            .iter_mut()
            .find(|a| s(a, "id") == id)
            .context("Material missing")? = Arc::new(asset);
        Ok(())
    }
}
