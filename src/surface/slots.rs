// SPDX-License-Identifier: MPL-2.0
//! Slot identity is the model material index, independent of mesh order and
//! display name. A glTF primitive without a material has its own fallback.
use super::*;
use crate::geometry::Geometry;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TextureSource {
    pub image: usize,
    pub name: String,
    pub tex_coord: u32,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Slot {
    pub id: String,
    pub index: usize,
    pub name: String,
    pub textures: BTreeMap<String, TextureSource>,
    pub values: BTreeMap<String, Value>,
    pub unlit: bool,
}
impl Slot {
    pub fn new(index: usize, name: &str, tint: [f32; 4], unlit: bool) -> Self {
        let title = name
            .chars()
            .filter(|ch| !ch.is_control())
            .take(256)
            .collect::<String>();
        Self {
            id: format!("slot{index}"),
            index,
            name: if title.trim().is_empty() {
                format!("Material {}", index + 1)
            } else {
                title
            },
            values: BTreeMap::from([("baseColorFactor".into(), json!(tint))]),
            textures: BTreeMap::new(),
            unlit,
        }
    }
    pub fn channel(&self, field: &str) -> String {
        format!("mat_{}_{field}", self.index)
    }
    pub fn main(&self) -> Option<&TextureSource> {
        self.textures.get("baseColorTexture")
    }
}
pub(crate) fn glb_slot(material: gltf::Material<'_>, fallback: usize) -> Slot {
    let pbr = material.pbr_metallic_roughness();
    let mut slot = Slot::new(
        material.index().unwrap_or(fallback),
        material.name().unwrap_or_default(),
        pbr.base_color_factor(),
        material.unlit(),
    );
    slot.values.extend([
        ("emissiveFactor".into(), json!(material.emissive_factor())),
        ("roughnessFactor".into(), json!(pbr.roughness_factor())),
        ("metallicFactor".into(), json!(pbr.metallic_factor())),
    ]);
    let mut texture = |role: &str, tex: gltf::Texture<'_>, tex_coord: u32| {
        let image = tex.source();
        let name = tex.name().or_else(|| image.name()).map_or_else(
            || format!("Image {}", image.index() + 1),
            |x| x.chars().take(256).collect(),
        );
        slot.textures.insert(
            role.to_owned(),
            TextureSource {
                image: image.index(),
                name,
                tex_coord,
            },
        );
    };
    for (role, info) in [
        ("baseColorTexture", pbr.base_color_texture()),
        ("metallicRoughnessTexture", pbr.metallic_roughness_texture()),
        ("emissiveTexture", material.emissive_texture()),
    ] {
        if let Some(v) = info {
            texture(role, v.texture(), v.tex_coord());
        }
    }
    if let Some(v) = material.normal_texture() {
        texture("normalTexture", v.texture(), v.tex_coord());
        slot.values.insert("normalScale".into(), json!(v.scale()));
    }
    if let Some(v) = material.occlusion_texture() {
        texture("occlusionTexture", v.texture(), v.tex_coord());
        slot.values
            .insert("occlusionStrength".into(), json!(v.strength()));
    }
    slot
}

pub(crate) fn glb_slots(doc: &gltf::Document) -> Result<Vec<Slot>> {
    let mut slots = BTreeMap::new();
    let default = doc.materials().count();
    let Some(scene) = doc.default_scene().or_else(|| doc.scenes().next()) else {
        return Ok(vec![]);
    };
    let mut queue: Vec<_> = scene.nodes().collect();
    let mut seen = BTreeSet::new();
    while let Some(node) = queue.pop() {
        if !seen.insert(node.index()) {
            continue;
        }
        queue.extend(node.children());
        if let Some(mesh) = node.mesh() {
            for prim in mesh
                .primitives()
                .filter(|p| p.mode() == gltf::mesh::Mode::Triangles)
            {
                let mat = prim.material();
                slots
                    .entry(mat.index().unwrap_or(default))
                    .or_insert_with(|| glb_slot(mat, default));
                ensure!(slots.len() <= 8192, "Model has too many material slots");
            }
        }
    }
    Ok(slots.into_values().collect())
}
pub(crate) fn geometry_slots(g: &Geometry) -> Vec<Slot> {
    let mut slots = BTreeMap::new();
    for mesh in &g.parts {
        slots.entry(mesh.slot).or_insert_with(|| {
            if let Some(data) = &mesh.original {
                return data.slot.clone();
            }
            let mut slot = Slot::new(mesh.slot, &mesh.label, mesh.tint, mesh.unlit);
            if let Some(image) = mesh.image {
                slot.textures.insert(
                    "baseColorTexture".into(),
                    TextureSource {
                        image,
                        name: format!("Image {}", image + 1),
                        tex_coord: 0,
                    },
                );
            }
            slot
        });
    }
    slots.into_values().collect()
}
impl Project {
    pub fn slots(&self, l: &Layer) -> Result<Vec<Slot>> {
        ensure!(
            l.material_target() && l.kind != "output",
            "Select a model or 3D mesh"
        );
        if l.kind == "model" {
            let asset = self.asset(&l.asset).context("Model is missing from Assets")?;
            if let Some(data) = asset.get("materialSlots") {
                let slots: Vec<Slot> = serde_json::from_value(data.clone()).context("Invalid model slots")?;
                ensure!(
                    slots.len() <= 8192
                        && slots
                            .iter()
                            .all(|slot| slot.index <= 1_000_000 && slot.id == format!("slot{}", slot.index)),
                    "Invalid slot table"
                );
                if !slots.is_empty() {
                    return Ok(slots);
                }
            }
        }
        Ok(vec![Slot::new(0, "Surface", [1.; 4], false)])
    }
    pub fn slot(&self, l: &Layer, id: &str) -> Result<Slot> {
        let slots = self.slots(l)?;
        if let Some(slot) = slots.iter().find(|x| x.id == id) {
            return Ok(slot.clone());
        }
        let mut matched = slots.iter().filter(|s| s.name == id);
        let slot = matched.next().with_context(|| {
            format!(
                "No material slot {id:?} on {}. Available slots: {}",
                l.name,
                slots
                    .iter()
                    .take(12)
                    .map(|x| format!("{} ({})", x.id, x.name))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
        ensure!(
            matched.next().is_none(),
            "More than one slot is named {id:?}. Use the slot ID, such as {}",
            slot.id
        );
        Ok(slot.clone())
    }
}
