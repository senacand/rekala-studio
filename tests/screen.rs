// SPDX-License-Identifier: MPL-2.0
//! End-to-end coverage of a Scene assigned to a 3D material slot.
use anyhow::{Context, Result, ensure};
use rekala_studio::{
    editor::Editor,
    gpu::Gpu,
    model::{Catalog, Project},
    packs::Request,
    render::{Renderer, View},
    screens::ScreenTime,
};
use std::{path::Path, sync::Arc};

fn picture(
    renderer: &mut Renderer,
    project: &Project,
    id: &str,
    tick: i32,
    size: [u32; 2],
) -> Result<image::RgbaImage> {
    let scene = project.source(id).context("Missing test Scene")?;
    let view = View::new(project, scene, Path::new("."), tick, size);
    let frame = renderer.render(&view)?;
    ensure!(frame.warnings.is_empty(), "{:?}", frame.warnings);
    renderer.gpu.pixels(&frame.texture)
}

#[test]
#[ignore = "Requires a hardware adapter"]
fn opaque_display_repeats_exactly_through_the_camera_effect() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut editor = Editor::empty(Arc::new(Catalog::load()?));
    editor.create(dir.path(), "Camera")?;
    let size = [540, 960];
    let scene = editor.create_scene("Vertical", 400, size, None)?;
    editor.focus.time = 65;
    editor.apply_pack(&Request {
        code: "pack_example_glass",
        ..Default::default()
    })?;
    let mut renderer = Renderer::new(Gpu::headless()?)?;
    let shot = |renderer: &mut Renderer, e: &Editor| picture(renderer, &e.project, &scene, 175, size);
    let reference = shot(&mut renderer, &editor)?;
    ensure!(reference.pixels().any(|p| p[0] > 180 && p[3] > 200), "No display");
    for i in 0..12 {
        ensure!(
            shot(&mut renderer, &editor)? == reference,
            "Repeated frame {i} changed"
        );
    }
    editor.save()?;
    let file = editor.file.clone().context("Expected a saved project")?;
    editor.open(&file)?;
    renderer.flush();
    ensure!(
        shot(&mut renderer, &editor)? == reference,
        "Frame changed after reopening"
    );
    Ok(())
}

#[test]
#[ignore = "Requires a hardware adapter"]
fn mapped_scene_respects_animated_alpha_over_a_solid_surface() -> Result<()> {
    let lib = Catalog::load()?;
    let mut project = Project::blank("Camera");
    let sid = project.add_source(&lib, "Stage", false, 90)?;
    let mut lens = lib.create("camera", "Lens", 90)?;
    for (k, v) in [
        ("x", 0.),
        ("y", 0.),
        ("z", -4.),
        ("aimX", 0.),
        ("aimY", 0.),
        ("aimZ", 0.),
        ("fov", 45.),
    ] {
        lens.set(k, 0, v)?;
    }
    project.source_mut(&sid)?.insert(lens);

    // A blue plane behind a red one reveals whether the red material
    // really blends with the 3D surface behind it, even at a single pixel.
    for (name, z, r, b) in [("Front", 0., 1., 0.), ("Back", 1., 0., 1.)] {
        let child = project.add_source(&lib, name, false, 90)?;
        let source = project.source_mut(&child)?;
        let id = source.output().context("Output missing")?.id.clone();
        let canvas = source.layer_mut(&id)?;
        for (key, value) in [("r", r), ("g", 0.), ("b", b), ("backgroundAlpha", 1.)] {
            canvas.set(key, 0, value)?;
        }
        if name == "Front" {
            for (tick, alpha) in [(0, 1.), (30, 0.5), (60, 0.)] {
                canvas.prop_mut("backgroundAlpha")?.set(tick, alpha, true)?;
            }
        }
        let mut plane = lib.create("plane", name, 90)?;
        for (key, value) in [
            ("x", 0.),
            ("y", 0.),
            ("z", z),
            ("rx", 0.),
            ("ry", 0.),
            ("rz", 0.),
            ("r", 1.),
            ("g", 1.),
            ("b", 1.),
        ] {
            plane.set(key, 0, value)?;
        }
        let id = plane.id.clone();
        project.source_mut(&sid)?.insert(plane);
        project.scene_texture(&sid, &id, Some(&child), ScreenTime::default())?;
    }
    let mut renderer = Renderer::new(Gpu::headless()?)?;
    for (tick, red, blue) in [(0, 255, 0), (30, 128, 128), (60, 0, 255), (0, 255, 0)] {
        let frame = picture(&mut renderer, &project, &sid, tick, [256, 144])?;
        let px = frame.get_pixel(128, 72);
        ensure!(
            px[0].abs_diff(red) <= 2 && px[2].abs_diff(blue) <= 2 && px[1] <= 2 && px[3] == 255,
            "Mapped alpha at frame {tick} yielded {px:?}"
        );
    }
    Ok(())
}
