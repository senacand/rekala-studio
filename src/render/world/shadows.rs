// SPDX-License-Identifier: MPL-2.0
//! Reuse a depth atlas across views. All nested draws are encoded before
//! their parent fills the same texture, so one atlas suffices per renderer.
use super::*;
pub(super) const LIMIT: usize = 4;
const PIXELS: u32 = 2048;

#[derive(Clone, Copy, Zeroable, Pod)]
#[repr(C)]
pub(super) struct Projection {
    matrix: [f32; 16],
    settings: [f32; 4],
}

impl Projection {
    /// Rekala Look expresses light space as a centred cube, with Y pointing
    /// up. Only the depth axis differs from wgpu's clip space here.
    pub(super) fn parameters(&self) -> ([f32; 16], [f32; 4]) {
        let ndc = Mat4::from_cols(Vec4::X, Vec4::Y, Vec4::Z * 2., Vec4::W - Vec4::Z);
        (
            (ndc * Mat4::from_cols_array(&self.matrix)).to_cols_array(),
            self.settings,
        )
    }
    pub(super) fn new(row: &Layer, t: i32, world: Mat4, lamp: &Light, index: usize) -> Option<Self> {
        let strength = row.f("shadowStrength", t, 0.).clamp(0., 1.);
        if row.kind != "directional" || strength <= 0. {
            return None;
        }
        let sun = Vec4::from(lamp.origin).truncate().try_normalize()?;
        let center = world.transform_point3(row.xyz(t));
        let scale = world.x_axis.truncate().length().max(0.00001);
        let size = 2. / (row.f("shadowSize", t, 12.).max(0.00001) * scale);
        let depth = 1. / (row.f("shadowDepth", t, 32.).max(0.00001) * scale);
        let up = if sun.y.abs() < 0.999999 { Vec3::Y } else { Vec3::X };
        let x = up.cross(sun).try_normalize()?;
        let y = sun.cross(x);
        let axis = |v: Vec3| v.extend(-v.dot(center));
        // WGPU clip depth runs from 0 to 1, unlike Unity's logical -1 to 1.
        let transform = Mat4::from_cols(
            axis(x * size),
            axis(y * size),
            axis(-sun * depth) + Vec4::W * 0.5,
            Vec4::W,
        )
        .transpose();
        let blur = row.f("shadowBlur", t, 1.) / (PIXELS as f32);
        Some(Self {
            matrix: transform.to_cols_array(),
            settings: [index as f32, strength, blur, row.f("shadowBias", t, 0.00038)],
        })
    }
}
// Texture identity and exact GPU inputs are compared, not just the camera
// or document revision. Skinning and dynamic screens produce new buffers or
// textures. Changes to light strength, blur and bias need no depth redraw.
#[derive(PartialEq)]
struct Caster {
    verts: Buffer,
    indices: Buffer,
    texture: Texture,
    matrix: [f32; 16],
    alpha: f32,
    cut: f32,
}
#[derive(Default)]
pub(in crate::render) struct Atlas {
    submitted: bool,
    transforms: Vec<[f32; 16]>,
    casters: Vec<Caster>,
}
impl Atlas {
    pub(in crate::render) fn begin(&mut self) {
        if !self.submitted {
            self.transforms.clear();
            self.casters.clear();
        }
        self.submitted = false;
    }
    pub(in crate::render) fn submitted(&mut self) {
        self.submitted = true;
    }
    fn reusable(&mut self, projections: &[Projection], items: &[Instance]) -> bool {
        let transforms = projections.iter().map(|p| p.matrix);
        let casters = items.iter().filter(|i| i.cast).map(|i| Caster {
            verts: i.verts.clone(),
            indices: i.part.indices.clone(),
            texture: i.surface.clone(),
            matrix: i.mat.matrix,
            alpha: i.mat.tint[3],
            cut: i.mat.finish[1].abs(),
        });
        if projections.is_empty() {
            self.transforms.clear();
            self.casters.clear();
            return false;
        }
        if transforms.clone().eq(self.transforms.iter().copied())
            && casters.clone().zip(&self.casters).all(|(x, y)| x == *y)
            && self.casters.len() == casters.clone().count()
        {
            return true;
        }
        self.transforms.clear();
        self.transforms.extend(transforms);
        self.casters.clear();
        self.casters.extend(casters);
        false
    }
}
impl Renderer {
    /// A Look takes up to four separate depth images, while the native
    /// renderer samples an array. Views share the same texture and passes.
    pub(super) fn shadow_views(&self, count: usize) -> Vec<TextureView> {
        let Some(maps) = self.maps.as_ref() else {
            return Vec::new();
        };
        (0..count.clamp(1, LIMIT))
            .map(|i| {
                maps.create_view(&TextureViewDescriptor {
                    label: Some("Light depth for Rekala Look"),
                    dimension: Some(TextureViewDimension::D2),
                    base_array_layer: i as u32,
                    array_layer_count: Some(1),
                    ..Default::default()
                })
            })
            .collect()
    }
    pub(super) fn shadow_maps(
        &mut self,
        frame: &mut Frame,
        projections: &[Projection],
        items: &[Instance],
    ) -> TextureView {
        let count = projections.len().clamp(1, LIMIT) as u32;
        let side = if projections.is_empty() { 1 } else { PIXELS };
        if self
            .maps
            .as_ref()
            .is_some_and(|m| m.width() != side || m.depth_or_array_layers() < count)
        {
            self.maps = None;
        }
        let maps = self.maps.get_or_insert_with(|| {
            self.gpu.device.create_texture(&TextureDescriptor {
                label: Some("Directional shadows"),
                size: Extent3d {
                    width: side,
                    height: side,
                    depth_or_array_layers: count,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: DEPTH,
                usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
        });
        let view = maps.create_view(&TextureViewDescriptor {
            dimension: Some(TextureViewDimension::D2Array),
            ..Default::default()
        });
        if self.atlas.reusable(projections, items) {
            self.loads.shadow_hits += 1;
            return view;
        }
        self.loads.shadow_passes += projections.len() as u64;
        for (i, projection) in projections.iter().enumerate() {
            let dest = maps.create_view(&TextureViewDescriptor {
                dimension: Some(TextureViewDimension::D2),
                base_array_layer: i as u32,
                array_layer_count: Some(1),
                ..Default::default()
            });
            let matrix = Mat4::from_cols_array(&projection.matrix);
            let mut pass = frame.cmd.begin_render_pass(&RenderPassDescriptor {
                label: Some("Shadow casters"),
                color_attachments: &[],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &dest,
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.),
                        store: StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.shadow);
            for item in items.iter().filter(|item| item.cast) {
                let info = Coverage {
                    mvp: (matrix * Mat4::from_cols_array(&item.mat.matrix)).to_cols_array(),
                    flags: [1., item.mat.tint[3], item.mat.finish[1].abs(), 0.],
                };
                let group = self.draws.bind(
                    &self.gpu,
                    draws::Kind::Shadow,
                    &info,
                    &item.surface,
                    &self.sampler,
                );
                pass.set_bind_group(0, &group, &[]);
                pass.set_vertex_buffer(0, item.verts.slice(..));
                pass.set_index_buffer(item.part.indices.slice(..), IndexFormat::Uint32);
                pass.draw_indexed(0..item.part.count, 0, 0..1);
                frame.triangles += u64::from(item.part.count / 3);
            }
        }
        view
    }
}
