// SPDX-License-Identifier: MPL-2.0
//! Per-frame target color measurement. The effect reads one texel in the
//! same command encoder. No CPU/GPU roundtrip or mutable tracking history.
use super::*;

pub(super) fn pipeline(d: &Device) -> Result<ComputePipeline> {
    crate::gpu::compute_pipeline(d, "Color centroid", include_str!("follow.wgsl"))
}

impl Renderer {
    pub(super) fn measure(&self, f: &mut Frame, source: &Texture, row: &Layer, t: i32) -> Texture {
        let d = &self.gpu.device;
        let result = d.create_texture(&TextureDescriptor {
            label: Some("Color centroid"),
            size: Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba16Float,
            usage: TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let read = |name: &str, default| row.f(name, t, default);
        let info = uniform(
            &self.gpu,
            &[
                read("param_trackX", 0.),
                read("param_trackY", 0.),
                read("param_trackRange", 1.),
                source.width() as f32 / source.height().max(1) as f32,
                read("param_trackR", 0.92),
                read("param_trackG", 0.22),
                read("param_trackB", 0.24),
                read("param_tolerance", 0.31).max(0.00001),
            ],
        );
        let src = source.create_view(&Default::default());
        let dest = result.create_view(&Default::default());
        let resources = d.create_bind_group(&BindGroupDescriptor {
            label: Some("Color target"),
            layout: &self.follow.get_bind_group_layout(0),
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: info.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::TextureView(&src),
                },
                BindGroupEntry {
                    binding: 2,
                    resource: BindingResource::Sampler(&self.sampler),
                },
                BindGroupEntry {
                    binding: 3,
                    resource: BindingResource::TextureView(&dest),
                },
            ],
        });
        let mut pass = f.cmd.begin_compute_pass(&ComputePassDescriptor {
            label: Some("Locate color"),
            ..Default::default()
        });
        pass.set_pipeline(&self.follow);
        pass.set_bind_group(0, &resources, &[]);
        pass.dispatch_workgroups(1, 1, 1);
        result
    }
}
