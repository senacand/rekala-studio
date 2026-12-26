// SPDX-License-Identifier: MPL-2.0
//! Render actual editable examples and verify scene changes without loading a user project.
use anyhow::{Context, Result, ensure};
use mv_studio_2::{
    documents::recipe::{ImportMode, import},
    editor::Focus,
    gpu::Gpu,
    model::*,
    packs::COLLECTIONS,
    render::{Renderer, View},
};
use std::path::Path;
fn main() -> Result<()> {
    let all = std::env::args().any(|s| s == "--all");
    let gpu = Gpu::headless()?;
    println!("{}", gpu.name);
    let mut render = Renderer::new(gpu.clone())?;
    let lib = Catalog::load()?;
    let folder = Path::new("work/collections");
    std::fs::create_dir_all(folder)?;
    let mut issues = 0;
    for (j, coll) in COLLECTIONS.iter().enumerate() {
        for (i, [w, h]) in [[640, 360], [450, 450], [360, 640]].iter().copied().enumerate() {
            if i > 0 && !all {
                break;
            }
            let data = coll.recipe(w as f32 / h as f32)?;
            let mut p = Project::blank(coll.name);
            let mut focus = Focus::default();
            import(
                &mut p,
                &mut focus,
                &lib,
                folder,
                folder,
                &data,
                ImportMode::Insert,
            )?;
            let sc = p.source("main").context("Missing example")?;
            let mut first = None;
            for tick in [48, 152] {
                let output = render.render(&View::new(&p, sc, folder, tick, [w, h]))?;
                let pixels = gpu.pixels(&output.texture)?;
                if !output.warnings.is_empty() {
                    issues += 1;
                    println!("{} {:?}", coll.name, output.warnings);
                }
                if let Some(prev) = first.take()
                    && prev == pixels
                {
                    issues += 1;
                    println!("Static image in {}", coll.name);
                }
                image::save_buffer(
                    folder.join(format!("{i}-{tick}-{j}.png")),
                    &pixels,
                    w,
                    h,
                    image::ColorType::Rgba8,
                )?;
                first = Some(pixels);
            }
            if i == 0 {
                println!("{} · {} layers", coll.name, sc.layers.len());
                let dir = folder.join(coll.id);
                std::fs::create_dir_all(&dir)?;
                p.save(&dir.join(format!("{}.mvstudio", coll.id)), 1)?;
            }
        }
    }
    ensure!(issues == 0, "{issues} issues in example scenes");
    Ok(())
}
