// SPDX-License-Identifier: MPL-2.0
use anyhow::{Context, Result};
use rekala_studio::{model::Catalog, project_io::project_new};
use std::path::Path;
fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let parent = args.next().context("Choose a directory")?;
    let name = args.next().context("Choose a name")?;
    let (file, _) = project_new(Path::new(&parent), &name, &Catalog::load()?)?;
    println!("{}", file.display());
    Ok(())
}
