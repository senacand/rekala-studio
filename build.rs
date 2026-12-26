// SPDX-License-Identifier: MPL-2.0
//! The Windows desktop executable owns the version resources and icon.
use std::{env, fs, io, path::PathBuf, process::Command};

fn resource_compiler() -> io::Result<PathBuf> {
    if let Some(p) = env::var_os("REKALA_STUDIO_RC") {
        return Ok(p.into());
    }
    let arch = match env::consts::ARCH {
        "aarch64" => "arm64",
        "x86" => "x86",
        _ => "x64",
    };
    let mut choices = vec![];
    for key in ["WindowsSdkDir", "ProgramFiles(x86)", "ProgramFiles"] {
        if let Some(base) = env::var_os(key) {
            let mut sdk = PathBuf::from(base);
            if key != "WindowsSdkDir" {
                sdk.push("Windows Kits/10");
            }
            let Ok(entries) = fs::read_dir(sdk.join("bin")) else {
                continue;
            };
            for e in entries {
                let path = e?.path().join(arch).join("rc.exe");
                if path.is_file() {
                    choices.push(path);
                }
            }
        }
    }
    choices.into_iter().max().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "Install the Windows SDK or specify REKALA_STUDIO_RC",
        )
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=assets/icon.png");
    println!("cargo:rerun-if-env-changed=REKALA_STUDIO_RC");
    if env::var_os("CARGO_FEATURE_DESKTOP").is_none()
        || env::var("CARGO_CFG_TARGET_OS")? != "windows"
        || env::var("CARGO_CFG_TARGET_ENV")? != "msvc"
    {
        return Ok(());
    }
    let out = PathBuf::from(env::var("OUT_DIR")?);
    let png = include_bytes!("assets/icon.png");
    if png.get(16..24) != Some(&[0, 0, 1, 0, 0, 0, 1, 0][..]) {
        return Err("The Windows app icon must be a 256 px square PNG".into());
    }
    let mut file = vec![0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 32, 0];
    file.extend(u32::try_from(png.len())?.to_le_bytes());
    file.extend(22u32.to_le_bytes());
    file.extend(png);
    fs::write(out.join("studio.ico"), file)?;
    let version = env::var("CARGO_PKG_VERSION")?;
    let number = ["MAJOR", "MINOR", "PATCH"].map(|part| env::var(format!("CARGO_PKG_VERSION_{part}")));
    let [major, minor, patch] = number;
    let parts = format!("{},{},{},0", major?, minor?, patch?);
    let flags = if env::var("CARGO_PKG_VERSION_PRE")?.is_empty() {
        0
    } else {
        2
    };
    fs::write(
        out.join("studio.rc"),
        format!(
            r#"#pragma code_page(65001)
1 ICON "studio.ico"
1 VERSIONINFO
FILEVERSION {parts}
PRODUCTVERSION {parts}
FILEFLAGSMASK 0x3fL
FILEFLAGS {flags}
FILEOS 0x40004L
FILETYPE 0x1L
BEGIN
 BLOCK "StringFileInfo"
 BEGIN
  BLOCK "040904b0"
  BEGIN
   VALUE "ProductName", "Rekala Studio"
   VALUE "CompanyName", "Rekala Studio Development Team"
   VALUE "FileDescription", "Rekala Studio"
   VALUE "InternalName", "rekala"
   VALUE "OriginalFilename", "Rekala Studio.exe"
   VALUE "LegalCopyright", "© 2026 Rekala Studio Development Team"
   VALUE "FileVersion", "{version}"
   VALUE "ProductVersion", "{version}"
  END
 END
 BLOCK "VarFileInfo"
 BEGIN
  VALUE "Translation", 0x409, 1200
 END
END
"#
        ),
    )?;
    let status = Command::new(resource_compiler()?)
        .current_dir(&out)
        .args(["/nologo", "/fo", "studio.res", "studio.rc"])
        .status()?;
    if !status.success() {
        return Err(format!("Windows resources failed to compile ({status})").into());
    }
    println!(
        "cargo:rustc-link-arg-bin=rekala-studio={}",
        out.join("studio.res").display()
    );
    Ok(())
}
