// SPDX-License-Identifier: MPL-2.0
//! All views render on the same device. Readback is explicit and used for delivery and tests only.
mod backend;
#[cfg(windows)]
mod compiler;
mod headless;
mod loops;
mod program;
use anyhow::{Context, Result};
pub use backend::NativeOptions;
pub(crate) use program::{checked, compute_pipeline, shader};
use wgpu::*;
pub const DISPLAY: TextureFormat = TextureFormat::Rgba8Unorm;
#[derive(Clone)]
pub struct Gpu {
    pub device: Device,
    pub queue: Queue,
    pub name: String,
    submit_command: fn(&Queue, CommandBuffer) -> SubmissionIndex,
}
impl Gpu {
    /// The application owns the window and any synchronization needed while
    /// configuring it. A shared display device and a headless device submit
    /// differently, but the passes and workers do not need to know which.
    pub fn shared(
        device: Device,
        queue: Queue,
        name: String,
        submit_command: fn(&Queue, CommandBuffer) -> SubmissionIndex,
    ) -> Self {
        Self {
            device,
            queue,
            name,
            submit_command,
        }
    }
    pub fn submit(&self, command: CommandBuffer) -> SubmissionIndex {
        (self.submit_command)(&self.queue, command)
    }
    /// Offscreen jobs in the same process use one device and queue. Keep
    /// targets and renderer state local to a job. Do not destroy the device.
    pub fn headless() -> Result<Self> {
        headless::acquire()
    }
    pub fn target(&self, width: u32, height: u32) -> Texture {
        self.color_texture(width, height, 1)
    }
    pub(crate) fn color_texture(&self, width: u32, height: u32, mip_level_count: u32) -> Texture {
        self.pass_texture(width, height, mip_level_count, DISPLAY)
    }
    pub(crate) fn pass_texture(
        &self,
        width: u32,
        height: u32,
        mip_level_count: u32,
        format: TextureFormat,
    ) -> Texture {
        self.device.create_texture(&TextureDescriptor {
            label: Some("Rekala Studio color"),
            size: Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format,
            usage: TextureUsages::TEXTURE_BINDING
                | TextureUsages::RENDER_ATTACHMENT
                | TextureUsages::COPY_SRC
                | TextureUsages::COPY_DST,
            view_formats: &[],
        })
    }
    pub fn pixels(&self, tex: &Texture) -> Result<image::RgbaImage> {
        let (w, h) = (tex.width(), tex.height());
        let pitch = (w * 4).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
        let buf = self.device.create_buffer(&BufferDescriptor {
            label: Some("Export readback"),
            size: pitch as u64 * h as u64,
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut cmd = self.device.create_command_encoder(&Default::default());
        cmd.copy_texture_to_buffer(
            tex.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &buf,
                layout: TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(pitch),
                    rows_per_image: Some(h),
                },
            },
            tex.size(),
        );
        self.submit(cmd.finish());
        let (tx, rx) = std::sync::mpsc::channel();
        buf.slice(..).map_async(MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        self.device.poll(PollType::wait_indefinitely())?;
        rx.recv_timeout(std::time::Duration::from_secs(10))??;
        let mut raw = Vec::with_capacity(w as usize * h as usize * 4);
        {
            let data = buf.slice(..).get_mapped_range()?;
            for row in data.chunks_exact(pitch as usize) {
                raw.extend_from_slice(&row[..w as usize * 4]);
            }
        }
        buf.unmap();
        image::RgbaImage::from_raw(w, h, raw).context("Readback size mismatch")
    }
}
pub fn attachment(view: &TextureView, clear: Option<Color>) -> Option<RenderPassColorAttachment<'_>> {
    Some(RenderPassColorAttachment {
        view,
        resolve_target: None,
        depth_slice: None,
        ops: Operations {
            load: clear.map_or(LoadOp::Load, LoadOp::Clear),
            store: StoreOp::Store,
        },
    })
}
