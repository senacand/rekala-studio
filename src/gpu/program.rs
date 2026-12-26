// SPDX-License-Identifier: MPL-2.0
//! Keep shader setup failures on the caller's Result path. The user can fix
//! a Look or choose another encoder without losing the current project.
use anyhow::{Result, bail};
use wgpu::{
    ComputePipeline, ComputePipelineDescriptor, Device, ErrorFilter, ShaderModule, ShaderModuleDescriptor,
    ShaderSource,
};

/// wgpu scopes are thread-local stacks. Pop every filter in reverse order
/// even when compilation failed, so the next operation starts cleanly.
pub(crate) fn checked<T>(device: &Device, name: &str, make: impl FnOnce() -> T) -> Result<T> {
    let memory = device.push_error_scope(ErrorFilter::OutOfMemory);
    let backend = device.push_error_scope(ErrorFilter::Internal);
    let validation = device.push_error_scope(ErrorFilter::Validation);
    let value = make();
    let errors = [validation, backend, memory].map(|scope| pollster::block_on(scope.pop()));
    if let Some(error) = errors.into_iter().flatten().next() {
        bail!("GPU setup failed for {name}. {error}");
    }
    Ok(value)
}

/// The DX12 backend passes a module label to DXC as a source file argument.
/// Keep project names on pipeline labels and out of the compiler arguments.
pub(crate) fn shader(device: &Device, code: &str) -> ShaderModule {
    let source = if code.contains("continuing")
        && device.adapter_info().backend == wgpu::Backend::Dx12
        && let Some(module) = super::loops::prepare(code)
    {
        ShaderSource::Naga(std::borrow::Cow::Owned(module))
    } else {
        ShaderSource::Wgsl(code.into())
    };
    device.create_shader_module(ShaderModuleDescriptor { label: None, source })
}

pub(crate) fn compute_pipeline(device: &Device, name: &str, code: &str) -> Result<ComputePipeline> {
    checked(device, name, || {
        device.create_compute_pipeline(&ComputePipelineDescriptor {
            label: Some(name),
            layout: None,
            module: &shader(device, code),
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::ensure;
    #[test]
    #[ignore = "Requires a hardware adapter"]
    fn a_failed_shader_does_not_break_the_next_compile() -> Result<()> {
        let gpu = crate::gpu::Gpu::headless()?;
        let label = "Camera · 夏";
        let failed = compute_pipeline(&gpu.device, label, "not valid WGSL");
        ensure!(failed.is_err_and(|err| err.to_string().contains(label)));
        compute_pipeline(&gpu.device, label, "@compute @workgroup_size(1) fn main() {}")?;
        Ok(())
    }
}
