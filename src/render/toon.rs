// SPDX-License-Identifier: MPL-2.0
//! lilToon-style material bindings. See licenses/lilToon.txt.
use super::{Renderer, pipeline::*};
use crate::material::{Look, Material};
use crate::model::resolve;
use anyhow::{Context, Result, ensure};
use std::path::Path;
use wgpu::*;
pub(super) const MAPS: [&str; 10] = [
    "_ShadowStrengthMask",
    "_Main2ndTex",
    "_MatCapTex",
    "_MatCapBlendMask",
    "_BumpMap",
    "_AlphaMask",
    "_OutlineWidthMask",
    "_MetallicGlossMap",
    "_SmoothnessTex",
    "_ReflectionColorTex",
];
#[derive(Clone)]
pub(super) struct Style {
    pub group: BindGroup,
    pub color: Option<Texture>,
    pub tint: [f32; 4],
    pub alpha: f32,
    pub outline: Option<BindGroup>,
    pub blend: bool,
    pub flip_normal: f32,
    pub outline_cull: f32,
}
pub(super) fn empty(g: &crate::gpu::Gpu, world: &RenderPipeline, white: &Texture) -> BindGroup {
    let maps = std::array::from_fn(|_| white.create_view(&Default::default()));
    group(g, world, &[[0.; 4]; 20], &maps)
}
fn group(
    g: &crate::gpu::Gpu,
    world: &RenderPipeline,
    data: &[[f32; 4]; 20],
    maps: &[TextureView; 10],
) -> BindGroup {
    let settings = uniform(g, data);
    let mut entries = vec![BindGroupEntry {
        binding: 0,
        resource: settings.as_entire_binding(),
    }];
    for (index, view) in maps.iter().enumerate() {
        entries.push(BindGroupEntry {
            binding: 1 + index as u32,
            resource: BindingResource::TextureView(view),
        });
    }
    g.device.create_bind_group(&BindGroupDescriptor {
        label: Some("Toon material"),
        layout: &world.get_bind_group_layout(2),
        entries: &entries,
    })
}
impl Renderer {
    pub(super) fn map_texture(&mut self, root: &Path, file: &str) -> Result<Texture> {
        let key = format!("map:{file}");
        if let Some(tex) = self.stills.get(&key) {
            self.loads.texture_reuses += 1;
            return Ok(tex.clone());
        }
        let path = resolve(root, file)?;
        ensure!(
            path.metadata()?.len() < 128 * 1024 * 1024,
            "Texture exceeds 128 MiB"
        );
        let dims = image::image_dimensions(&path)?;
        ensure!(
            dims.0.max(dims.1) <= 8192 && u64::from(dims.0) * u64::from(dims.1) <= 32 * 1024 * 1024,
            "Oversized material image"
        );
        let pixels = image::open(&path)?.to_rgba8();
        self.upload_map(key, pixels)
    }
    fn slot_texture(&mut self, root: &Path, look: &Look, path: &str) -> Result<Texture> {
        if !path.starts_with("$map:") {
            return self.map_texture(root, path);
        }
        let key = format!("embedded:{}", look.image_digest(path)?);
        if let Some(tex) = self.stills.get(&key) {
            self.loads.texture_reuses += 1;
            return Ok(tex.clone());
        }
        let image = look.embedded_image(path)?;
        self.loads.embedded += 1;
        self.upload_map(key, image)
    }
    fn upload_map(&mut self, key: String, pixels: image::RgbaImage) -> Result<Texture> {
        let tex = self.upload_filtered(&pixels)?;
        self.cache_texture(key, &tex);
        Ok(tex)
    }
    pub(super) fn toon(
        &mut self,
        root: &Path,
        look: &str,
        slot: usize,
        file: &Look,
        m: &Material,
    ) -> Result<Style> {
        let key = (look.to_string(), slot);
        if let Some(style) = self.toons.get(&key) {
            return Ok(style.clone());
        }
        let f = |k| m.scalar(k, 0.);
        let lit = |k| m.scalar(k, 1.);
        let tint = m.color("_Color", [1.; 4]);
        let mut values = [[0.; 4]; 20];
        values[0] = [1., f("_LightMinLimit"), lit("_LightMaxLimit"), f("_AsUnlit")];
        values[1] = m.color("_ShadowColor", [0.77, 0.72, 0.82, 1.]);
        values[2] = m.color("_Shadow2ndColor", [0.; 4]);
        values[3] = m.color("_Shadow3rdColor", [0.; 4]);
        values[4] = m.color("_ShadowBorderColor", [0.; 4]);
        values[5] = [
            f("_ShadowBorder"),
            f("_ShadowBlur"),
            f("_Shadow2ndBorder"),
            f("_Shadow2ndBlur"),
        ];
        values[6] = [
            f("_Shadow3rdBorder"),
            f("_Shadow3rdBlur"),
            f("_ShadowBorderRange"),
            f("_UseShadow") * lit("_ShadowStrength"),
        ];
        values[7] = [
            f("_AAStrength"),
            f("_ShadowMainStrength"),
            f("_ShadowEnvStrength"),
            f("_MonochromeLighting"),
        ];
        values[8] = [
            f("_UseMain2ndTex"),
            f("_Main2ndTexBlendMode"),
            f("_Main2ndTex_Cull"),
            if m.texture("_BumpMap").is_some() {
                f("_UseBumpMap") * lit("_BumpScale")
            } else {
                0.
            },
        ];
        values[9] = m.color("_Color2nd", [1.; 4]);
        values[10] = m.color("_MatCapColor", [1.; 4]);
        values[11] = [
            f("_UseMatCap") * lit("_MatCapBlend"),
            f("_MatCapBlendMode"),
            f("_UseRim"),
            f("_AlphaMaskMode"),
        ];
        values[12] = m.color("_RimColor", [1.; 4]);
        values[13] = [
            f("_RimBorder"),
            f("_RimBlur"),
            lit("_RimFresnelPower"),
            f("_RimEnableLighting"),
        ];
        values[14] = [f("_UseReflection"), f("_Metallic"), f("_Smoothness"), f("_Cull")];
        values[15] = m.color("_OutlineColor", [0., 0., 0., 1.]);
        values[16] = [
            f("_OutlineWidth") * 0.001,
            f("_OutlineEnableLighting"),
            0.,
            f("_OutlineFixWidth"),
        ];
        values[17] = m.uv.get("_MainTex").copied().unwrap_or([1., 1., 0., 0.]);
        values[18] = m.uv.get("_Main2ndTex").copied().unwrap_or([1., 1., 0., 0.]);
        values[19] = [
            lit("_AlphaMaskScale"),
            f("_AlphaMaskValue"),
            f("_UseEmission"),
            f32::from(m.shader == "lilToon/VertexColor"),
        ];
        let prior = self.stills.evictions;
        let color = m
            .texture("_MainTex")
            .map(|p| self.slot_texture(root, file, p))
            .transpose()?;
        let mut maps = std::array::from_fn(|_| self.white.create_view(&Default::default()));
        for (map, view) in MAPS.iter().zip(maps.iter_mut()) {
            if let Some(path) = m.texture(map) {
                *view = self
                    .slot_texture(root, file, path)
                    .with_context(|| format!("Missing {map}"))?
                    .create_view(&Default::default());
            }
        }
        let draw = group(&self.gpu, &self.lighting.opaque, &values, &maps);
        let outline = if m.outline() && values[16][0] > 0. {
            values[16][2] = 1.;
            Some(group(&self.gpu, &self.lighting.opaque, &values, &maps))
        } else {
            None
        };
        let blend = m.shader.contains("Transparent");
        let tested = m.shader.contains("Cutout");
        let style = Style {
            flip_normal: f("_FlipNormal"),
            outline_cull: m.scalar("_OutlineCull", 1.),
            group: draw,
            color,
            tint,
            alpha: if blend || tested {
                f("_Cutoff").max(0.001)
            } else {
                0.001
            },
            outline,
            blend,
        };
        if self.stills.evictions == prior {
            self.toons.insert(key, style.clone());
        }
        Ok(style)
    }
}
