// SPDX-License-Identifier: MPL-2.0
//! Synthetic font data only. The color channels intentionally encode different
//! shapes so accidental outline dilation or missing timing is easy to detect.
use anyhow::{Context, Result, ensure};
use image::{ImageFormat, Rgba, RgbaImage};
use rekala_studio::{
    gpu::Gpu,
    model::*,
    render::{Renderer, View},
};
use serde_json::json;
use std::{io::Cursor, sync::Arc};

fn page() -> Result<Vec<u8>> {
    let info = "common lineHeight=32 scaleW=32 scaleH=32 pages=1 redChnl=0 greenChnl=1 blueChnl=3 alphaChnl=4 penChannel=2\nchar id=65 x=0 y=0 width=32 height=32 xoffset=0 yoffset=0 xadvance=32\n";
    let mut bytes = b"MVF1".to_vec();
    bytes.extend_from_slice(&u32::try_from(info.len())?.to_le_bytes());
    bytes.extend_from_slice(info.as_bytes());
    let image = RgbaImage::from_fn(32, 32, |x, y| {
        let ink = (8..24).contains(&x) && (6..25).contains(&y);
        let accent = (2..5).contains(&x) && (6..25).contains(&y);
        Rgba([u8::from(ink) * 255, u8::from(accent) * 255, (x * 8) as u8, 255])
    });
    let mut encoded = Cursor::new(Vec::new());
    image.write_to(&mut encoded, ImageFormat::Png)?;
    bytes.extend_from_slice(encoded.get_ref());
    Ok(bytes)
}

#[test]
fn bitmap_font_extensions_use_the_same_decoder() -> Result<()> {
    let dir = tempfile::tempdir()?;
    for file in ["atlas.rekalafont", "atlas.MVFONT"] {
        let path = dir.path().join(file);
        std::fs::write(&path, page()?)?;
        assert_eq!(rekala_studio::media::analyze(&path)?["kind"], "font");
    }
    Ok(())
}

#[test]
#[ignore = "Requires a hardware adapter"]
fn bitmap_uses_ink_embedded_border_highlight_and_pen_order() -> Result<()> {
    let root = tempfile::tempdir()?;
    let file = "type.rekalafont";
    std::fs::write(root.path().join(file), page()?)?;
    let lib = Catalog::load()?;
    let mut doc = Project::blank("Lettering");
    let scene = doc.add_source(&lib, "Cards", false, 60)?;
    let mut title = lib.create("text", "A", 60)?;
    let id = title.id.clone();
    let font = json!({"id":"atlas","name":"Source","kind":"font","path":file});
    title.set_face(Some(&font), "")?;
    doc.assets.push(Arc::new(font));
    for (k, v) in [
        ("height", 1.),
        ("width", 1.),
        ("stroke", 1.),
        ("backR", 1.),
        ("backG", 0.),
        ("backB", 0.),
        ("accentR", 0.),
        ("accentB", 0.),
        ("accentG", 1.),
        ("plate", 0.),
        ("shadow", 0.),
        ("spacing", 0.),
    ] {
        title.set(k, 0, v)?;
    }
    doc.source_mut(&scene)?.insert(title);
    let mut renderer = Renderer::new(Gpu::headless()?)?;
    let mut draw = |p: &Project| -> Result<RgbaImage> {
        let source = p.source(&scene).context("Missing source")?;
        let view = View::new(p, source, root.path(), 0, [384, 216]);
        let frame = renderer.render(&view)?;
        ensure!(frame.warnings.is_empty(), "{:?}", frame.warnings);
        renderer.gpu.pixels(&frame.texture)
    };
    let mut change = |k: &str, v: f64| -> Result<RgbaImage> {
        doc.source_mut(&scene)?.layer_mut(&id)?.set(k, 0, v)?;
        draw(&doc)
    };
    let pixel = |image: &RgbaImage, x: u32| image.get_pixel(x, 108).0;
    let white = |q: [u8; 4]| q[0] > 180 && q[1] > 180 && q[2] > 180;
    let red = |q: [u8; 4]| q[0] > 160 && q[1] < 70 && q[2] < 70;
    let end = change("letters", 1.)?;
    ensure!(white(pixel(&end, 192)), "Expected white fill at the center");
    ensure!(
        red(pixel(&end, 150)),
        "Expected the separate red mark on the left"
    );
    ensure!(
        !red(pixel(&end, 222)),
        "An outline was added to the right edge of a printed glyph"
    );
    let blank = change("letters", 0.)?;
    ensure!(
        !white(pixel(&blank, 192)) && !red(pixel(&blank, 150)),
        "Reveal left a border visible"
    );
    let middle = change("letters", 0.5)?;
    ensure!(
        white(pixel(&middle, 176)) && !white(pixel(&middle, 209)),
        "The pen channel should reveal from the left"
    );
    ensure!(end == change("letters", 1.)?, "Scrubbing changed the result");
    let highlight = change("highlight", 1.)?;
    let c = pixel(&highlight, 192);
    ensure!(
        c[1] > 180 && c[0] < 70 && c[2] < 70,
        "Karaoke did not follow the letter"
    );
    let bent = change("arc", 0.8)?;
    ensure!(
        bent != highlight,
        "Curving a bitmap title left the glyph in place"
    );
    Ok(())
}
