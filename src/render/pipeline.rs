// SPDX-License-Identifier: MPL-2.0
use crate::{
    geometry::Vertex,
    gpu::{DISPLAY, Gpu},
};
use anyhow::{Result, ensure};
use bytemuck::Pod;
use wgpu::{util::DeviceExt, *};

mod lighting;
pub(super) use lighting::{LightingPipelines, SurfacePass};

pub(crate) const DEPTH: TextureFormat = TextureFormat::Depth32Float;

pub fn pipeline(
    d: &Device,
    code: &str,
    name: &str,
    world: bool,
    samples: u32,
    blend: Option<BlendState>,
) -> Result<RenderPipeline> {
    stages(d, name, code, None, world, samples, blend)
}
pub fn stages(
    d: &Device,
    name: &str,
    code: &str,
    vs: Option<&str>,
    world: bool,
    samples: u32,
    blend: Option<BlendState>,
) -> Result<RenderPipeline> {
    shader_pipeline(
        d,
        name,
        code,
        vs,
        if world { PassType::World } else { PassType::Canvas },
        samples,
        blend,
    )
}
#[derive(Clone, Copy, PartialEq)]
pub enum PassType<'a> {
    Lighting(&'a PipelineLayout, bool),
    Depth,
    Distance,
    Canvas,
    // Signed displacement and confidence, without display quantization.
    Field,
    Artwork,
    World,
    Sky,
    Grid,
    Mesh(bool),
}
impl PassType<'_> {
    pub(super) fn target_format(self) -> TextureFormat {
        match self {
            Self::Distance => TextureFormat::R32Float,
            Self::Field => TextureFormat::Rgba16Float,
            _ => DISPLAY,
        }
    }
}
pub fn shader_pipeline(
    d: &Device,
    name: &str,
    code: &str,
    vs: Option<&str>,
    kind: PassType<'_>,
    samples: u32,
    blend: Option<BlendState>,
) -> Result<RenderPipeline> {
    crate::gpu::checked(d, name, || {
        let module = crate::gpu::shader(d, code);
        let vertex_module = vs.map(|program| crate::gpu::shader(d, program));
        let attrs = vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Float32x2,3=>Float32x4];
        let extra = vertex_attr_array![4=>Float32x4];
        let layout = [
            Some(VertexBufferLayout {
                array_stride: std::mem::size_of::<Vertex>() as u64,
                step_mode: VertexStepMode::Vertex,
                attributes: &attrs,
            }),
            Some(VertexBufferLayout {
                array_stride: 16,
                step_mode: VertexStepMode::Vertex,
                attributes: &extra,
            }),
        ];
        let coord = vertex_attr_array![0=>Float32x4];
        let sheet = [Some(VertexBufferLayout {
            array_stride: 16,
            step_mode: VertexStepMode::Vertex,
            attributes: &coord,
        })];
        let streams = match kind {
            PassType::Mesh(_) => 2,
            PassType::Depth | PassType::Distance | PassType::World | PassType::Lighting(..) => 1,
            _ => 0,
        };
        let colors = [Some(ColorTargetState {
            format: kind.target_format(),
            blend,
            write_mask: ColorWrites::ALL,
        })];
        d.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some(name),
            layout: if let PassType::Lighting(layout, _) = kind {
                Some(layout)
            } else {
                None
            },
            vertex: VertexState {
                module: vertex_module.as_ref().unwrap_or(&module),
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: if kind == PassType::Artwork {
                    &sheet
                } else {
                    &layout[..streams]
                },
            },
            fragment: Some(FragmentState {
                module: &module,
                entry_point: Some(match kind {
                    PassType::Depth => "fs_shadow",
                    PassType::Distance => "fs_distance",
                    _ => "fs_main",
                }),
                compilation_options: Default::default(),
                targets: if kind == PassType::Depth { &[] } else { &colors },
            }),
            primitive: PrimitiveState {
                cull_mode: None,
                topology: if kind == PassType::Grid {
                    PrimitiveTopology::LineList
                } else {
                    PrimitiveTopology::TriangleList
                },
                ..Default::default()
            },
            depth_stencil: (!matches!(kind, PassType::Canvas | PassType::Field | PassType::Artwork))
                .then_some(DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: Some(matches!(
                        kind,
                        PassType::Depth
                            | PassType::Distance
                            | PassType::World
                            | PassType::Lighting(_, true)
                            | PassType::Mesh(true)
                    )),
                    depth_compare: Some(CompareFunction::LessEqual),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
            multisample: MultisampleState {
                count: samples,
                ..Default::default()
            },
            multiview_mask: None,
            cache: None,
        })
    })
}
pub fn buf(gpu: &Gpu, bytes: &[u8], usage: BufferUsages) -> Buffer {
    gpu.device.create_buffer_init(&util::BufferInitDescriptor {
        label: Some("Stage data"),
        contents: bytes,
        usage,
    })
}
pub fn uniform<T: Pod>(gpu: &Gpu, value: &T) -> Buffer {
    buf(gpu, bytemuck::bytes_of(value), BufferUsages::UNIFORM)
}
pub fn bind(
    gpu: &Gpu,
    layout: &BindGroupLayout,
    uniform: &Buffer,
    texture: &Texture,
    sampler: &Sampler,
) -> BindGroup {
    let view = texture.create_view(&Default::default());
    gpu.device.create_bind_group(&BindGroupDescriptor {
        label: Some("Material"),
        layout,
        entries: &[
            BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            },
            BindGroupEntry {
                binding: 1,
                resource: BindingResource::TextureView(&view),
            },
            BindGroupEntry {
                binding: 2,
                resource: BindingResource::Sampler(sampler),
            },
        ],
    })
}
pub fn attachment_tex(gpu: &Gpu, size: [u32; 2], fmt: TextureFormat, samples: u32) -> Texture {
    gpu.device.create_texture(&TextureDescriptor {
        label: Some("Multisample attachment"),
        size: Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: samples,
        dimension: TextureDimension::D2,
        format: fmt,
        usage: TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    })
}
pub fn upload(gpu: &Gpu, w: u32, h: u32, data: &[u8]) -> Result<Texture> {
    upload_rgba(gpu, w, h, data, false)
}
pub(super) fn upload_rgba(gpu: &Gpu, w: u32, h: u32, data: &[u8], mipmapped: bool) -> Result<Texture> {
    ensure!(
        w > 0
            && h > 0
            && w.max(h) <= gpu.device.limits().max_texture_dimension_2d
            && data.len() == w as usize * h as usize * 4,
        "Invalid image dimensions"
    );
    let levels = if mipmapped { w.max(h).ilog2() + 1 } else { 1 };
    let tex = gpu.color_texture(w, h, levels);
    gpu.queue.write_texture(
        tex.as_image_copy(),
        data,
        TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(w * 4),
            rows_per_image: Some(h),
        },
        tex.size(),
    );
    Ok(tex)
}
pub fn color(rgba: [f32; 4]) -> Color {
    let [r, g, b, a] = rgba;
    Color {
        r: (r * a) as f64,
        g: (g * a) as f64,
        b: (b * a) as f64,
        a: a as f64,
    }
}
