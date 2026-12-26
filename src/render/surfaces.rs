// SPDX-License-Identifier: MPL-2.0
//! Resolve shared settings, local animation and the model's original glTF
//! maps for a draw. Nothing here mutates the imported model or shader.
use super::{Renderer, View, looks::Program};
use crate::{
    geometry::{Mesh, embedded_texture},
    model::*,
    surface::{Slot, TextureInput},
};
use anyhow::{Context, Result, bail, ensure};
use std::sync::Arc;
use wgpu::Texture;

pub(super) struct Prepared {
    pub program: Arc<Program>,
    pub base: Option<Texture>,
    pub textures: Vec<Texture>,
    pub values: Vec<f32>,
    pub uv1: u32,
}

pub(super) struct Source<'a> {
    pub mesh: &'a Mesh,
    pub display: Option<&'a Texture>,
    pub embedded: Option<&'a Texture>,
    pub layer: &'a Layer,
    pub tick: i32,
    pub direct: Option<&'a Arc<Program>>,
}
impl Renderer {
    fn swatch(&mut self, id: &str) -> Result<Texture> {
        if id == "white" {
            return Ok(self.white.clone());
        }
        let key = format!("material-swatch:{id}");
        if let Some(t) = self.stills.get(&key) {
            return Ok(t.clone());
        }
        let rgba = match id {
            "flatNormal" => [128, 128, 255, 255],
            "transparent" => [0, 0, 0, 0],
            "black" => [0, 0, 0, 255],
            _ => bail!("Unknown default map {id}"),
        };
        let image = image::RgbaImage::from_pixel(1, 1, image::Rgba(rgba));
        let t = self.upload_filtered(&image)?;
        self.cache_texture(key, &t);
        Ok(t)
    }

    fn original_map(&mut self, src: &Source<'_>, slot: &Slot, input: &TextureInput) -> Result<Texture> {
        if input.role == "baseColorTexture"
            && let Some(map) = src.display.or(src.embedded)
        {
            return Ok(map.clone());
        }
        if let Some(link) = slot.textures.get(&input.role) {
            if Some(link.image) == src.mesh.image
                && let Some(t) = src.embedded
            {
                return Ok(t.clone());
            }
            let key = format!("model-map:{}:{}", src.layer.asset, link.image);
            if let Some(tex) = self.stills.get(&key) {
                self.loads.texture_reuses += 1;
                return Ok(tex.clone());
            }
            if let Some(data) = src
                .mesh
                .original
                .as_ref()
                .and_then(|info| info.maps.get(&link.image))
            {
                let im = embedded_texture(data)?;
                let tex = self.upload_filtered(&im)?;
                self.cache_texture(key, &tex);
                self.loads.embedded += 1;
                return Ok(tex);
            }
        }
        self.swatch(input.fallback())
    }

    pub(super) fn prepare_surface(&mut self, v: &View<'_>, src: Source<'_>) -> Result<Option<Arc<Prepared>>> {
        let l = src.layer;
        let id = format!("slot{}", src.mesh.slot);
        let maps = l.slot_maps(&id);
        let asset = l.slot_material(&id);
        let material = (!asset.is_empty())
            .then(|| v.project.active_material(asset))
            .transpose()?;
        let program = if let Some(m) = &material {
            self.program(v, m.shader)?
        } else if let Some(legacy) = src.direct {
            legacy.clone()
        } else {
            return Ok(None);
        };
        ensure!(program.kind == "surface", "Choose a Surface Rekala Look");
        let Some(schema) = &program.surface else {
            ensure!(
                material.is_none(),
                "Reimport this Surface Rekala Look to enable material controls"
            );
            return Ok(None);
        };
        let fallback;
        let slot = if let Some(source) = &src.mesh.original {
            &source.slot
        } else {
            fallback = Slot::new(src.mesh.slot, &src.mesh.label, src.mesh.tint, src.mesh.unlit);
            &fallback
        };
        let mut values = Vec::new();
        if let Some(m) = &material {
            for param in &schema.parameters {
                let value = m.value(slot, param);
                for i in 0..param.len() {
                    let k = slot.channel(&param.component(i));
                    let base = param.scalar(value, i)?;
                    values.push(l.v(&k, src.tick, base).clamp(param.min, param.max) as f32);
                }
            }
            ensure!(
                values.len() == program.input_count(),
                "Surface inputs changed. Reload the shader"
            );
        }
        let mut textures = Vec::with_capacity(schema.textures.len());
        let mut uv1 = 0u32;
        let mut base = None;
        for (i, input) in schema.textures.iter().enumerate() {
            let id = maps
                .and_then(|b| b.get(&input.id))
                .and_then(serde_json::Value::as_str)
                .or_else(|| material.as_ref().map(|m| m.texture(input)))
                .unwrap_or(input.default.as_str());
            let original = slot.textures.get(&input.role);
            let channel = original.map_or(0, |tex| tex.tex_coord);
            ensure!(channel <= 1, "{} uses unsupported UV set {channel}", input.label);
            if channel == 1 {
                uv1 |= 1 << i;
            }
            let map = match id {
                "source" => self.original_map(&src, slot, input)?,
                default if crate::surface::texture_default(default) => self.swatch(default)?,
                _ => {
                    let image = v
                        .project
                        .asset(id)
                        .filter(|v| s(v, "kind") == "image")
                        .with_context(|| format!("{} refers to missing image {id}", input.label))?;
                    self.map_texture(v.root, s(image, "path"))
                        .with_context(|| format!("{} · {}", slot.name, input.label))?
                }
            };
            if input.role == "baseColorTexture" && base.is_none() {
                base = Some(map.clone());
                if channel == 1 {
                    uv1 |= 1 << 8;
                }
            }
            textures.push(map);
        }
        Ok(Some(Arc::new(Prepared {
            program,
            values,
            textures,
            base,
            uv1,
        })))
    }
}
