// SPDX-License-Identifier: MPL-2.0
//! The editor, converters and client adapter must use the same private runtime.
use std::path::{Path, PathBuf};

pub fn python(folder: &Path) -> PathBuf {
    folder.join(if cfg!(windows) {
        "python.exe"
    } else {
        "bin/python3"
    })
}

pub const LINUX_APP_ID: &str = "app.rekala.Studio";

/// Only use the host Flatpak command and app-private data when running as
/// this installation, not when launching a portable binary from another sandbox.
pub fn in_flatpak() -> bool {
    cfg!(target_os = "linux")
        && Path::new("/.flatpak-info").is_file()
        && std::env::var("FLATPAK_ID").as_deref() == Ok(LINUX_APP_ID)
}
