// SPDX-License-Identifier: MPL-2.0
//! Locate bundled editor resources relative to the binary. Never search the
//! opened project for executables, client adapters or example scenes.
use super::*;
pub(super) fn folder(relative: &str) -> PathBuf {
    let base = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf));
    let package = base.map(|x| x.join(relative)).unwrap_or_default();
    #[cfg(debug_assertions)]
    {
        let source = Path::new(env!("CARGO_MANIFEST_DIR"));
        if relative == "Runtime/Tools/bridge" && !package.join("rekala_mcp.py").is_file() {
            return source.join("tools/bridge");
        }
        // On Windows, Cargo’s target/debug/examples also matches Examples.
        if relative == "Examples" && !package.join("Daybreak.rekalascene").is_file() {
            return source.join("assets/examples");
        }
        if !package.is_dir() {
            return match relative {
                "Skills/rekala-studio" => source.join("skills/rekala-studio"),
                _ => source.join(relative),
            };
        }
    }
    package
}
