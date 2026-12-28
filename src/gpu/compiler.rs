// SPDX-License-Identifier: MPL-2.0
//! The window and offscreen renderers must select the same DirectX compiler.
//! wgpu's automatic mode can search for dxcompiler.dll by name. Resolve
//! the packaged copy first. If absent, use the Windows FXC implementation.
use std::path::Path;
use wgpu::{Dx12Compiler, InstanceDescriptor};

pub(super) fn configure_windows(instance: &mut InstanceDescriptor) {
    let exe = std::env::current_exe().ok();
    let dxc = exe
        .as_deref()
        .and_then(Path::parent)
        .and_then(|root| compiler_in(&root.join("Runtime/Tools/Looks")));
    #[cfg(debug_assertions)]
    let dxc = dxc.or_else(|| compiler_in(&Path::new(env!("CARGO_MANIFEST_DIR")).join(".tools/dxc/bin/x64")));
    instance.backend_options.dx12.shader_compiler = dxc.unwrap_or(Dx12Compiler::Fxc);
}

fn compiler_in(dir: &Path) -> Option<Dx12Compiler> {
    let path = dir.join("dxcompiler.dll");
    if !path.is_absolute() || !path.symlink_metadata().ok()?.is_file() {
        return None;
    }
    Some(Dx12Compiler::DynamicDxc {
        dxc_path: path.to_str()?.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::{Result, ensure};

    #[test]
    fn select_only_an_absolute_compiler_file() -> Result<()> {
        let root = tempfile::tempdir()?;
        let path = root.path().join("dxcompiler.dll");
        ensure!(compiler_in(Path::new(".")).is_none());
        ensure!(compiler_in(root.path()).is_none());
        // Resolve a filename without loading the file.
        std::fs::write(&path, [])?;
        ensure!(
            matches!(compiler_in(root.path()), Some(Dx12Compiler::DynamicDxc {dxc_path}) if Path::new(&dxc_path) == path)
        );
        Ok(())
    }
}
