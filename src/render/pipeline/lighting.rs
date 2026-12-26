// SPDX-License-Identifier: MPL-2.0
//! Three pipelines share the same resource layout. Opaque geometry replaces
//! each covered sample. Cutouts retain depth writes and fractional edges.
//! Translucent surfaces blend back to front without writing depth.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::render) enum SurfacePass {
    Opaque,
    Cutout,
    Translucent(f32),
}

impl SurfacePass {
    /// Signed camera depth keeps off-axis planes in order as the camera pans.
    pub(in crate::render) fn sort_depth(self) -> Option<f32> {
        match self {
            Self::Opaque | Self::Cutout => None,
            Self::Translucent(depth) => Some(depth),
        }
    }
}

pub(in crate::render) struct LightingPipelines {
    pub(in crate::render) opaque: RenderPipeline,
    cutout: RenderPipeline,
    translucent: RenderPipeline,
}

impl LightingPipelines {
    pub(in crate::render) fn get(&self, pass: SurfacePass) -> &RenderPipeline {
        match pass {
            SurfacePass::Opaque => &self.opaque,
            SurfacePass::Cutout => &self.cutout,
            SurfacePass::Translucent(_) => &self.translucent,
        }
    }

    pub(in crate::render) fn new(device: &Device, samples: u32) -> Result<Self> {
        let entry = |binding, visibility, ty| BindGroupLayoutEntry {
            binding,
            visibility,
            ty,
            count: None,
        };
        let uniform = entry(
            0,
            ShaderStages::VERTEX_FRAGMENT,
            BindingType::Buffer {
                ty: BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
        );
        let texture = |binding, visibility| {
            entry(
                binding,
                visibility,
                BindingType::Texture {
                    sample_type: TextureSampleType::Float { filterable: true },
                    view_dimension: TextureViewDimension::D2,
                    multisampled: false,
                },
            )
        };
        let group = |label, entries: &[BindGroupLayoutEntry]| {
            device.create_bind_group_layout(&BindGroupLayoutDescriptor {
                label: Some(label),
                entries,
            })
        };
        let camera = group(
            "Camera, lights and shadows",
            &[
                uniform,
                entry(
                    1,
                    ShaderStages::FRAGMENT,
                    BindingType::Texture {
                        sample_type: TextureSampleType::Depth,
                        view_dimension: TextureViewDimension::D2Array,
                        multisampled: false,
                    },
                ),
            ],
        );
        let object = group(
            "World material",
            &[
                uniform,
                texture(1, ShaderStages::FRAGMENT),
                entry(
                    2,
                    ShaderStages::VERTEX_FRAGMENT,
                    BindingType::Sampler(SamplerBindingType::Filtering),
                ),
            ],
        );
        // The vertex shader samples the outline width mask in slot 7.
        let mut slots = vec![uniform];
        for n in 1..=10 {
            slots.push(texture(
                n,
                if n == 7 {
                    ShaderStages::VERTEX_FRAGMENT
                } else {
                    ShaderStages::FRAGMENT
                },
            ));
        }
        let toon = group("Toon material", &slots);
        let layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("World lighting"),
            bind_group_layouts: &[Some(&camera), Some(&object), Some(&toon)],
            immediate_size: 0,
        });
        let create = |name, write_depth, blend| {
            shader_pipeline(
                device,
                name,
                concat!(include_str!("../world.wgsl"), "\n", include_str!("../toon.wgsl")),
                None,
                PassType::Lighting(&layout, write_depth),
                samples,
                blend,
            )
        };
        let blend = Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING);
        Ok(Self {
            opaque: create("3D lighting · opaque", true, None)?,
            cutout: create("3D lighting · cutout", true, blend)?,
            translucent: create("3D lighting · translucent", false, blend)?,
        })
    }
}
