// SPDX-License-Identifier: MPL-2.0
//! 3D renderer. Each camera collects one local world, binds its lighting and
//! materials, then draws sorted groups. The editor lens also returns mesh picks.
pub(super) mod attachments;
mod camera;
mod focus;
mod gather;
mod passes;
mod shading;
pub(super) mod shadows;
use super::{Frame, Renderer, SurfaceImage, View, draws, looks, pipeline::*};
use crate::{
    geometry::*,
    gpu::{DISPLAY, Gpu},
    model::*,
};
use anyhow::{Context, Result, ensure};
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3, Vec4};
use shadows::Projection;
use std::{collections::HashMap, sync::Arc};
use wgpu::*;

#[derive(Clone)]
pub struct Pick {
    pub id: String,
    pub mesh: Arc<Mesh>,
    pub transform: Mat4,
    pose: Option<Arc<crate::skeleton::Pose>>,
    pub joints: Option<Arc<[crate::skeleton::Joint]>>,
}
impl Pick {
    pub fn distance(&self, origin: Vec3, dir: Vec3) -> Option<f32> {
        if let (Some(skin), Some(pose)) = (&self.mesh.skin, &self.pose) {
            return skin
                .pick_mesh(&self.mesh, pose)
                .ok()?
                .hit(self.transform, origin, dir);
        }
        self.mesh.hit(self.transform, origin, dir)
    }
}
pub(super) struct Part {
    mesh: Arc<Mesh>,
    rig: Arc<crate::skeleton::Rig>,
    skin: Option<super::deform::Deform>,
    verts: Buffer,
    extra: Option<Buffer>,
    indices: Buffer,
    count: u32,
    opaque_vertices: bool,
    tex: Option<SurfaceImage>,
}
impl Part {
    fn upload(
        gpu: &Gpu,
        part: Mesh,
        texture: Option<SurfaceImage>,
        rig: Arc<crate::skeleton::Rig>,
    ) -> Result<Self> {
        let skin = part
            .skin
            .as_ref()
            .map(|s| super::deform::Deform::upload(gpu, s))
            .transpose()?;
        let extra = part
            .auxiliary
            .as_ref()
            .map(|data| buf(gpu, bytemuck::cast_slice(data), BufferUsages::VERTEX));
        Ok(Self {
            rig,
            skin,
            extra,
            verts: buf(gpu, bytemuck::cast_slice(&part.vertices), BufferUsages::VERTEX),
            indices: buf(gpu, bytemuck::cast_slice(&part.indices), BufferUsages::INDEX),
            count: u32::try_from(part.indices.len())?,
            opaque_vertices: part.vertices.iter().all(|v| v.color[3] == 1.),
            mesh: Arc::new(part),
            tex: texture,
        })
    }
}
#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Light {
    origin: [f32; 4],
    color: [f32; 4],
    aim: [f32; 4],
    cone: [f32; 4],
}
impl Light {
    fn from(l: &Layer, t: i32, parent: Mat4) -> Self {
        let dir = parent
            .transform_vector3(rotation(l, t) * Vec3::Z)
            .normalize_or_zero();
        let point = l.kind != "directional";
        let spot = point && l.f("beam", t, if l.kind == "spot" { 1. } else { 0. }) >= 0.5;
        let angle = l.f("coneAngle", t, 50.).to_radians() * 0.5;
        let rgb = Vec3::from(l.rgb(t));
        Self {
            origin: if point {
                parent
                    .transform_point3(l.xyz(t))
                    .extend(l.f("radius", t, 5.) * parent.x_axis.truncate().length())
            } else {
                (-dir).extend(0.)
            }
            .into(),
            color: rgb.extend(l.f("intensity", t, 1.)).into(),
            aim: dir.extend(f32::from(spot)).into(),
            cone: [
                angle.cos(),
                (angle * (1. - l.f("coneSoft", t, 0.28))).cos(),
                0.,
                0.,
            ],
        }
    }
}
#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Stage {
    vp: [f32; 16],
    eye: [f32; 4],
    lighting: [f32; 4],
    lights: [Light; 32],
    shadows: [Projection; shadows::LIMIT],
}
#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Material {
    matrix: [f32; 16],
    normal: [f32; 16],
    tint: [f32; 4],
    finish: [f32; 4],
    paint: [f32; 4],
    params: [f32; 4],
    extra: [f32; 4],
    faces: [f32; 4],
}
struct Surface {
    slot: Option<Arc<super::surfaces::Prepared>>,
    program: Arc<looks::Program>,
    transform: Mat4,
    tint: Vec4,
    row: Arc<Layer>,
    tick: i32,
    extra: Buffer,
    image: Option<Texture>,
}
#[repr(C)]
#[derive(Clone, Copy, Zeroable, Pod)]
struct Coverage {
    mvp: [f32; 16],
    flags: [f32; 4],
}
struct Instance {
    pass: SurfacePass,
    cast: bool,
    mat: Material,
    surface: Texture,
    subject: bool,
    custom: Option<Surface>,
    draw: Option<looks::Draw>,
    style: BindGroup,
    outline: Option<BindGroup>,
    verts: Buffer,
    part: Arc<Part>,
    group: BindGroup,
    order: i32,
}
struct World {
    forward: Vec3,
    shadows: Vec<Projection>,
    lights: Vec<Light>,
    instances: Vec<Instance>,
    visited: u32,
    picks: Vec<Pick>,
}

impl Renderer {
    fn parts(&mut self, key: &str, file: Option<&std::path::Path>) -> Result<Arc<[Arc<Part>]>> {
        if let Some(value) = self.models.get(key) {
            return Ok(value.clone());
        }
        let model = if let Some(path) = file {
            Geometry::load(path)?
        } else if key.starts_with("pack_") {
            crate::packs::shapes::build(key)?
        } else {
            Geometry::primitive(key)?
        };
        let result = self.upload_parts(model)?;
        if let Some(file) = file {
            self.loads.models += 1;
            self.loads.asset_bytes = self
                .loads
                .asset_bytes
                .saturating_add(file.metadata().map_or(0, |v| v.len()));
            if file.extension().is_some_and(|x| x.eq_ignore_ascii_case("fbx")) {
                self.loads.conversions += 1;
            }
        }
        let mut distinct = std::collections::HashSet::new();
        let mut compressed = std::collections::HashSet::new();
        let bytes = result
            .iter()
            .map(|part| {
                let image = part
                    .mesh
                    .image
                    .filter(|id| distinct.insert(*id))
                    .and(part.tex.as_ref());
                let stored = part.mesh.original.as_ref().map_or(0, |v| {
                    v.maps
                        .iter()
                        .filter(|(k, _)| compressed.insert(**k))
                        .map(|(_, data)| data.len() as u64)
                        .sum::<u64>()
                });
                stored
                    + part.verts.size()
                    + part.indices.size()
                    + part.extra.as_ref().map_or(0, Buffer::size)
                    + part.skin.as_ref().map_or(0, super::deform::Deform::bytes)
                    + image.map_or(0, |im| super::resident::texture_bytes(&im.texture))
            })
            .sum();
        self.models.insert(key.into(), result.clone(), bytes);
        Ok(result)
    }
    pub(super) fn upload_parts(&mut self, model: Geometry) -> Result<Arc<[Arc<Part>]>> {
        let mut images = HashMap::new();
        self.loads.embedded += model.images.len() as u64;
        let mut referenced = std::collections::HashSet::new();
        for (i, im) in model.images {
            let image = SurfaceImage {
                texture: self.upload_filtered(&im)?,
                opaque: im.pixels().all(|px| px[3] == 255),
            };
            images.insert(i, image);
        }
        let mut parts = Vec::with_capacity(model.parts.len());
        for part in model.parts {
            let tex = part.image.and_then(|k| {
                if !referenced.insert(k) {
                    self.loads.texture_reuses += 1;
                }
                images.get(&k).cloned()
            });
            parts.push(Arc::new(Part::upload(&self.gpu, part, tex, model.rig.clone())?));
        }
        Ok(parts.into())
    }

    pub(super) fn camera(
        &mut self,
        f: &mut Frame,
        view: &View<'_>,
        camera: Option<&Layer>,
        lens: Lens,
    ) -> Result<Texture> {
        let mut world = self.gather(f, view, lens)?;
        let selection = world.prepare_order(camera.is_none() && view.lens.is_some());
        let inputs = self.camera_inputs(f, view, camera, lens, &mut world, selection)?;
        let result = self.draw_layers(f, &world, &inputs)?;
        if view.lens.is_some() {
            f.picks.extend(world.picks);
        }
        if let Some(settings) = camera.and_then(|row| focus::settings(row, view.tick, &lens, view.size[1])) {
            return self.focused(f, &world.instances, inputs.vp, &result, settings);
        }
        Ok(result)
    }
}

impl World {
    fn prepare_order(&mut self, editor: bool) -> bool {
        // Layer offsets affect final compositing. The free editor lens always
        // shows the physical relationship of meshes, including occlusion.

        if editor {
            for item in &mut self.instances {
                item.order = 0;
            }
        }
        let selection = editor && self.instances.iter().any(|item| item.mat.finish[3] > 0.);
        // Each explicit render layer has an independent depth buffer.
        // Draw opaque objects first. Blend transparent surfaces back to
        // front and retain source order for equal-depth elements.

        self.instances
            .sort_by(|a, b| draw_order((a.order, a.pass.sort_depth()), (b.order, b.pass.sort_depth())));
        selection
    }
}

fn draw_order(a: (i32, Option<f32>), b: (i32, Option<f32>)) -> std::cmp::Ordering {
    a.0.cmp(&b.0).then_with(|| match (a.1, b.1) {
        (None, None) => std::cmp::Ordering::Equal,
        (None, Some(_)) => std::cmp::Ordering::Less,
        (Some(_), None) => std::cmp::Ordering::Greater,
        (Some(x), Some(y)) => y.total_cmp(&x),
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn explicit_order_then_opaque_then_back_to_front_with_stable_ties() {
        let mut draws = [
            ((1, None), "foreground"),
            ((0, Some(3.)), "near"),
            ((0, Some(5.)), "far"),
            ((0, None), "wall"),
            ((0, Some(5.)), "tie"),
            ((-1, Some(2.)), "background"),
        ];
        draws.sort_by(|a, b| super::draw_order(a.0, b.0));
        assert_eq!(
            draws.map(|d| d.1),
            ["background", "wall", "far", "tie", "near", "foreground"]
        );
    }
}
