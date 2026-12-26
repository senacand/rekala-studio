// SPDX-License-Identifier: MPL-2.0
//! Checked icon names and packed alpha sheets. A missing glyph fails at
//! the Rust call site. Adding a glyph takes one PNG in this crate's icons/.
#[path = "build/atlas.rs"]
mod atlas;
#[path = "src/grid.rs"]
mod grid;
use std::{
    collections::HashSet,
    env,
    error::Error,
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
};

fn main() -> Result<(), Box<dyn Error>> {
    let assets = Path::new("../../assets");
    for file in ["icons.txt", "icons.alpha", "icons-native.alpha"] {
        println!("cargo:rerun-if-changed={}", assets.join(file).display());
    }
    println!("cargo:rerun-if-changed=icons");
    let originals = fs::read_to_string(assets.join("icons.txt"))?;
    let mut names: Vec<_> = originals.split(',').map(str::trim).map(String::from).collect();
    let mut sheets = atlas::Sheets::new(assets, names.len())?;
    let mut inputs = Vec::new();
    for entry in fs::read_dir("icons")? {
        let entry = entry?;
        if entry.file_type()?.is_file()
            && entry
                .path()
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("png"))
        {
            inputs.push(entry.path());
        }
    }
    inputs.sort();
    for path in inputs {
        let id = path
            .file_stem()
            .and_then(|n| n.to_str())
            .ok_or("Icon filename is not valid UTF-8")?;
        sheets.add(names.len(), &path)?;
        names.push(id.to_owned());
    }
    let dir = PathBuf::from(env::var_os("OUT_DIR").ok_or("Cargo did not supply OUT_DIR")?);
    fs::write(dir.join("icons.rs"), enum_source(&names)?)?;
    fs::write(dir.join("icons.alpha"), sheets.large)?;
    fs::write(dir.join("icons-native.alpha"), sheets.native)?;
    Ok(())
}
fn enum_source(names: &[String]) -> Result<String, Box<dyn Error>> {
    let mut seen = HashSet::new();
    let mut out = String::from(
        "/// The order of these variants matches the built icon sheets.\n\
         #[derive(Clone,Copy,Debug,PartialEq,Eq,Hash,Default)]\n\
         pub enum Icon {\n",
    );
    for name in names {
        if !name.starts_with(|c: char| c.is_ascii_uppercase())
            || !name.bytes().all(|b| b.is_ascii_alphanumeric())
            || matches!(name.as_str(), "Blank" | "Self" | "ALL")
            || !seen.insert(name.to_ascii_lowercase())
        {
            return Err(
                format!("Invalid or repeated icon name {name:?} in assets/icons.txt or icons/").into(),
            );
        }
        writeln!(out, "    {name},")?;
    }
    out.push_str("    #[default] Blank,\n}\nimpl Icon {\n    pub const ALL:&'static [Self]=&[\n");
    for name in names {
        writeln!(out, "        Self::{name},")?;
    }
    out.push_str("    ];\n    pub const fn name(self)->&'static str{match self {\n");
    for name in names {
        writeln!(out, "        Self::{name}=>{name:?},")?;
    }
    out.push_str("        Self::Blank=>\"\",\n    }}\n}\n");
    Ok(out)
}
