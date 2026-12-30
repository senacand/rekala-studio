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
    let crisp = frame(&sharp, 6)?;
    let centered = frame(&p, 6)?;
    let origin = center(&crisp)?;
    ensure!(
        difference(&crisp, &centered) > 10000 && (center(&centered)? - origin).abs() < 0.5,
        "Both changed the center"
    );
    p.source_mut(&id)?.layer_mut(&fx)?.set("direction", 0, 2.)?;
    ensure!(
        (center(&frame(&p, 6)?)? - origin - 6.).abs() < 1.,
        "Forward must lead"
    );
    p.source_mut(&id)?.layer_mut(&fx)?.set("direction", 0, 1.)?;
    let forward = frame(&p, 6)?;
    let backward = frame(&p, 18)?;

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

fn test_movie(root: &Path, fps: u32) -> Result<std::path::PathBuf> {
    let file = root.join(format!("motion-{fps}.mkv"));
    // A fast graphic with interior detail and different moving edge directions.
    // The caption bars on the right sit on the same video (not another layer).
    for frame in 0..24 {
        let x0 = 6 + (frame * 12) % 252;
        let img = image::RgbImage::from_fn(320, 180, |x, y| {
            let rgb = if frame >= 20 {
                if (x / 23 + y / 31) % 2 == 0 {
                    [190, 225, 145]
                } else {
                    [126, 200, 240]
                }
            } else if (x0..x0 + 50).contains(&x) && (26..150).contains(&y) {
                if (x0 + 5..x0 + 12).contains(&x) && (36..143).contains(&y) {
                    [248, 244, 225]
                } else if (x0 + 21..x0 + 43).contains(&x) && (45..128).contains(&y) {
                    [235, 64, 31]
                } else {
                    [240, 170, 32]
                }
            } else if (255..300).contains(&x) && (45..145).contains(&y) && x % 9 < 4 {
                [190, 218, 225]
            } else {
                [15, 19, 34]
            };
            image::Rgb(rgb)
        });
        img.save(root.join(format!("clip{frame:02}.png")))?;
    }
    let status = media::ffmpeg()?
        .args(["-framerate", &fps.to_string(), "-i"])
        .arg(root.join("clip%02d.png"))
        .args(["-c:v", "ffv1"])
        .arg(&file)
        .status()?;
    ensure!(status.success());
    Ok(file)
}

fn video_stack(lib: &Catalog, root: &Path, file: &Path, depth: usize, fps: i32) -> Result<(Project, String)> {
    let mut project = Project::blank("Comparison");
    project.rate = fps;
    let mut current = project.add_source(lib, "Program", false, 60)?;
    let asset = project.import_asset(file, root)?;
    let mut first = None;
    for i in 0..=depth {
        let video = i == depth;
        let child = if video {
            String::new()
        } else {
            project.add_source(lib, &format!("Nested {i}"), false, 60)?
        };
        let row = project.create_layer(
            lib,
            project.source(&current).context("Scene")?,
            if video { "video" } else { "scene" },
            "Subject",
            if video { &asset } else { "" },
            &child,
        )?;
        first.get_or_insert_with(|| row.id.clone());
        project.source_mut(&current)?.insert(row);
        current = child;
    }
    Ok((project, first.context("Placement")?))
}

#[test]
#[ignore = "Offscreen GPU and FFmpeg"]
fn nested_footage_has_one_exposure_per_source_picture() -> Result<()> {
    let folder = tempfile::tempdir()?;
    let root = folder.path();
    let lib = Catalog::load()?;
    let mut r = Renderer::new(Gpu::headless()?)?;
    let mut failures = vec![];
    for fps in [30, 24, 60] {
        let file = test_movie(root, fps)?;
        for depth in [0, 1, 2] {
            let (plain, owner) = video_stack(&lib, root, &file, depth, 30)?;
            let sc = plain.sources.first().context("Main")?;
            let host = if depth == 2 {
                &sc.output().context("Output")?.id
            } else {
                &owner
            };
            let mut shot = plain.clone();
            let mut effect = lib.effect("motionBlur", host, 60)?;
            effect.set("shutter", 0, 360.)?;
            shot.source_mut(&sc.id)?.insert(effect);
            let mut deltas = vec![];
            let mut prior = None;
            for t in 8..=14 {
                let sharp = capture(&mut r, &plain, root, t)?;
                let blurred = capture(&mut r, &shot, root, t)?;
                let amount = difference(&sharp, &blurred);
                deltas.push(amount);
                if amount < 30_000 {
                    failures.push(format!("Missing blur at {fps}fps, {depth} levels deep, tick {t}"));
                }
                if let Some((before, after)) = &prior
                    && before == &sharp
                    && difference(after, &blurred) > 8000
                {
                    failures.push(format!(
                        "Blur flickered on a repeated picture at {fps}fps depth {depth} tick {t}"
                    ));
                }
                prior = Some((sharp, blurred));
            }
            eprintln!("{fps} fps · nesting {depth} · change {deltas:?}");
        }
    }
    ensure!(failures.is_empty(), "{}", failures.join("\n"));
    Ok(())
}

fn linear_channel(c: u8) -> f64 {
    let x = f64::from(c) / 255.;
    if x <= 0.04045 {
        x / 12.92
    } else {
        ((x + 0.055) / 1.055).powf(2.4)
    }
}

// Compare a known uniform translation against a box shutter in linear light.
// At 30 fps this fixture moves exactly 12 pixels between source pictures.
// The strip excludes the fixed bars and includes both silhouette boundaries.
fn translation_error(sharp: &RgbaImage, blurred: &RgbaImage, offset: i32) -> f64 {
    let mut before = 0.;
    let mut after = 0.;
    for y in 55..124 {
        for x in 54..153 {
            for c in 0..3 {
                let mut ideal = 0.;
                for d in 0..=12 {
                    let tap = (x + offset + d) as u32;
                    let w = if d == 0 || d == 12 { 0.5 } else { 1. };
                    ideal += linear_channel(sharp.get_pixel(tap, y)[c]) * w / 12.;
                }
                before += (linear_channel(sharp.get_pixel(x as u32, y)[c]) - ideal).abs();
                after += (linear_channel(blurred.get_pixel(x as u32, y)[c]) - ideal).abs();
            }
        }
    }
    after / before.max(1.)
}

#[test]
#[ignore = "Offscreen GPU and FFmpeg"]
fn footage_exposure_tracks_a_known_shutter_and_stops_at_baked_cuts() -> Result<()> {
    let folder = tempfile::tempdir()?;
    let root = folder.path();
    let lib = Catalog::load()?;
    let file = test_movie(root, 30)?;
    let (plain, owner) = video_stack(&lib, root, &file, 1, 30)?;
    let sid = &plain.sources.first().context("Scene")?.id;
    let mut r = Renderer::new(Gpu::headless()?)?;
    let sharp = capture(&mut r, &plain, root, 12)?;
    for (direction, offset, boundary) in [(0., -6, 40), (1., 0, 40), (2., -12, 39)] {
        let mut p = plain.clone();
        let mut fx = lib.effect("motionBlur", &owner, 60)?;
        fx.set("direction", 0, direction)?;
        fx.set("shutter", 0, 360.)?;
        fx.set("samples", 0, 32.)?;
        p.source_mut(sid)?.insert(fx);
        let blurred = capture(&mut r, &p, root, 12)?;
        let ratio = translation_error(&sharp, &blurred, offset);
        let change = difference(
            &capture(&mut r, &plain, root, boundary)?,
            &capture(&mut r, &p, root, boundary)?,
        );
        eprintln!("Direction {direction}, relative exposure error {ratio:.4}, cut change {change}");
        ensure!(change == 0, "Blur leaked through a hard edit");
        ensure!(
            ratio < 0.18,
            "Estimated motion did not follow known translation ({ratio})"
        );
    }
    Ok(())
}

// An expanding graphic beside a fixed overlay, baked into one movie. The
// ground truth integrates the moving art itself at sub-frame times. This
// catches both residual sharp edges and leakage into static detail.
fn badge(x: u32, y: u32, t: f64) -> [u8; 3] {
    if y >= 141 && (23..301).contains(&x) && (x / 9).is_multiple_of(2) {
        return [25, 177, 210];
    }
    let size = 1. + 0.135 * t;
    let u = (f64::from(x) - 160.) / size;
    let v = (f64::from(y) - 80.) / size;
    let disk = (u + 91.).hypot(v);
    let stem = (u - 53.).abs() < 12. && v.abs() < 39.;
    let bar = (u - 87.).abs() < 42. && ((v + 28.).abs() < 11. || (v - 5.).abs() < 9.);
    if (17. ..37.).contains(&disk) || stem || bar {
        [240, 195, 58]
    } else {
        [17, 24, 41]
    }
}

#[test]
#[ignore = "Offscreen GPU and FFmpeg"]
fn zoom_softens_moving_lettering_and_preserves_stationary_detail() -> Result<()> {
    let folder = tempfile::tempdir()?;
    let root = folder.path();
    let lib = Catalog::load()?;
    for frame in 0..7 {
        let img = image::RgbImage::from_fn(320, 180, |x, y| image::Rgb(badge(x, y, f64::from(frame) - 3.)));
        img.save(root.join(format!("zoom{frame:02}.png")))?;
    }
    let file = root.join("zoom.mkv");
    let status = media::ffmpeg()?
        .args(["-framerate", "30", "-i"])
        .arg(root.join("zoom%02d.png"))
        .args(["-c:v", "ffv1"])
        .arg(&file)
        .status()?;
    ensure!(status.success());
    let (mut p, owner) = video_stack(&lib, root, &file, 2, 30)?;
    let mut r = Renderer::new(Gpu::headless()?)?;
    let sharp = capture(&mut r, &p, root, 6)?;
    let mut fx = lib.effect("motionBlur", &owner, 60)?;
    fx.set("shutter", 0, 360.)?;
    fx.set("samples", 0, 32.)?;
    let program = p.sources.first().context("Program")?.id.clone();
    p.source_mut(&program)?.insert(fx);
    let blurred = capture(&mut r, &p, root, 6)?;
    let mut before = 0.;
    let mut after = 0.;
    let mut leak = 0;
    let dark = linear_channel(sharp.get_pixel(0, 0)[0]);
    let light = linear_channel(sharp.get_pixel(45, 80)[0]);
    ensure!(light > dark + 0.5, "Missing test graphic");
    for y in 0..180 {
        for x in 0..320 {
            let original = sharp.get_pixel(x, y);
            let actual = blurred.get_pixel(x, y);
            if y >= 141 {
                for c in 0..3 {
                    leak = leak.max(original[c].abs_diff(actual[c]));
                }
            }
            let hits = (0..32)
                .filter(|i| badge(x, y, (f64::from(*i) + 0.5) / 32. - 0.5)[0] > 150)
                .count();
            if y < 140 {
                let ideal = dark + (light - dark) * hits as f64 / 32.;
                before += (linear_channel(original[0]) - ideal).abs();
                after += (linear_channel(actual[0]) - ideal).abs();
            }
        }
    }
    let ratio = after / before.max(1.);
    eprintln!("Zoom: relative error {ratio:.4}, peak stationary change {leak}");
    ensure!(leak <= 2, "Moving letters changed a stationary overlay by {leak}");
    ensure!(
        ratio < 0.40,
        "Expected moving edges to follow the exposure ({ratio:.4})"
    );
    Ok(())
}

#[test]
#[ignore = "Offscreen GPU and FFmpeg"]
fn a_moving_subject_does_not_pull_a_still_horizon_with_it() -> Result<()> {
    // Only the ground is green. A descending disk can cover it but cannot
    // expose green above the horizon, even during a full-frame shutter.
    let folder = tempfile::tempdir()?;
    let root = folder.path();
    let lib = Catalog::load()?;
    for n in 0..8 {
        let frame = image::RgbImage::from_fn(320, 180, |x, y| {
            let dx = x as i32 - 160;
            let dy = y as i32 - (37 + 16 * n);
            image::Rgb(if dx * dx + dy * dy < 36 * 36 {
                [235, 42, 17]
            } else if y >= 102 {
                [19, 230, 226]
            } else {
                [16, 42, 90]
            })
        });
        frame.save(root.join(format!("disc{n:02}.png")))?;
    }
    let file = root.join("landing.mkv");
    let status = media::ffmpeg()?
        .args(["-framerate", "30", "-i"])
        .arg(root.join("disc%02d.png"))
        .args(["-c:v", "ffv1"])
        .arg(&file)
        .status()?;
    ensure!(status.success());
    let (plain, owner) = video_stack(&lib, root, &file, 1, 30)?;
    let id = &plain.sources.first().context("Timeline")?.id;
    let mut renderer = Renderer::new(Gpu::headless()?)?;
    let sharp = capture(&mut renderer, &plain, root, 6)?;
    for direction in [1., 0., 2.] {
        let mut p = plain.clone();
        let mut effect = lib.effect("motionBlur", &owner, 60)?;
        effect.set("shutter", 0, 360.)?;
        effect.set("direction", 0, direction)?;
        p.source_mut(id)?.insert(effect);
        let frame = capture(&mut renderer, &p, root, 6)?;
        let mut leak = 0;
        let mut peak = 0;
        let mut trail = 0;
        for y in 12..101 {
            for x in 100..220 {
                let here = frame.get_pixel(x, y);
                let was = sharp.get_pixel(x, y);
                let excess = here[1].saturating_sub(was[1]);
                peak = peak.max(excess);
                leak += u32::from(excess > 12);
                trail += u32::from(here[0].abs_diff(was[0]) > 20);
            }
        }
        eprintln!("Horizon {direction}, leak {leak}, peak {peak}, trail {trail}");
        ensure!(trail > 450, "Moving disk stopped blurring");
        ensure!(
            leak <= 40 && peak <= 35,
            "Motion pulled green ground above the horizon"
        );
    }
    Ok(())
}
