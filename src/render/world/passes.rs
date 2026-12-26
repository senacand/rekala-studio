// SPDX-License-Identifier: MPL-2.0
//! Draw sorted depth groups. Each group clears depth, while the first group
//! alone clears the picture and optional mask. Overlays preserve both outputs.
use super::camera::{Inputs, Insert};
use super::*;

struct Target<'a> {
    output: &'a TextureView,
    samples: Option<&'a TextureView>,
}
impl Target<'_> {
    fn begin<'a>(
        &self,
        cmd: &'a mut CommandEncoder,
        label: &str,
        clear: Option<Color>,
        depth: Option<&TextureView>,
    ) -> RenderPass<'a> {
        cmd.begin_render_pass(&RenderPassDescriptor {
            label: Some(label),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: self.samples.unwrap_or(self.output),
                resolve_target: self.samples.map(|_| self.output),
                depth_slice: None,
                ops: Operations {
                    load: clear.map_or(LoadOp::Load, LoadOp::Clear),
                    store: StoreOp::Store,
                },
            })],
            depth_stencil_attachment: depth.map(|view| RenderPassDepthStencilAttachment {
                view,
                depth_ops: Some(Operations {
                    load: LoadOp::Clear(1.),
                    store: StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        })
    }
}

impl Renderer {
    pub(super) fn draw_layers(&mut self, f: &mut Frame, world: &World, inputs: &Inputs) -> Result<Texture> {
        let Inputs {
            size: [width, height],
            need_mask,
            selection,
            ..
        } = *inputs;
        let result = self.gpu.target(width, height);
        let dest = result.create_view(&Default::default());
        let subject = need_mask.then(|| self.gpu.target(width, height));
        let attachments::Attachments {
            multi,
            depth,
            coverage: mask_multi,
            ..
        } = self.attachments(inputs.size, need_mask);

        let color = Target {
            output: &dest,
            samples: multi.as_ref(),
        };
        let coverage = subject.as_ref().map(|mask| mask.create_view(&Default::default()));
        let mut rest = world.instances.as_slice();
        let mut first = true;
        let mut layers = world
            .instances
            .iter()
            .map(|v| v.order)
            .chain(inputs.inserts.keys().copied())
            .collect::<std::collections::BTreeSet<_>>();
        if layers.is_empty() {
            layers.insert(0);
        }
        let final_level = layers.last().copied();
        for level in layers {
            let n = rest.partition_point(|v| v.order == level);
            let (batch, next) = rest.split_at(n);

            let mut pass = color.begin(
                &mut f.cmd,
                "3D render layer",
                first.then_some(inputs.bg),
                Some(&depth),
            );
            if first && let Some(draw) = &inputs.sky {
                pass.set_pipeline(&draw.program.pipe);
                if let Some(g) = &draw.group {
                    pass.set_bind_group(0, g, &[]);
                }
                pass.draw(0..draw.program.count, 0..1);
            }
            if first && let Some(group) = &inputs.grid {
                pass.set_pipeline(&self.edit_grid);
                pass.set_bind_group(0, group, &[]);
                pass.draw(0..644, 0..1);
            }
            let context = Drawing {
                camera: &inputs.scene,
                lighting: &self.lighting,
            };
            context.draw(&mut pass, batch, &mut f.triangles);
            if let Some(bg) = &inputs.sheet
                && Some(level) == final_level
            {
                pass.set_pipeline(&self.canvas_plane);
                pass.set_bind_group(0, bg, &[]);
                pass.draw(0..6, 0..1);
            }
            drop(pass);

            if let Some(output) = &coverage {
                let mask = Target {
                    output,
                    samples: mask_multi.as_ref(),
                };
                let label = if selection {
                    "Selected geometry"
                } else {
                    "Visible FX subjects"
                };
                let mut pass = mask.begin(
                    &mut f.cmd,
                    label,
                    first.then_some(Color::TRANSPARENT),
                    Some(&depth),
                );
                self.draw_mask(&mut pass, batch, inputs, &mut f.triangles);
            }
            if let Some(art) = inputs.inserts.get(&level) {
                self.draw_artwork(&color, f, art)?;
            }
            first = false;
            rest = next;
        }

        if selection && let Some(mask) = coverage.as_ref() {
            self.draw_outline(f, &dest, mask);
        }
        f.subject = if selection { None } else { subject };
        Ok(result)
    }
    fn draw_mask(
        &mut self,
        mask: &mut RenderPass<'_>,
        batch: &[Instance],
        inputs: &Inputs,
        triangles: &mut u64,
    ) {
        let Inputs { selection, vp, .. } = *inputs;
        mask.set_pipeline(&self.mask);
        for item in batch {
            if selection && item.mat.finish[3] <= 0. {
                continue;
            }
            let shape = Coverage {
                mvp: (vp * Mat4::from_cols_array(&item.mat.matrix)).to_cols_array(),
                flags: [
                    f32::from(selection || item.subject),
                    item.mat.tint[3],
                    item.mat.finish[1].abs(),
                    0.,
                ],
            };
            let values = self
                .draws
                .bind(&self.gpu, draws::Kind::Mask, &shape, &item.surface, &self.sampler);
            mask.set_bind_group(0, &values, &[]);
            mask.set_vertex_buffer(0, item.verts.slice(..));
            mask.set_index_buffer(item.part.indices.slice(..), IndexFormat::Uint32);
            mask.draw_indexed(0..item.part.count, 0, 0..1);
            *triangles += u64::from(item.part.count / 3);
        }
    }
    fn draw_artwork(&self, color: &Target<'_>, f: &mut Frame, art: &[Insert]) -> Result<()> {
        let mut pass = color.begin(&mut f.cmd, "In-camera artwork", None, None);
        for item in art {
            pass.set_pipeline(self.inserts.get(item.mode).context("Blend unavailable")?);
            pass.set_bind_group(0, &item.group, &[]);
            pass.set_vertex_buffer(0, item.vertices.slice(..));
            pass.draw(0..item.count, 0..1);
            f.triangles += u64::from(item.count / 3);
        }
        Ok(())
    }
    fn draw_outline(&self, f: &mut Frame, dest: &TextureView, mask: &TextureView) {
        let uniform = self.gpu.device.create_bind_group(&BindGroupDescriptor {
            label: Some("Isolated selection"),
            layout: &self.selection.get_bind_group_layout(0),
            entries: &[BindGroupEntry {
                binding: 0,
                resource: BindingResource::TextureView(mask),
            }],
        });

        let mut pass = Target {
            output: dest,
            samples: None,
        }
        .begin(&mut f.cmd, "Selection outline", None, None);
        pass.set_pipeline(&self.selection);
        pass.set_bind_group(0, &uniform, &[]);
        pass.draw(0..3, 0..1);
    }
}

struct Drawing<'a> {
    camera: &'a BindGroup,
    lighting: &'a LightingPipelines,
}
impl Drawing<'_> {
    fn draw(&self, pass: &mut RenderPass<'_>, batch: &[Instance], triangles: &mut u64) {
        let context = self;
        for item in batch {
            pass.set_vertex_buffer(0, item.verts.slice(..));
            pass.set_index_buffer(item.part.indices.slice(..), IndexFormat::Uint32);
            if let (Some(draw), Some(surface)) = (&item.draw, &item.custom) {
                pass.set_pipeline(&draw.program.pipe);
                if let Some(g) = &draw.group {
                    pass.set_bind_group(0, g, &[]);
                }
                pass.set_vertex_buffer(1, surface.extra.slice(..));
                pass.draw_indexed(0..item.part.count, 0, 0..1);
                *triangles += u64::from(item.part.count / 3);
                continue;
            }
            pass.set_pipeline(context.lighting.get(item.pass));
            pass.set_bind_group(0, context.camera, &[]);
            pass.set_bind_group(1, &item.group, &[]);
            if let Some(outline) = &item.outline {
                pass.set_bind_group(2, outline, &[]);
                pass.draw_indexed(0..item.part.count, 0, 0..1);
                *triangles += u64::from(item.part.count / 3);
            }
            pass.set_bind_group(2, &item.style, &[]);
            pass.draw_indexed(0..item.part.count, 0, 0..1);
            *triangles += u64::from(item.part.count / 3);
        }
    }
}
