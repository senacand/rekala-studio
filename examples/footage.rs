// SPDX-License-Identifier: MPL-2.0
//! Private development fixture. No footage is bundled in the app.
use anyhow::{Context, Result};
use rekala_studio::{editor::Editor, model::*};
use std::{path::Path, sync::Arc};
fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let path = args.next().context("Parent folder")?;
    let file = args.next().context("Video file")?;
    let name = args.next().context("Project name")?;
    let mut e = Editor::empty(Arc::new(Catalog::load()?));
    e.create(Path::new(&path), &name)?;
    let root = e.root.clone();
    let asset = e.edit("Import", |p, _, _| p.import_asset(Path::new(&file), &root))?;
    let owner = e.place_asset(&asset, 0, false)?;
    for arg in args {
        e.add_effect(&owner, &arg)?;
    }
    e.save()?;
    println!("{} ready", e.root.display());
    Ok(())
}
