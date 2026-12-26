// SPDX-License-Identifier: MPL-2.0
//! Bitmap titles are a GPU batch. The atlas stays on the device and the CPU
//! only lays out glyphs. Color, glow and the text box use the shared paint pass.
use super::super::{Frame, Renderer, View, art::Letters, attachment, pipeline, resident};
use super::{Fonts, Key};
use crate::{gpu::Gpu, model::Layer};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use wgpu::{util::DeviceExt, *};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Instance {
    pub center: [f32; 4],
    pub axes: [f32; 4],
    pub uv: [f32; 4],
    pub ink: [f32; 4],
}

#[derive(Clone, Copy)]
pub(super) struct Controls {
    pub arc: f32,
    pub reveal: f32,
    pub soft: f32,
    pub highlight: f32,
    pub single: bool,
}
impl Controls {
    fn at(row: &Layer, tick: i32) -> Self {
        let val = |id: &str, start: f32| row.f(id, tick, start);
        Self {
            arc: val("arc", 0.),
            reveal: val("letters", 1.),
            soft: val("softness", 0.),
            highlight: val("highlight", 0.),
            single: val("currentOnly", 0.) > 0.5,
        }
    }
    fn tag(self, size: [u32; 2]) -> [u32; 7] {
        [
            self.arc.to_bits(),
            self.reveal.to_bits(),
            self.soft.to_bits(),
            self.highlight.to_bits(),
            u32::from(self.single),
            size[0],
            size[1],
        ]
    }
}

pub(super) struct Batch {
    pub entries: Vec<Instance>,
    pub nominal: [f32; 2],
    pub drawn: [f32; 2],
    pub em: f32,
    pub lines: f32,
    pub units: f32,
    pub printed: bool,
}
impl Batch {
    fn size(&self, view: &View<'_>, row: &Layer, tick: i32) -> [u32; 2] {
        let val = |k: &str, v: f32| row.f(k, tick, v);
        let fixed = val("fontSize", 0.);
        let scale = (if fixed > 0. {
            fixed / (540. * self.em)
        } else {
            val("height", 0.26) / self.nominal[1]
        })
        .min(val("width", 1.65) / self.nominal[0]);
        let density = (view.size[1] as f32 * 0.8 * val("scale", 1.) / (1. + 0.3 * val("z", 0.)).max(0.02))
            .clamp(300., 8192.);
        let bucket = |value: f32, cap: f32| {
            ((value * scale * density).clamp(128., cap).ceil() as u32).next_power_of_two()
        };
        [bucket(self.drawn[0], 2048.), bucket(self.drawn[1], 1024.)]
    }
}

pub(in crate::render) fn make(gpu: &Gpu) -> Result<RenderPipeline> {
    let combine = BlendComponent {
        src_factor: BlendFactor::One,
        dst_factor: BlendFactor::One,
        operation: BlendOperation::Max,
    };
    pipeline::pipeline(
        &gpu.device,
        include_str!("glyphs.wgsl"),
        "Bitmap glyphs",
        false,
        1,
        Some(BlendState {
            color: combine,
            alpha: combine,
        }),
    )
}

impl Renderer {
    pub(in crate::render) fn bitmap_title(
        &mut self,
        f: &mut Frame,
        view: &View<'_>,
        row: &Layer,
        tick: i32,
        key: Key,
    ) -> Result<Letters> {
        let controls = Controls::at(row, tick);
        let font = self
            .fonts
            .get_or_insert_with(Fonts::new)
            .bitmap(&key, view.root)?;
        let batch = font.layout(&key, controls)?;
        let size = batch.size(view, row, tick);
        let id = format!("glyphs:{}", key.path);
        let lookup = (key, controls.tag(size));
        if let Some(ready) = self.text.get(&lookup) {
            return Ok(ready.clone());
        }
        let map = if let Some(image) = self.stills.get(&id) {
            image.clone()
        } else {
            let data = font.page();
            let tex = pipeline::upload(&self.gpu, data.width(), data.height(), data.as_raw())?;
            self.cache_texture(id, &tex);
            tex
        };
        let out = self.gpu.target(size[0], size[1]);
        let view = out.create_view(&Default::default());
        let atlas = map.create_view(&Default::default());
        {
            let mut commands = f.cmd.begin_render_pass(&RenderPassDescriptor {
                label: Some("Bitmap type"),
                color_attachments: &[attachment(&view, Some(Color::TRANSPARENT))],
                ..Default::default()
            });
            if !batch.entries.is_empty() {
                let buf = self.gpu.device.create_buffer_init(&util::BufferInitDescriptor {
                    label: Some("Letter positions"),
                    contents: bytemuck::cast_slice(&batch.entries),
                    usage: BufferUsages::STORAGE,
                });
                let resources = self.gpu.device.create_bind_group(&BindGroupDescriptor {
                    label: Some("Bitmap font page"),
                    layout: &self.glyphs.get_bind_group_layout(0),
                    entries: &[
                        BindGroupEntry {
                            binding: 0,
                            resource: BindingResource::TextureView(&atlas),
                        },
                        BindGroupEntry {
                            binding: 1,
                            resource: BindingResource::Sampler(&self.sampler),
                        },
                        BindGroupEntry {
                            binding: 2,
                            resource: buf.as_entire_binding(),
                        },
                    ],
                });
                commands.set_pipeline(&self.glyphs);
                commands.set_bind_group(0, &resources, &[]);
                commands.draw(0..6, 0..u32::try_from(batch.entries.len())?);
            }
        }
        let value = Letters {
            texture: self.pyramid(f, &out),
            bounds: Some(batch.nominal),
            drawn: batch.drawn,
            lines: batch.lines,
            em: batch.em,
            units: batch.units,
            printed: batch.printed,
        };
        self.text
            .insert(lookup, value.clone(), resident::texture_bytes(&value.texture));
        Ok(value)
    }
}
