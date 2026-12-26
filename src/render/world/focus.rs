// SPDX-License-Identifier: MPL-2.0
//! A focused shot needs the camera's linear view distance, including the
//! foremost visible layer at each pixel. Ordinary cameras and the editor
//! perspective skip the extra geometry and filter passes entirely.
use super::*;
use crate::gpu::attachment;
use wgpu::util::DeviceExt;

#[derive(Clone)]
pub(super) struct Buffers {
    distance: TextureView,
    depth: TextureView,
}

impl Buffers {
    fn new(gpu: &Gpu, size: [u32; 2]) -> Self {
        let distance = gpu.device.create_texture(&TextureDescriptor {
            label: Some("Focus distance (metres)"),
            size: Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::R32Float,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        Self {
            distance: distance.create_view(&Default::default()),
            depth: attachment_tex(gpu, size, DEPTH, 1).create_view(&Default::default()),
        }
    }
}

pub(super) fn settings(row: &Layer, t: i32, lens: &Lens, height: u32) -> Option<[f32; 4]> {
    let strength = row.f("defocus", t, 0.);
    if strength * height as f32 / 1080. < 0.35 {
        return None;
    }
    let focus = row.f("focusDistance", t, 0.);
    let distance = if focus > 0. {
        focus
    } else {
        lens.eye.distance(lens.target)
    };
    Some([strength, distance, row.f("focusRange", t, 0.).max(0.), 0.])
}

impl Renderer {
    pub(super) fn focused(
        &mut self,
        f: &mut Frame,
        instances: &[Instance],
        vp: Mat4,
        source: &Texture,
        settings: [f32; 4],
    ) -> Result<Texture> {
        let size = [source.width(), source.height()];
        let attachments = self.attachments.as_mut().context("Camera targets missing")?;
        let buffers = attachments
            .focus
            .get_or_insert_with(|| Buffers::new(&self.gpu, size));
        let mut rest = instances;
        let mut first = true;
        // Clear visibility for each forced render layer, preserving the
        // previous layer's distance where the new one draws no geometry.
        loop {
            let n = rest
                .first()
                .map_or(0, |head| rest.partition_point(|v| v.order == head.order));
            let (batch, next) = rest.split_at(n);
            let clear = first.then_some(Color {
                r: 2000.,
                g: 0.,
                b: 0.,
                a: 1.,
            });
            let mut pass = f.cmd.begin_render_pass(&RenderPassDescriptor {
                label: Some("Camera linear depth"),
                color_attachments: &[attachment(&buffers.distance, clear)],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &buffers.depth,
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.),
                        store: StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.distance);
            for item in batch {
                let shape = Coverage {
                    mvp: (vp * Mat4::from_cols_array(&item.mat.matrix)).to_cols_array(),
                    flags: [0., item.mat.tint[3], item.mat.finish[1].abs(), 0.],
                };
                let group = self.draws.bind(
                    &self.gpu,
                    draws::Kind::Distance,
                    &shape,
                    &item.surface,
                    &self.sampler,
                );
                pass.set_bind_group(0, &group, &[]);
                pass.set_vertex_buffer(0, item.verts.slice(..));
                pass.set_index_buffer(item.part.indices.slice(..), IndexFormat::Uint32);
                pass.draw_indexed(0..item.part.count, 0, 0..1);
                f.triangles += u64::from(item.part.count / 3);
            }
            drop(pass);
            if next.is_empty() {
                break;
            }
            first = false;
            rest = next;
        }
        let device = &self.gpu.device;
        let args = device.create_buffer_init(&util::BufferInitDescriptor {
            label: Some("Focus parameters"),
            contents: bytemuck::cast_slice(&settings),
            usage: BufferUsages::UNIFORM,
        });
        let view = source.create_view(&Default::default());
        let group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("Depth of field"),
            layout: &self.defocus.get_bind_group_layout(0),
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: BindingResource::TextureView(&view),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::TextureView(&buffers.distance),
                },
                BindGroupEntry {
                    binding: 2,
                    resource: BindingResource::Sampler(&self.sampler),
                },
                BindGroupEntry {
                    binding: 3,
                    resource: args.as_entire_binding(),
                },
            ],
        });
        let target = self.gpu.target(size[0], size[1]);
        let dest = target.create_view(&Default::default());
        let mut pass = f.cmd.begin_render_pass(&RenderPassDescriptor {
            label: Some("Lens defocus"),
            color_attachments: &[attachment(&dest, Some(Color::TRANSPARENT))],
            ..Default::default()
        });
        pass.set_pipeline(&self.defocus);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
        drop(pass);
        f.triangles += 1;
        Ok(target)
    }
}
