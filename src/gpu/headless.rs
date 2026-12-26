// SPDX-License-Identifier: MPL-2.0
//! A single native device for concurrent offscreen jobs. Creating several
//! devices at startup can race in the Vulkan stack. The desktop uses the
//! window's device instead, with its surface-aware submission callback.
use super::Gpu;
use anyhow::Result;
use parking_lot::Mutex;
use std::sync::{
    Arc, OnceLock,
    atomic::{AtomicBool, Ordering},
};
use wgpu::{
    Backends, DeviceDescriptor, Instance, InstanceDescriptor, PowerPreference, RequestAdapterOptions,
};

struct Shared {
    gpu: Gpu,
    lost: Arc<AtomicBool>,
}

pub(super) fn acquire() -> Result<Gpu> {
    // Hold the lock only for acquisition. A failed first request can be
    // retried. The loss callback must never wait for this lock.
    static DEVICE: Mutex<Option<Shared>> = Mutex::new(None);
    let mut entry = DEVICE.lock();
    if let Some(shared) = entry.as_ref().filter(|s| !s.lost.load(Ordering::Acquire)) {
        return Ok(shared.gpu.clone());
    }
    let shared = connect()?;
    let gpu = shared.gpu.clone();
    *entry = Some(shared);
    Ok(gpu)
}

fn connect() -> Result<Shared> {
    static INSTANCE: OnceLock<Instance> = OnceLock::new();
    let instance = INSTANCE.get_or_init(|| {
        let mut desc = InstanceDescriptor::new_without_display_handle();
        desc.backends = Backends::from_env().unwrap_or(Backends::PRIMARY);
        #[cfg(windows)]
        super::configure_windows(&mut desc);
        Instance::new(desc)
    });
    let adapter = pollster::block_on(instance.request_adapter(&RequestAdapterOptions {
        power_preference: PowerPreference::HighPerformance,
        ..Default::default()
    }))?;
    let (device, queue) = pollster::block_on(adapter.request_device(&DeviceDescriptor::default()))?;
    let lost = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&lost);
    device.set_device_lost_callback(move |_, _| flag.store(true, Ordering::Release));
    let info = adapter.get_info();
    let name = format!("{} ({:?})", info.name, info.backend);
    let gpu = Gpu::shared(device, queue, name, |q, cmd| q.submit([cmd]));
    Ok(Shared { gpu, lost })
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::{anyhow, ensure};

    fn draw(value: u8) -> Result<wgpu::Device> {
        let gpu = Gpu::headless()?;
        let texture = gpu.target(1, 1);
        let pixel = [value, 12, 34, 255];
        gpu.queue.write_texture(
            texture.as_image_copy(),
            &pixel,
            wgpu::TexelCopyBufferLayout::default(),
            texture.size(),
        );
        ensure!(gpu.pixels(&texture)?.as_raw().as_slice() == pixel);
        Ok(gpu.device)
    }

    #[test]
    #[ignore = "Requires a hardware adapter"]
    fn concurrent_jobs_share_a_device_and_keep_separate_images() -> Result<()> {
        std::thread::scope(|scope| {
            let jobs = [10, 20, 30, 40].map(|value| scope.spawn(move || draw(value)));
            let owner = Gpu::headless()?;
            for job in jobs {
                let device = job.join().map_err(|_| anyhow!("Render worker stopped"))??;
                ensure!(device == owner.device);
            }
            Ok(())
        })
    }
}
