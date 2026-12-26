// SPDX-License-Identifier: MPL-2.0
//! A Surface Rekala Look describes the drawing program. A material stores
//! shared data for that program. Each placement can override inputs on one
//! or more mesh slots with ordinary editor channels.
use crate::model::*;
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};
mod binding;
mod checks;
mod inputs;
mod reload;
mod slots;
mod state;
mod storage;
pub(crate) use checks::{asset_refs, layer_refs, remap_material, remap_retained};
pub(crate) use inputs::declare;
pub use inputs::{Input, Schema, TextureInput};
pub use slots::{Slot, TextureSource};
pub(crate) use slots::{geometry_slots, glb_slot, glb_slots};
#[cfg(feature = "mcp")]
pub(crate) use state::require_fields;
pub use state::{Binding, Dormant, Material, MaterialView, Settings, Textures, Values};
#[cfg(feature = "mcp")]
pub(crate) use storage::model_header;
pub(crate) use storage::{material_v1, read_asset};

pub use inputs::texture_default;
pub const BUILTINS: [(&str, &str, &str); 3] = [
    ("lit", "Lit", include_str!("../shaders/surfaces/lit.rekalalook")),
    (
        "toon",
        "Toon",
        include_str!("../shaders/surfaces/toon.rekalalook"),
    ),
    (
        "unlit",
        "Unlit",
        include_str!("../shaders/surfaces/unlit.rekalalook"),
    ),
];
pub(crate) fn builtin_source(id: &str) -> Option<&'static str> {
    BUILTINS.iter().find(|(k, _, _)| *k == id).map(|x| x.2)
}
pub fn builtin_name(id: &str) -> Option<&'static str> {
    BUILTINS.iter().find(|(k, _, _)| *k == id).map(|x| x.1)
}
pub fn builtin_schema(id: &str) -> Result<Schema> {
    let src = builtin_source(id).context("Unknown built-in surface")?;
    let line = src
        .lines()
        .next()
        .and_then(|l| l.strip_prefix("// rekala:"))
        .context("Missing built-in surface definition")?;
    Schema::parse(&serde_json::from_str(line)?)
}
impl Project {
    pub fn surface_schema(&self, id: &str) -> Result<Schema> {
        if builtin_source(id).is_some() {
            return builtin_schema(id);
        }
        let asset = self
            .asset(id)
            .with_context(|| format!("Missing Surface Rekala Look {id}"))?;
        ensure!(
            b(asset, "gpu") && s(asset, "scriptType") == "surface",
            "Select a Surface Rekala Look"
        );
        if let Some(inputs) = asset.get("surfaceInputs").filter(|x| !x.is_null()) {
            return Schema::parse(inputs);
        }
        let mut schema = Schema::parse(asset)?;
        schema.implicit_base()?;
        Ok(schema)
    }
    pub fn surface_name<'a>(&'a self, id: &str) -> &'a str {
        if let Some(title) = builtin_name(id) {
            return title;
        }
        self.asset(id).map_or("Missing shader", |v| s(v, "name"))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_surfaces_have_matching_controls() -> Result<()> {
        for (id, _, src) in BUILTINS {
            let header = crate::material::portable::manifest(src)?;
            let desc = builtin_schema(id)?;
            assert_eq!(serde_json::to_value(&desc)?, header["surfaceInputs"]);
            let items = arr(&header, "inputs");
            assert_eq!(items.len(), desc.parameters.iter().map(Input::len).sum::<usize>());
            assert_eq!(desc.base_map().map(|v| v.id.as_str()), Some("baseColorTexture"));
            assert_eq!(desc.value("baseColorFactor")?.len(), 4);
        }
        Ok(())
    }
}
