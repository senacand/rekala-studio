// SPDX-License-Identifier: MPL-2.0
//! Portable Rekala Look ABI 1. WGSL modules always pass through the safe wgpu API.
//! The same table is used for custom materials, environments, 2D art and FX.
use super::art;
use super::{Frame, Renderer, View, pipeline::*};
use crate::{gpu::attachment, material::header, model::*};
use anyhow::{Context, Result, bail, ensure};
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3, Vec4};
use serde_json::Value;
use std::{collections::BTreeSet, sync::Arc};
use wgpu::*;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct State {
    pub size: [f32; 4],
    pub clock: [f32; 4],
    pub eye: [f32; 4],
    pub tint: [f32; 4],
    pub lens: [f32; 16],
    pub unproject: [f32; 16],
    pub world: [f32; 16],
    pub layer: [f32; 16],
    pub inverse: [f32; 16],
    pub span: [f32; 4],
    pub lights: [[f32; 4]; 32],
    pub colors: [[f32; 4]; 32],
    inputs: [[f32; 4]; 32],
    context: [[f32; 4]; 32],
    pub shadow_projection: [[f32; 16]; 4],
    pub controls: [[f32; 4]; 4],
    pub flags: [f32; 4],
    pub aims: [[f32; 4]; 32],
    pub cones: [[f32; 4]; 32],
}
impl State {
    pub fn new(v: &View<'_>) -> Self {
        let id = Mat4::IDENTITY.to_cols_array();
        Self {
            size: [v.size[0] as f32, v.size[1] as f32, v.aspect(), 0.],
            clock: [v.tick as f32, v.tick as f32 / 60., 0., 0.],
            tint: [1.; 4],
            layer: id,
            inverse: id,
            lens: id,
            unproject: id,
            world: id,
            ..Self::zeroed()
        }
    }
    pub fn view(&mut self, eye: Vec3, ambient: f32, vp: Mat4) {
        self.eye = eye.extend(ambient).into();
        self.lens = vp.to_cols_array();
        let v = Mat4::from_cols(Vec4::X, Vec4::Y, Vec4::Z * 2., Vec4::W - Vec4::Z);
        self.unproject = (v * vp).inverse().to_cols_array();
    }
    pub fn placement(&mut self, r: &Layer, t: i32, quad: Option<&art::Quad>) {
        let basis = super::art::Quad::placement(r, t);
        self.layer = basis.to_cols_array();
        let inv = basis.inverse();
        if inv.is_finite() {
            self.inverse = inv.to_cols_array();
        }
        self.span = art::Quad::layer_size(r, t, quad);
    }
}
pub(super) struct Program {
    pub pipe: RenderPipeline,
    pub count: u32,
    bindings: BTreeSet<u32>,
    maps: Vec<Texture>,
    pub surface: Option<crate::surface::Schema>,
    inputs: Vec<(String, f32)>,
    context: Vec<(String, f32)>,
    pub kind: String,
    pub mipmaps: bool,
    pub blend: bool,
    pub straight_image: bool,
}
pub(super) struct Draw {
    pub program: Arc<Program>,
    pub group: Option<BindGroup>,
}
#[derive(Default)]
pub(super) struct Inputs<'a> {
    pub quad: Option<&'a art::Quad>,
    pub source: Option<&'a Texture>,
    pub subject: Option<&'a Texture>,
    pub camera: Option<&'a Texture>,
    pub surface: Option<&'a Texture>,
    pub slot: Option<&'a super::surfaces::Prepared>,
    pub shadows: Option<&'a [TextureView]>,
}
impl Program {
    pub fn input_count(&self) -> usize {
        self.inputs.len()
    }
    pub fn needs(&self, slot: u32) -> bool {
        self.bindings.contains(&slot)
    }
    pub fn bind(
        self: &Arc<Self>,
        render: &Renderer,
        mut state: State,
        node: &Layer,
        t: i32,
        sky: Option<&Layer>,
        inputs: Inputs<'_>,
    ) -> Result<Draw> {
        if let Some(slot) = inputs.slot {
            state.flags[1] = slot.uv1 as f32;
        }
        if let Some(slot) = inputs.slot.filter(|b| !b.values.is_empty()) {
            for (item, num) in state.inputs.iter_mut().flatten().zip(&slot.values) {
                *item = *num;
            }
        } else {
            for (item, (key, default)) in state.inputs.iter_mut().flatten().zip(&self.inputs) {
                *item = node.f(key, t, *default);
            }
        }
        for (item, (key, default)) in state.context.iter_mut().flatten().zip(&self.context) {
            *item = sky.map_or(*default, |r| r.f(key, t, *default));
        }
        if self.bindings.is_empty() {
            return Ok(Draw {
                program: self.clone(),
                group: None,
            });
        }
        let params = uniform(&render.gpu, &state);
        let image = |slot: u32| match slot {
            1 => inputs.source,
            3 => inputs.subject.or(inputs.source),
            4 => inputs.camera.or(inputs.source),
            5 => inputs.surface,
            11..=18 => inputs
                .slot
                .map_or(&self.maps, |v| &v.textures)
                .get((slot - 11) as usize),
            _ => None,
        };
        let views = self
            .bindings
            .iter()
            .map(|&slot| {
                if (7..=10).contains(&slot) {
                    let depth = inputs
                        .shadows
                        .context("Shadow maps are available on surfaces and environments")?;
                    // The shader branches on clock.w. Unused slots still need a
                    // compatible view for pipeline validation.
                    return depth
                        .get((slot - 7) as usize)
                        .or_else(|| depth.first())
                        .cloned()
                        .context("No light atlas was created")
                        .map(Some);
                }
                Ok((slot != 0 && slot != 2).then(|| {
                    image(slot)
                        .unwrap_or(&render.white)
                        .create_view(&Default::default())
                }))
            })
            .collect::<Result<Vec<_>>>()?;
        let entries = views
            .iter()
            .zip(self.bindings.iter().copied())
            .map(|(v, binding)| {
                Ok(BindGroupEntry {
                    binding,
                    resource: match binding {
                        0 => params.as_entire_binding(),
                        2 => BindingResource::Sampler(&render.sampler),
                        _ => BindingResource::TextureView(v.as_ref().context("Missing material texture")?),
                    },
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let device = &render.gpu.device;
        let group = crate::gpu::checked(device, "Rekala Look controls", || {
            device.create_bind_group(&BindGroupDescriptor {
                label: Some("Rekala Look controls"),
                layout: &self.pipe.get_bind_group_layout(0),
                entries: &entries,
            })
        })?;
        Ok(Draw {
            program: self.clone(),
            group: Some(group),
        })
    }
}
fn properties(meta: &Value, field: &str, prefix: &str) -> Result<Vec<(String, f32)>> {
    let mut list = vec![];
    let props = arr(meta, "parameters");
    for value in arr(meta, field) {
        let id = value.as_str().context("Expected a parameter name")?;
        ensure!(
            !id.is_empty() && id.len() < 192 && list.len() < 128,
            "Invalid Rekala Look parameters"
        );
        let default = props
            .iter()
            .find(|p| s(p, "id") == id)
            .map_or(0., |p| n(p, "default", 0.) as f32);
        list.push((format!("{prefix}{id}"), default))
    }
    Ok(list)
}
impl Renderer {
    pub(super) fn program(&mut self, v: &View<'_>, asset_id: &str) -> Result<Arc<Program>> {
        if let Some(p) = self.programs.get(asset_id) {
            return Ok(p.clone());
        }
        let pack =
            self.lib.entry("packs", asset_id).cloned().or_else(|| {
                crate::surface::builtin_name(asset_id).map(|name| serde_json::json!({"name":name}))
            });
        let asset = pack
            .as_ref()
            .or_else(|| v.project.asset(asset_id))
            .context("Missing Rekala Look asset")?;
        let mut meta = match asset_id {
            id if crate::surface::builtin_source(id).is_some() => crate::material::portable::manifest(
                crate::surface::builtin_source(id).context("Unknown Surface")?,
            )?,
            "pack_cloudCover" => {
                serde_json::from_str(include_str!("../../shaders/generated/pack_cloudCover.json"))?
            }
            "pack_daybreak" => {
                serde_json::from_str(include_str!("../../shaders/generated/pack_daybreak.json"))?
            }
            _ => header(&resolve(v.root, s(asset, "path"))?)?,
        };
        if int(&meta, "portable", 0) != 1 {
            let digest = s(asset, "hash");
            ensure!(
                digest.len() == 64 && digest.bytes().all(|x| x.is_ascii_hexdigit()),
                "Reimport this material to update its cache key"
            );
            let f=crate::material::legacy::compiled(v.root,digest)
                .context("Rekala Look source missing. Restore Source/Materials and use File > Rebuild Rekala Looks, or import a portable .rekalalook.")?;
            meta = header(&f)?;
        }
        ensure!(int(&meta, "portable", 0) == 1, "Unsupported material version");
        let kind = s(&meta, "kind");
        let mesh = kind == "surface";
        let ty = match kind {
            "world" => PassType::Sky,
            "2d" | "effect" | "transition" => PassType::Canvas,
            "surface" => PassType::Mesh(meta.get("depthWrite").and_then(Value::as_bool).unwrap_or(true)),
            _ => bail!("Unknown Rekala Look type {kind}"),
        };
        let mut slots = BTreeSet::new();
        let translated = crate::material::legacy::shadow_samplers(s(&meta, "fs"));
        let fs = translated.as_ref();
        let vs = s(&meta, "vs");
        let vert = if vs.is_empty() {
            include_str!("fx.wgsl")
        } else {
            vs
        };
        crate::material::portable::resources(fs, "fs_main", &mut slots)?;
        crate::material::portable::resources(vert, "vs_main", &mut slots)?;
        ensure!(
            slots.is_empty() || slots.contains(&0),
            "Custom shaders must use the Rekala Look uniform"
        );
        let samples = if ty == PassType::Canvas { 1 } else { self.msaa };
        let blend = b(&meta, "blend");
        let pipe = shader_pipeline(
            &self.gpu.device,
            s(asset, "name"),
            fs,
            Some(vert),
            ty,
            samples,
            blend.then_some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
        )?;
        let mut maps = vec![];
        for entry in arr(&meta, "maps") {
            ensure!(maps.len() < 8, "Too many shader textures");
            let key = entry.as_str().context("Expected a texture name")?;
            let material = self.materials.read(v.root, s(asset, "path"))?;
            let path = material
                .materials
                .first()
                .and_then(|m| m.texture(key))
                .unwrap_or(key);
            maps.push(self.map_texture(v.root, path)?);
        }
        let program = Arc::new(Program {
            surface: meta
                .get("surfaceInputs")
                .filter(|x| !x.is_null())
                .map(crate::surface::Schema::parse)
                .transpose()?,
            pipe,
            bindings: slots,
            kind: kind.into(),
            maps,
            blend,
            straight_image: kind == "2d" && b(&meta, "straightImage"),
            inputs: properties(
                &meta,
                "inputs",
                if mesh || kind == "world" {
                    "material_"
                } else {
                    "param_"
                },
            )?,
            context: properties(&meta, "context", "material_")?,
            count: int(&meta, "triangles", 1).clamp(1, 256_000) as u32 * 3,
            mipmaps: b(&meta, "mipmaps"),
        });
        self.programs.insert(asset_id.into(), program.clone());
        Ok(program)
    }
    pub(super) fn look_image(
        &mut self,
        f: &mut Frame,
        v: &View<'_>,
        node: &Layer,
        owner: &str,
        sources: Inputs<'_>,
    ) -> Result<Texture> {
        self.look_image_at(f, v, node, owner, sources, None)
    }
    pub(super) fn look_image_at(
        &mut self,
        f: &mut Frame,
        v: &View<'_>,
        node: &Layer,
        owner: &str,
        sources: Inputs<'_>,
        progress: Option<f32>,
    ) -> Result<Texture> {
        if v.project
            .asset(&node.asset)
            .is_some_and(crate::extensions::scripted)
        {
            let mut textures = Vec::new();
            if let Some(t) = sources.source {
                textures.push(t);
            }
            if progress.is_some() {
                textures.push(sources.camera.context("Missing transition input")?);
            }
            return self.callback_image(f, v, node, progress, &textures);
        }
        let program = self.program(v, &node.asset)?;
        ensure!(
            matches!(program.kind.as_str(), "2d" | "effect" | "transition"),
            "This material needs a mesh or world"
        );
        let mut state = State::new(v);
        if let Some(t) = progress {
            state.clock[2] = t;
        }
        if let Some(parent) = v.source.layer(owner) {
            state.placement(parent, v.tick, sources.quad);
        }
        let pyramid = if program.mipmaps && program.needs(1) {
            sources.source.map(|x| self.pyramid(f, x))
        } else {
            None
        };
        let draw = program.bind(
            self,
            state,
            node,
            v.tick,
            None,
            Inputs {
                source: pyramid.as_ref().or(sources.source),
                ..sources
            },
        )?;
        let result = self.gpu.target(v.size[0], v.size[1]);
        let dest = result.create_view(&Default::default());
        let mut pass = f.cmd.begin_render_pass(&RenderPassDescriptor {
            label: Some("Custom Rekala Look"),
            color_attachments: &[attachment(&dest, Some(Color::TRANSPARENT))],
            ..Default::default()
        });
        pass.set_pipeline(&program.pipe);
        if let Some(g) = &draw.group {
            pass.set_bind_group(0, g, &[]);
        }
        pass.draw(0..program.count, 0..1);
        drop(pass);
        f.triangles += u64::from(program.count / 3);
        Ok(result)
    }
}
