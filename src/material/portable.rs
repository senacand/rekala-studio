// SPDX-License-Identifier: MPL-2.0
//! WGSL authoring surface for Rekala Look files. Append the ABI so diagnostic
//! coordinates for user code still refer to the original file and line.
use crate::model::{arr, s};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{collections::BTreeSet, fmt::Write};
use wgpu::naga::{
    self,
    valid::{Capabilities, ValidationFlags, Validator},
};

pub fn template(kind: &str) -> Result<&'static str> {
    Ok(match kind {
        "effect" => include_str!("../../sdk/looks/effect.rekalalook"),
        "transition" => include_str!("../../sdk/looks/transition.rekalalook"),
        "surface" => include_str!("../../sdk/looks/surface.rekalalook"),
        "world" => include_str!("../../sdk/looks/world.rekalalook"),
        "2d" => include_str!("../../sdk/looks/2d.rekalalook"),
        _ => bail!("Choose 2d, effect, transition, surface or world for a Rekala Look"),
    })
}

pub fn resources(code: &str, entry: &str, out: &mut BTreeSet<u32>) -> Result<()> {
    let module =
        naga::front::wgsl::parse_str(code).map_err(|e| anyhow::anyhow!("{}", e.emit_to_string(code)))?;
    let info = Validator::new(ValidationFlags::all(), Capabilities::default())
        .validate(&module)
        .map_err(|e| anyhow::anyhow!("{}", e.emit_to_string(code)))?;
    let index = module
        .entry_points
        .iter()
        .position(|e| e.name == entry)
        .with_context(|| format!("Missing {entry} shader entry point"))?;
    let uses = info.get_entry_point(index);
    for (id, global) in module.global_variables.iter() {
        if let Some(binding) = global.binding {
            ensure!(
                binding.group == 0 && binding.binding <= 18 && binding.binding != 6,
                "Invalid Rekala Look binding {}",
                binding.binding
            );
            // Automatic wgpu layouts omit resources referenced only by dead helpers.
            if !uses[id].is_empty() {
                out.insert(binding.binding);
            }
        }
    }
    Ok(())
}

pub fn manifest(source: &str) -> Result<Value> {
    ensure!(source.len() <= 256 * 1024, "Keep the WGSL file below 256 KiB");
    let line = source
        .lines()
        .take(10)
        .find_map(|line| {
            let line = line.trim();
            line.strip_prefix("// rekala:")
                .or_else(|| line.strip_prefix("// mvstudio:"))
        })
        .context("Add a // rekala: header in the first ten lines")?;
    let mut meta: Value = serde_json::from_str(line).context("Invalid Rekala Look header")?;
    let kind = s(&meta, "kind");
    ensure!(
        matches!(kind, "surface" | "world" | "2d" | "effect" | "transition"),
        "Choose a Rekala Look type"
    );
    for key in [
        "inputs",
        "vs",
        "fs",
        "maps",
        "triangles",
        "materials",
        "context",
        "portable",
        "surfaceInputs",
    ] {
        ensure!(meta.get(key).is_none(), "Reserved Rekala Look key {key}");
    }
    for key in ["timeDependent", "depthWrite", "blend", "mipmaps", "subjectMatte"] {
        if let Some(value) = meta.get(key) {
            ensure!(value.is_boolean(), "{key} must be true or false");
        }
    }
    if let Some(values) = meta.get("parameters") {
        ensure!(values.is_array(), "parameters must be an array");
    }
    let mut inputs = Vec::new();
    let mut code = String::from(source);
    code.push('\n');
    code.push_str(include_str!("abi.wgsl"));
    let mesh = kind == "surface";
    ensure!(
        mesh || meta.get("textures").is_none(),
        "Only a Surface Rekala Look can declare material textures"
    );
    let mut surface = if mesh {
        Some(crate::surface::declare(&mut meta, &mut code)?)
    } else {
        None
    };
    let mut ids = BTreeSet::new();
    for (i, item) in arr(&meta, "parameters").iter().enumerate() {
        let name = s(item, "id");
        ensure!(
            i < 128
                && !name.is_empty()
                && name.len() <= 64
                && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                && ids.insert(name),
            "Invalid or repeated parameter {name}"
        );
        writeln!(
            code,
            "fn param_{name}()->f32 {{return look.inputs[{}][{}];}}",
            i / 4,
            i % 4
        )?;
        inputs.push(name.to_owned());
    }
    if mesh {
        code.push_str(include_str!("lighting.wgsl"));
        code.push_str(include_str!("mesh.wgsl"));
    } else {
        code.push_str("\n@fragment fn fs_main(@builtin(position) p:vec4f)->@location(0) vec4f {return shade(p.xy/look.size.xy);}\n");
    }
    let mut slots = BTreeSet::new();
    resources(&code, "fs_main", &mut slots)?;
    if mesh {
        resources(&code, "vs_main", &mut slots)?;
    }
    if let Some(schema) = &mut surface {
        if meta.get("textures").is_none() && slots.contains(&5) {
            schema.implicit_base()?;
        }
        meta["surfaceInputs"] = serde_json::to_value(schema)?;
    }
    if slots.contains(&3) {
        meta["subjectMatte"] = json!(true);
    }
    meta["portable"] = json!(1);
    meta["inputs"] = json!(inputs);
    if mesh {
        meta["vs"] = Value::String(code.clone());
    }
    meta["fs"] = Value::String(code);
    Ok(meta)
}
