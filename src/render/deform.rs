// SPDX-License-Identifier: MPL-2.0
use super::pipeline::buf;
use crate::{
    geometry::Vertex,
    gpu::Gpu,
    skeleton::{Pose, Skin},
};
use anyhow::{Result, ensure};
use wgpu::*;
pub(super) struct Deform {
    vertices: Buffer,
    deltas: Buffer,
}
pub(super) fn pipeline(d: &Device) -> Result<ComputePipeline> {
    crate::gpu::compute_pipeline(d, "Skin and blend shapes", include_str!("deform.wgsl"))
}
impl Deform {
    pub(super) fn bytes(&self) -> u64 {
        self.vertices.size() + self.deltas.size()
    }
    pub(super) fn upload(g: &Gpu, skin: &Skin) -> Result<Self> {
        let limit = g.device.limits().max_storage_buffer_binding_size as usize;
        let raw = bytemuck::cast_slice(&skin.vertices);
        let morphs = bytemuck::cast_slice(&skin.deltas);
        ensure!(
            raw.len() <= limit && morphs.len() <= limit,
            "Animated mesh is larger than a storage buffer on this GPU"
        );
        Ok(Self {
            vertices: buf(g, raw, BufferUsages::STORAGE),
            deltas: buf(g, morphs, BufferUsages::STORAGE),
        })
    }
    pub(super) fn apply(
        &self,
        g: &Gpu,
        cmd: &mut CommandEncoder,
        pipe: &ComputePipeline,
        skin: &Skin,
        pose: &Pose,
    ) -> Result<Buffer> {
        let bones = skin.palette(pose)?;
        let mut rows = Vec::with_capacity(1 + bones.len() * 4 + pose.weights.len());
        rows.push([(1 + bones.len() * 4) as f32; 4]);
        for m in bones {
            rows.extend(m.to_cols_array_2d());
        }
        rows.extend(pose.weights.iter().map(|&w| [w; 4]));
        let params = buf(g, bytemuck::cast_slice(&rows), BufferUsages::STORAGE);
        let out = g.device.create_buffer(&BufferDescriptor {
            label: Some("Deformed geometry"),
            size: (skin.vertices.len() * std::mem::size_of::<Vertex>()) as u64,
            usage: BufferUsages::STORAGE | BufferUsages::VERTEX | BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let group = g.device.create_bind_group(&BindGroupDescriptor {
            label: Some("Pose"),
            layout: &pipe.get_bind_group_layout(0),
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: self.vertices.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: self.deltas.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 2,
                    resource: params.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 3,
                    resource: out.as_entire_binding(),
                },
            ],
        });
        let mut pass = cmd.begin_compute_pass(&ComputePassDescriptor::default());
        pass.set_pipeline(pipe);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(u32::try_from(skin.vertices.len())?.div_ceil(128), 1, 1);
        Ok(out)
    }
}
