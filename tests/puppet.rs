// SPDX-License-Identifier: MPL-2.0
use anyhow::{Context, Result, ensure};
use glam::Vec2;
use rekala_studio::{
    gpu::Gpu,
    model::*,
    render::{Renderer, View},
};
use std::path::Path;

#[test]
#[ignore = "Offscreen GPU"]
fn deformation_and_picking_share_the_mesh() -> Result<()> {
    let lib = Catalog::load()?;
    let mut p = Project::blank("Paper");
    let sid = p.add_source(&lib, "Page", false, 120)?;
    let mut shape = lib.create("solid", "Red flag", 120)?;
    for (k, v) in [
        ("width", 1.),
        ("height", 1.),
        ("x", 0.),
        ("y", 0.),
        ("r", 1.),
        ("g", 0.),
        ("b", 0.),
    ] {
        shape.set(k, 0, v)?;
    }
    let id = shape.id.clone();
    shape.change_pin("add", "root", "Fixed", Some([0.08, 0.52]), 0)?;
    shape.change_pin("add", "tip", "Outside edge", Some([0.875, 0.5]), 0)?;
    shape.change_pin("key", "tip", "", Some([0.875, 0.5]), 0)?;
    shape.change_pin("key", "tip", "", Some([0.875, -0.2]), 45)?;
    shape.change_pin("reset", "tip", "", None, 90)?;
    p.source_mut(&sid)?.insert(shape);
    let mut r = Renderer::new(Gpu::headless()?)?;
    let mut draw = |p: &Project, t| -> Result<(image::RgbaImage, Vec2)> {
        let frame = r.render(&View::new(
            p,
            p.source(&sid).context("Scene")?,
            Path::new("."),
            t,
            [640, 360],
        ))?;
        ensure!(frame.warnings.is_empty(), "{:?}", frame.warnings);
        let item = frame
            .items
            .iter()
            .find(|x| x.id == id)
            .context("No canvas hit record")?;
        let pos = item.project(Vec2::new(0.875, if t == 45 { -0.2 } else { 0.5 }));
        let uv = item.uv(pos).context("Failed to invert posed position")?;
        ensure!(uv.distance(Vec2::new(0.875, 0.5)) < 0.003, "Wrong inverse {uv}");
        Ok((r.gpu.pixels(&frame.texture)?, pos))
    };
    let (base, _) = draw(&p, 0)?;
    let (raised, where_) = draw(&p, 45)?;
    let (reset, _) = draw(&p, 90)?;
    assert!(base == reset);
    assert!(base != raised);
    let red = |im: &image::RgbaImage| im.get_pixel((where_.x * 640.) as u32, (where_.y * 360.) as u32)[0];
    ensure!(
        red(&base) < 150 && red(&raised) > 240,
        "The GPU did not draw the tip at the pick point"
    );
    let layer = p.source_mut(&sid)?.layer_mut(&id)?;
    layer.change_pin("clear", "", "", None, 0)?;
    assert!(!layer.props.contains_key("puppetMix") && !layer.props.contains_key("pin_tip_x"));
    Ok(())
}
