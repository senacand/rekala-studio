// SPDX-License-Identifier: MPL-2.0
//! Refresh the bundled previews using the original light and night scenes.
use anyhow::{Result, ensure};
use rekala_studio::{
    gpu::Gpu,
    model::{Catalog, s},
    render::Renderer,
};
fn main() -> Result<()> {
    let gpu = Gpu::headless()?;
    let mut renderer = Renderer::new(gpu.clone())?;
    let library = Catalog::load()?;
    let out = std::path::Path::new("work/card-check");
    std::fs::create_dir_all(out)?;
    let filter = std::env::args().nth(1);
    for (table, prefix) in [("effects", "fx"), ("transitions", "join"), ("packs", "pack")] {
        if filter.as_ref().is_some_and(|f| f != table) {
            continue;
        }
        let mut missed = 0;
        let mut motion = 0;
        for item in library.all(table) {
            let id = s(item, "id");
            ensure!(
                id.bytes().all(|v| v.is_ascii_alphanumeric() || v == b'_'),
                "Invalid card id"
            );
            let image = match renderer.card(table, id, None) {
                Ok(frame) => frame,
                Err(err) => {
                    eprintln!("{id}: {err:#}");
                    missed += 1;
                    continue;
                }
            };
            let bytes = gpu.pixels(&image)?;
            let extremes = bytes
                .pixels()
                .map(|p| u32::from(p.0[0]) + u32::from(p.0[1]) + u32::from(p.0[2]))
                .fold((765, 0), |(lo, hi), x| (lo.min(x), hi.max(x)));
            if extremes.1 - extremes.0 < 7 {
                eprintln!("{id}: blank sample");
                missed += 1;
            }
            let a = renderer.card(table, id, Some(4))?;
            let b = renderer.card(table, id, Some(28))?;
            motion += usize::from(gpu.pixels(&a)? != gpu.pixels(&b)?);
            let rgb = image::DynamicImage::ImageRgba8(bytes).into_rgb8();
            let mut file = std::fs::File::create(out.join(format!("{prefix}-{id}.jpg")))?;
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut file, 94).encode_image(&rgb)?;
        }
        println!(
            "{} {table} cards. {motion} change with time.",
            library.all(table).len()
        );
        ensure!(missed == 0, "{missed} invalid {table} previews");
        if table == "transitions" {
            ensure!(motion == library.all(table).len(), "Found a frozen transition");
        }
    }
    Ok(())
}
