// SPDX-License-Identifier: MPL-2.0
//! A motion pass must be identical when export and the viewer request frames
//! in different orders. Use simple, measurable silhouettes on real GPU paths.
use anyhow::{Context, Result, ensure};
use image::RgbaImage;
use rekala_studio::{
    gpu::Gpu,
    media,
    model::*,
    render::{Renderer, View},
};
use std::path::Path;

fn capture(r: &mut Renderer, p: &Project, root: &Path, tick: i32) -> Result<RgbaImage> {
    let sc = p.sources.first().context("Shot")?;
    let result = r.render(&View::new(p, sc, root, tick, [320, 180]))?;
    ensure!(result.warnings.is_empty(), "{:?}", result.warnings);
    let mut seen = std::collections::BTreeSet::new();
    for item in &result.items {
        ensure!(seen.insert(&item.id), "Reference added a duplicate pick");
    }
    r.gpu.pixels(&result.texture)
}

fn difference(a: &RgbaImage, b: &RgbaImage) -> u64 {
    a.as_raw()
        .iter()
        .zip(b.as_raw())
        .map(|(x, y)| u64::from(x.abs_diff(*y)))
        .sum()
}

fn center(image: &RgbaImage) -> Result<f64> {
    let mut mass = 0.;
    let mut x = 0.;
    for (column, _, rgba) in image.enumerate_pixels() {
        let alpha = f64::from(rgba[3]);
        mass += alpha;
        x += f64::from(column) * alpha;
        ensure!(rgba[0] <= rgba[3].saturating_add(1), "Non-premultiplied edge");
    }
    ensure!(mass > 10000., "No subject");
    Ok(x / mass)
}

#[test]
#[ignore = "Offscreen GPU"]
fn title_trails_follow_the_keys_then_stop() -> Result<()> {
    let lib = Catalog::load()?;
    let mut p = Project::blank("Type");
    p.rate = 60;
    let id = p.add_source(&lib, "Type", false, 100)?;
    let sc = p.source_mut(&id)?;
    let output = sc.output().context("Output")?.id.clone();
    sc.layer_mut(&output)?.set("backgroundAlpha", 0, 0.)?;
    let mut title = lib.create("text", "Title", 100)?;
    title.set_text("text", "MOVE")?;
    let x = title.prop_mut("x")?;
    x.track.curve = "linear".into();
    for (t, value) in [(0, -0.8), (12, 0.8), (24, -0.8)] {
        x.set(t, value, true)?;
    }
    let mut effect = lib.effect("motionBlur", &title.id, 100)?;
    effect.set("shutter", 0, 360.)?;
    let fx = effect.id.clone();
    sc.insert(title);
    let sharp = p.clone();
    p.source_mut(&id)?.insert(effect);
    let mut r = Renderer::new(Gpu::headless()?)?;
    let mut frame = |p: &Project, t| capture(&mut r, p, Path::new("."), t);
    let forward = frame(&p, 6)?;
    let backward = frame(&p, 18)?;
    let origin = center(&frame(&sharp, 6)?)?;
    // The title moves 12 pixels per frame. Its trailing exposure is centered
    // six pixels behind, regardless of the direction of the previous seek.
    for (img, expected) in [(&forward, origin - 6.), (&backward, origin + 6.)] {
        let x = center(img)?;
        ensure!((x - expected).abs() < 1.0, "expected {expected}, got {x}");
    }
    for t in [0, 25, 77] {
        ensure!(frame(&p, t)? == frame(&sharp, t)?, "Spurious blur at {t}");
    }
    ensure!(frame(&p, 6)? == forward, "Scrub order changed exposure");
    p.source_mut(&id)?
        .layer_mut(&fx)?
        .prop_mut("strength")?
        .set(6, 0., true)?;
    ensure!(frame(&p, 6)? == frame(&sharp, 6)?, "Keyed bypass changed pixels");
    Ok(())
}

#[test]
#[ignore = "Offscreen GPU"]
fn camera_and_scene_blur_follow_shot_motion_without_crossing_a_cut() -> Result<()> {
    let lib = Catalog::load()?;
    let mut p = Project::blank("Orbit");
    let id = p.add_source(&lib, "Orbit", false, 100)?;
    let sc = p.source_mut(&id)?;
    let output = sc.output().context("Output")?.id.clone();
    let mut camera = lib.create("camera", "Pan", 100)?;
    let cam = camera.id.clone();
    for (key, v) in [("z", -4.), ("y", 0.), ("aimY", 0.), ("aimZ", 0.), ("fov", 45.)] {
        camera.set(key, 0, v)?;
    }
    for key in ["x", "aimX"] {
        let axis = camera.prop_mut(key)?;
        axis.track.curve = "linear".into();
        axis.set(0, -1., true)?;
        axis.set(14, 1., true)?;
    }
    let mut insert = camera.clone();
    insert.id = uid("camera");
    insert.start = 8;
    insert.length = 92;
    camera.length = 8;
    let mut cube = lib.create("cube", "Box", 100)?;
    for (k, v) in [
        ("x", 0.),
        ("y", 0.),
        ("z", 0.),
        ("sizeX", 1.),
        ("sizeY", 1.),
        ("r", 1.),
        ("g", 0.),
        ("b", 0.),
    ] {
        cube.set(k, 0, v)?;
    }
    sc.insert(cube);
    sc.insert(camera);
    sc.insert(insert);
    let mut r = Renderer::new(Gpu::headless()?)?;
    let mut frame = |p: &Project, t| capture(&mut r, p, Path::new("."), t);
    let plain = frame(&p, 6)?;
    for owner in [&cam, &output] {
        let mut shot = p.clone();
        let mut effect = lib.effect("motionBlur", owner, 100)?;
        effect.set("shutter", 0, 360.)?;
        shot.source_mut(&id)?.insert(effect);
        let pic = frame(&shot, 6)?;
        let sum = difference(&pic, &plain);
        ensure!(sum > 12000, "Motion on {owner} was lost ({sum})");
        for t in [0, 8, 36] {
            ensure!(
                frame(&shot, t)? == frame(&p, t)?,
                "Blur crossed hold or cut at {t}"
            );
        }
        ensure!(pic == frame(&shot, 6)?, "Seek changed {owner}");
    }
    Ok(())
}

#[test]
#[ignore = "Offscreen GPU and FFmpeg"]
fn movement_inside_a_video_is_independent_of_the_playback_cache() -> Result<()> {
    let folder = tempfile::tempdir()?;
    let root = folder.path();
    let file = root.join("moving.mkv");
    // A textured moving panel and a stationary label in the same frame.
    for frame in 0..12 {
        let x0 = 40 + frame * 10;
        let img = image::RgbImage::from_fn(320, 180, |x, y| {
            let rgb = if (x0..x0 + 65).contains(&x) && (40..140).contains(&y) {
                [255, ((x - x0) * 3) as u8, 32]
            } else if (243..265).contains(&x) && (24..85).contains(&y) {
                [8, 250, 80]
            } else {
                [16, 22, 29]
            };
            image::Rgb(rgb)
        });
        img.save(root.join(format!("frame{frame:02}.png")))?;
    }
    let status = media::ffmpeg()?
        .args(["-framerate", "30", "-i"])
        .arg(root.join("frame%02d.png"))
        .args(["-c:v", "ffv1"])
        .arg(&file)
        .status()?;
    ensure!(status.success());
    let lib = Catalog::load()?;
    let mut p = Project::blank("Imported clip");
    let sid = p.add_source(&lib, "Clip", false, 24)?;
    let asset = p.import_asset(&file, root)?;
    let video = p.create_layer(&lib, p.source(&sid).context("Clip")?, "video", "Clip", &asset, "")?;
    let mut effect = lib.effect("motionBlur", &video.id, 24)?;
    effect.set("shutter", 0, 360.)?;
    p.source_mut(&sid)?.insert(video);
    let sharp = p.clone();
    p.source_mut(&sid)?.insert(effect);
    let mut r = Renderer::new(Gpu::headless()?)?;
    for t in [10, 11, 14, 9, 10] {
        let orig = capture(&mut r, &sharp, root, t)?;
        let result = capture(&mut r, &p, root, t)?;
        let sum = difference(&result, &orig);
        ensure!(sum > 18_000, "Moving region not blurred at {t}: {sum}");
        for y in 0..180 {
            for x in 230..285 {
                ensure!(
                    result.get_pixel(x, y) == orig.get_pixel(x, y),
                    "Stationary label blurred at {x}, {y}"
                );
            }
        }
    }
    let mut fresh = Renderer::new(Gpu::headless()?)?;
    let first = capture(&mut fresh, &p, root, 10)?;
    ensure!(first == capture(&mut r, &p, root, 10)?, "Seek changed video");
    Ok(())
}
