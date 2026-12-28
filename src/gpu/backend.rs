// SPDX-License-Identifier: MPL-2.0
//! Shared adapter policy for the editor window and offscreen rendering.
//! Let wgpu map its primary backends to this build's target and features.
//! Surface creation and queue synchronization stay with the window owner.
use anyhow::{Result, ensure};
use wgpu::{Backends, Instance, InstanceDescriptor, PowerPreference};

pub struct NativeOptions {
    pub instance: InstanceDescriptor,
    pub power_preference: PowerPreference,
}

impl NativeOptions {
    /// The window attaches its display handle after this step. Offscreen
    /// callers use the same settings without creating a window.
    pub fn from_env() -> Result<Self> {
        let mut instance = InstanceDescriptor::new_without_display_handle();
        instance.backends = Backends::PRIMARY;
        let mut instance = instance.with_env();
        instance.backends = select(Instance::enabled_backend_features(), instance.backends)?;
        #[cfg(windows)]
        if instance.backends.contains(Backends::DX12) {
            super::compiler::configure_windows(&mut instance);
        }
        Ok(Self {
            instance,
            power_preference: PowerPreference::from_env().unwrap_or(PowerPreference::HighPerformance),
        })
    }
}

// These flags describe compiled support. Only wgpu can establish whether
// a driver is installed and an adapter can present to a particular surface.
fn select(compiled: Backends, requested: Backends) -> Result<Backends> {
    let selected = compiled & requested;
    ensure!(
        !selected.is_empty(),
        "No matching graphics backend. This build includes {compiled:?}. Check WGPU_BACKEND or unset it for automatic selection."
    );
    Ok(selected)
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::ensure;

    #[test]
    fn primary_selection_tracks_the_target_build() -> Result<()> {
        let windows = Backends::DX12 | Backends::VULKAN;
        for native in [windows, Backends::VULKAN, Backends::METAL] {
            ensure!(select(native | Backends::GL, Backends::PRIMARY)? == native);
        }
        Ok(())
    }

    #[test]
    fn overrides_respect_compiled_support() -> Result<()> {
        let windows = Backends::DX12 | Backends::VULKAN;
        ensure!(select(windows, Backends::VULKAN)? == Backends::VULKAN);
        ensure!(select(windows, Backends::DX12)? == Backends::DX12);
        ensure!(select(Backends::METAL, Backends::VULKAN | Backends::METAL)? == Backends::METAL);
        ensure!(select(Backends::VULKAN, Backends::DX12).is_err());
        ensure!(select(windows, Backends::empty()).is_err());
        Ok(())
    }
}
