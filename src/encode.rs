// SPDX-License-Identifier: MPL-2.0
//! GPU conversion and bounded staging for the FFmpeg encoder.
use crate::gpu::Gpu;
use anyhow::{Result, ensure};
use std::{collections::VecDeque, io::Write, sync::mpsc, time::Duration};
use wgpu::*;
struct Pending {
    data: Buffer,
    done: mpsc::Receiver<Result<(), BufferAsyncError>>,
    index: SubmissionIndex,
}
pub struct Pack {
    pipe: ComputePipeline,
    packed: Buffer,
    stride: usize,
    width: u32,
    height: u32,
    pending: VecDeque<Pending>,
    free: Vec<Buffer>,
}
impl Pack {
    pub fn new(gpu: &Gpu, [width, height]: [u32; 2]) -> Result<Self> {
        ensure!(
            (2..=8192).contains(&width) && (2..=8192).contains(&height) && width % 2 == 0 && height % 2 == 0,
            "H.264 needs even dimensions, up to 8192 × 8192"
        );
        let stride = width.next_multiple_of(4) as usize;
        let size = stride as u64 * height as u64 * 3 / 2;
        ensure!(
            size <= gpu.device.limits().max_storage_buffer_binding_size,
            "GPU storage buffer is too small for this resolution"
        );
        let pipe =
            crate::gpu::compute_pipeline(&gpu.device, "NV12 color conversion", include_str!("encode.wgsl"))?;
        let packed = gpu.device.create_buffer(&BufferDescriptor {
            label: Some("NV12 tiles"),
            size,
            usage: BufferUsages::STORAGE | BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let free = (0..3)
            .map(|_| {
                gpu.device.create_buffer(&BufferDescriptor {
                    label: Some("Encoder staging"),
                    size,
                    usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                })
            })
            .collect();
        Ok(Self {
            pipe,
            packed,
            stride,
            width,
            height,
            pending: VecDeque::new(),
            free,
        })
    }
    pub fn feed(&mut self, gpu: &Gpu, frame: &Texture, writer: &mut impl Write) -> Result<()> {
        ensure!(
            frame.width() == self.width && frame.height() == self.height,
            "Frame size unexpectedly changed"
        );
        if self.free.is_empty() {
            self.write_one(gpu, writer)?
        }
        let Some(data) = self.free.pop() else {
            anyhow::bail!("No free encoding slot")
        };
        let view = frame.create_view(&Default::default());
        let group = gpu.device.create_bind_group(&BindGroupDescriptor {
            label: Some("Frame packing"),
            layout: &self.pipe.get_bind_group_layout(0),
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: BindingResource::TextureView(&view),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: self.packed.as_entire_binding(),
                },
            ],
        });
        let mut cmd = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = cmd.begin_compute_pass(&ComputePassDescriptor::default());
            pass.set_pipeline(&self.pipe);
            pass.set_bind_group(0, &group, &[]);
            pass.dispatch_workgroups(self.width.div_ceil(32), self.height.div_ceil(16), 1);
        }
        cmd.copy_buffer_to_buffer(&self.packed, 0, &data, 0, self.packed.size());
        let index = gpu.submit(cmd.finish());
        let (tx, done) = mpsc::channel();
        data.slice(..).map_async(MapMode::Read, move |res| {
            let _ = tx.send(res);
        });
        self.pending.push_back(Pending { data, done, index });
        Ok(())
    }
    fn write_one(&mut self, gpu: &Gpu, writer: &mut impl Write) -> Result<()> {
        let Some(next) = self.pending.pop_front() else {
            return Ok(());
        };
        gpu.device.poll(PollType::Wait {
            submission_index: Some(next.index),
            timeout: Some(Duration::from_secs(45)),
        })?;
        next.done.recv_timeout(Duration::from_secs(10))??;
        {
            let bytes = next.data.slice(..).get_mapped_range()?;
            if self.stride == self.width as usize {
                writer.write_all(&bytes)?
            } else {
                for row in bytes.chunks_exact(self.stride) {
                    writer.write_all(&row[..self.width as usize])?
                }
            }
        }
        next.data.unmap();
        self.free.push(next.data);
        Ok(())
    }
    pub fn flush(&mut self, gpu: &Gpu, writer: &mut impl Write) -> Result<()> {
        while !self.pending.is_empty() {
            self.write_one(gpu, writer)?;
        }
        writer.flush()?;
        Ok(())
    }
}
