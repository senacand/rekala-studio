// SPDX-License-Identifier: MPL-2.0
//! A copied MCP command must be usable by the host after the editor exits.
//! Use the installed entry point where a mount or sandbox path would expire.
pub(super) struct Launcher {
    pub command: String,
    pub prefix: Vec<String>,
}

impl Launcher {
    pub fn direct(python: String, bridge: String) -> Self {
        Self {
            command: python,
            prefix: vec!["-I".into(), "-B".into(), bridge],
        }
    }

    pub fn installed(python: String, bridge: String) -> Self {
        #[cfg(target_os = "linux")]
        if let Some(launcher) = packaged() {
            return launcher;
        }
        Self::direct(python, bridge)
    }
}

#[cfg(target_os = "linux")]
fn packaged() -> Option<Launcher> {
    use rekala_studio::runtime::LINUX_APP_ID;
    use std::{env, path::Path};
    if rekala_studio::runtime::in_flatpak() {
        return Some(Launcher {
            command: "flatpak".into(),
            prefix: vec!["run".into(), LINUX_APP_ID.into(), "--mcp-stdio".into()],
        });
    }
    let mount = std::path::PathBuf::from(env::var_os("APPDIR")?);
    let file = env::var("APPIMAGE").ok()?;
    if env::current_exe()
        .ok()?
        .starts_with(mount.join("usr/lib/rekala-studio"))
        && Path::new(&file).is_absolute()
        && Path::new(&file).is_file()
    {
        return Some(Launcher {
            command: file,
            prefix: vec!["--mcp-stdio".into()],
        });
    }
    None
}

pub(super) fn quote(value: &str) -> String {
    let single = if cfg!(windows) { "''" } else { r"'\''" };
    format!("'{}'", value.replace('\'', single))
}
