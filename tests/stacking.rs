// SPDX-License-Identifier: MPL-2.0
use anyhow::{Context, Result, ensure};
use rekala_studio::{
    folders::Request,
    gpu::Gpu,
    model::*,
    render::{Renderer, View},
};
use std::path::Path;

#[test]
#[ignore = "Requires a hardware adapter"]
fn camera_insert_and_feed() -> Result<()> {
    let lib = Catalog::load()?;
    let mut p = Project::blank("Depth");
    let id = p.add_source(&lib, "Shot", false, 180)?;
    let sc = p.source_mut(&id)?;
    let mut cam = lib.create("camera", "Camera", 180)?;
    let cid = cam.id.clone();
    for (k, v) in [
        ("x", 0.),
        ("y", 0.),
        ("z", -4.),
        ("aimX", 0.),
        ("aimY", 0.),
        ("aimZ", 0.),
        ("fov", 45.),
    ] {
        cam.set(k, 0, v)?;
    }
    let mut obj = lib.create("cube", "Front", 180)?;
    let front = obj.id.clone();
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
        obj.set(k, 0, v)?;
    }
    let mut title = lib.create("solid", "Behind", 180)?;
    let art = title.id.clone();
    for (k, v) in [
        ("width", 4.),
        ("height", 2.),
        ("x", 0.),
        ("y", 0.),
        ("r", 0.),
        ("g", 0.),
        ("b", 1.),
    ] {
        title.set(k, 0, v)?;
    }
    sc.insert(cam);
    sc.insert(obj);
    sc.insert(title);
    sc.stack(&art, &cid, &front, 0, 0)?;
    ensure!(
        sc.camera_for(sc.layer(&art).context("Art")?, 0) == Some(cid.as_str()),
        "Bad routing"
    );
    let mut r = Renderer::new(Gpu::headless()?)?;
    let mut draw = |p: &Project| -> Result<image::RgbaImage> {
        let view = View::new(p, p.source(&id).context("Scene")?, Path::new("."), 0, [256, 144]);
        let pic = r.render(&view)?;
        ensure!(pic.warnings.is_empty(), "{:?}", pic.warnings);
        r.gpu.pixels(&pic.texture)
    };
    let pic = draw(&p)?;
    let a = pic.get_pixel(128, 72);
    let b = pic.get_pixel(53, 72);
    ensure!(
        a[0] > a[2] && b[2] > b[0],
        "Expected red in front of blue, got {a:?} and {b:?}"
    );
    let sc = p.source_mut(&id)?;
    sc.stack(&art, &cid, "", 2, 0)?;
    let pic = draw(&p)?;
    ensure!(
        pic.get_pixel(128, 72)[2] > 230,
        "Layer failed to cover the subject"
    );
    let sc = p.source_mut(&id)?;
    sc.layer_mut(&cid)?.set("enabled", 0, 0.)?;
    let mut feed = lib.create("feed", "Left", 180)?;
    feed.source = cid;
    feed.set("width", 0, 0.5)?;
    feed.set("y", 0, 0.5)?;
    feed.set("x", 0, 0.25)?;
    feed.set("clipLeft", 0, 0.25)?;
    sc.insert(feed);
    let pic = draw(&p)?;
    let blue = |x| pic.get_pixel(x, 72)[2];
    ensure!(
        blue(50) > 220 && blue(220) < 150 && blue(8) < 150,
        "Check feed transform and crop {}, {}, {}",
        blue(50),
        blue(220),
        blue(8)
    );
    Ok(())
}

#[test]
#[ignore = "Requires a hardware adapter"]
fn transparent_planes_follow_camera_and_leave_no_depth_holes() -> Result<()> {
    let lib = Catalog::load()?;
    let input = tempfile::tempdir()?;
    let root = tempfile::tempdir()?;
    let png = input.path().join("plate.png");
    image::RgbaImage::from_pixel(16, 16, image::Rgba([255; 4])).save(&png)?;
    let mut p = Project::blank("Transparent depth");
    let id = p.add_source(&lib, "Main", false, 180)?;
    let asset = p.import_asset(&png, root.path())?;
    let mut camera = lib.create("camera", "Lens", 180)?;
    let cid = camera.id.clone();
    for (k, v) in [
        ("x", 0.),
        ("y", 0.),
        ("z", -4.),
        ("aimX", 0.),
        ("aimY", 0.),
        ("aimZ", 0.),
        ("fov", 45.),
    ] {
        camera.set(k, 0, v)?;
    }
    p.source_mut(&id)?.insert(camera);
    let mut cube = lib.create("cube", "Red object", 180)?;
    let oid = cube.id.clone();
    for (k, v) in [("x", 0.), ("y", 0.), ("z", 0.), ("r", 1.), ("g", 0.), ("b", 0.)] {
        cube.set(k, 0, v)?;
    }
    p.source_mut(&id)?.insert(cube);
    let mut planes = Vec::new();
    for (label, z, green, alpha) in [("Green mist", -1., 1., 0.5), ("Blue wall", 1., 0., 1.)] {
        let mut plane = p.create_layer(&lib, p.source(&id).context("Scene")?, "image", label, &asset, "")?;
        plane.place(true)?;
        for (k, v) in [
            ("x", 0.),
            ("y", 0.),
            ("z", z),
            ("rx", 0.),
            ("ry", 0.),
            ("rz", 0.),
            ("width", 2.),
            ("height", 2.),
            ("lit", 0.),
            ("r", 0.),
            ("g", green),
            ("b", 1. - green),
            ("opacity", alpha),
        ] {
            plane.set(k, 0, v)?;
        }
        planes.push(plane.id.clone());
        p.source_mut(&id)?.insert(plane);
    }
    let [mist, wall] = planes.as_slice() else {
        anyhow::bail!("Expected two planes")
    };
    let mut renderer = Renderer::new(Gpu::headless()?)?;
    let mut sample = |p: &Project| -> Result<[u8; 4]> {
        let view = View::new(p, p.source(&id).context("Scene")?, root.path(), 0, [128, 72]);
        let pic = renderer.render(&view)?;
        ensure!(pic.warnings.is_empty(), "{:?}", pic.warnings);
        let image = renderer.gpu.pixels(&pic.texture)?;
        Ok(image.get_pixel_checked(64, 36).context("Missing center")?.0)
    };
    let foreground = sample(&p)?;
    ensure!(
        foreground[0] > 50 && foreground[1] > 90 && foreground[2] < 10,
        "Expected red under green mist: {foreground:?}"
    );
    p.source_mut(&id)?.layer_mut(&oid)?.set("visible", 0, 0.)?;
    let empty = sample(&p)?;
    ensure!(
        empty[0] < 10 && empty[1] > 90 && empty[2] > 90,
        "Expected blue under green mist: {empty:?}"
    );
    p.source_mut(&id)?.move_row(mist, wall, false)?;
    ensure!(sample(&p)? == empty, "3D transparency depends on timeline order");
    p.source_mut(&id)?.layer_mut(&cid)?.set("z", 0, 4.)?;
    let reverse = sample(&p)?;
    ensure!(
        reverse[0] < 10 && reverse[1] < 10 && reverse[2] > 235,
        "Moving behind the wall should hide the mist: {reverse:?}"
    );
    p.source_mut(&id)?.layer_mut(mist)?.set("renderLayer", 0, 1.)?;
    ensure!(
        sample(&p)? == empty,
        "Explicit 3D layers must override physical depth"
    );
    Ok(())
}

#[test]
fn layers_and_groups_share_one_order() -> Result<()> {
    let lib = Catalog::load()?;
    let mut p = Project::blank("Stacking");
    let sid = p.add_source(&lib, "Intro", false, 60)?;
    let sc = p.source_mut(&sid)?;
    let mut shape = |name: &str| -> Result<String> {
        let layer = lib.create("solid", name, 60)?;
        let id = layer.id.clone();
        sc.insert(layer);
        Ok(id)
    };
    let a = shape("A")?;
    let b = shape("B")?;
    let c = shape("C")?;
    let d = shape("D")?;
    let e = shape("E")?;
    let first = sc.stack_with(std::slice::from_ref(&c), &b)?;
    let second = sc.stack_with(std::slice::from_ref(&e), &d)?;
    let order = |sc: &Source| {
        sc.layers
            .iter()
            .filter(|l| l.kind == "solid")
            .map(|l| l.name.clone())
            .collect::<String>()
    };
    assert_eq!(order(sc), "EDCBA");
    sc.move_row(&first, &d, true)?;
    assert_eq!(order(sc), "EDCBA");
    sc.move_row(&second, &c, true)?;
    assert_eq!(order(sc), "CBEDA");
    sc.move_rows(&[a.clone(), c.clone()], &e, true)?;
    assert_eq!(order(sc), "BECAD");
    let folder = |sc: &Source, id: &str| {
        sc.folders
            .iter()
            .find(|g| g.id == id)
            .map(|g| g.members.clone())
            .unwrap_or_default()
    };
    assert_eq!(
        folder(sc, &second),
        vec![e.clone(), c.clone(), a.clone(), d.clone()]
    );
    assert_eq!(folder(sc, &first), vec![b.clone()]);
    sc.stack_with(std::slice::from_ref(&b), &second)?;
    assert_eq!(sc.folders.len(), 1);
    assert_eq!(order(sc), "ECADB");
    sc.move_row(&d, &second, false)?;
    assert_eq!(order(sc), "DECAB");
    ensure!(
        sc.layer(&d).is_some_and(|v| v.folder.is_empty()),
        "Detaching left a stale folder"
    );
    sc.layer_mut(&c)?.locked = true;
    assert!(sc.move_rows(&[b.clone(), c.clone()], &d, false).is_err());
    assert!(sc.move_row(&second, &d, false).is_err());
    assert!(sc.move_row(&d, &d, true).is_err());
    assert!(sc.move_rows(&[a.clone(), a.clone()], &c, false).is_err());
    assert_eq!(order(sc), "DECAB");
    assert_eq!(folder(sc, &second), vec![e, c, a, b]);
    Ok(())
}

#[test]
#[ignore = "Requires a hardware adapter"]
fn selection_contour_does_not_change_physical_depth_or_shots() -> Result<()> {
    let lib = Catalog::load()?;
    let mut p = Project::blank("Occlusion");
    let id = p.add_source(&lib, "Shot", false, 60)?;
    let sc = p.source_mut(&id)?;
    let mut cam = lib.create("camera", "Camera", 60)?;
    for (k, v) in [
        ("x", 0.),
        ("y", 0.),
        ("z", -4.),
        ("aimX", 0.),
        ("aimY", 0.),
        ("aimZ", 0.),
        ("fov", 45.),
    ] {
        cam.set(k, 0, v)?;
    }
    let lens = rekala_studio::geometry::Lens::from_layer(&cam, 0);
    sc.insert(cam);
    let mut selected = vec![];
    for (name, z, layer, red, blue) in [("Front", 0., 0., 1., 0.), ("Rear", 2., 1., 0., 1.)] {
        let mut obj = lib.create("cube", name, 60)?;
        for (k, v) in [
            ("x", 0.),
            ("y", 0.),
            ("z", z),
            ("sizeX", 1.),
            ("sizeY", 1.),
            ("r", red),
            ("g", 0.),
            ("b", blue),
            ("renderLayer", layer),
        ] {
            obj.set(k, 0, v)?;
        }
        if layer > 0. {
            selected.push(obj.id.clone());
        }
        sc.insert(obj);
    }
    let mut r = Renderer::new(Gpu::headless()?)?;
    let mut view = View::new(&p, p.source(&id).context("Scene")?, Path::new("."), 0, [256, 144]);
    view.selected = &selected;
    let frame = r.render(&view)?;
    let shot = r.gpu.pixels(&frame.texture)?;
    let b = shot.get_pixel(128, 72);
    ensure!(b[2] > b[0], "Shot lost forced layer order: {b:?}");
    view.lens = Some(lens);
    let frame = r.render(&view)?;
    let edit = r.gpu.pixels(&frame.texture)?;
    let a = edit.get_pixel(128, 72);
    ensure!(a[0] > a[2], "Free camera ignored occlusion: {a:?}");
    let edges = |img: &image::RgbaImage| {
        img.pixels()
            .filter(|p| p[1] > 190 && p[2] > 175 && p[0] < 165)
            .count()
    };
    ensure!(
        edges(&edit) > 12 && edges(&shot) == 0,
        "Expected an editor-only silhouette, counts {} / {}",
        edges(&edit),
        edges(&shot)
    );
    view.selected = &[];
    let frame = r.render(&view)?;
    ensure!(
        edges(&r.gpu.pixels(&frame.texture)?) == 0,
        "Contour remained after deselection"
    );
    view.lens = None;
    let frame = r.render(&view)?;
    ensure!(
        r.gpu.pixels(&frame.texture)? == shot,
        "Editor state changed the output"
    );
    Ok(())
}

#[test]
#[ignore = "Requires a hardware adapter"]
fn directional_cast_and_receive() -> Result<()> {
    check_shadows(false)
}

#[test]
#[ignore = "Requires a hardware adapter"]
fn mv_look_receives_live_shadows() -> Result<()> {
    check_shadows(true)
}

fn check_shadows(custom: bool) -> Result<()> {
    let dir = tempfile::tempdir()?;
    let lib = Catalog::load()?;
    let mut p = Project::blank("Light rig");
    let source = p.add_source(&lib, "Daylight", false, 180)?;
    let asset = if custom {
        let shader = p.create_look(dir.path(), "surface", "Test light")?;
        Some(p.asset(&shader).context("Generated Rekala Look")?.clone())
    } else {
        None
    };
    let sc = p.source_mut(&source)?;
    let mut camera = lib.create("camera", "Camera", 180)?;
    for (key, val) in [
        ("x", 0.),
        ("y", 3.),
        ("z", -5.),
        ("aimX", 0.),
        ("aimY", 0.5),
        ("aimZ", 0.),
        ("fov", 45.),
    ] {
        camera.set(key, 0, val)?;
    }
    sc.insert(camera);
    let mut floor = lib.create("floor", "Floor", 180)?;
    if let Some(a) = &asset {
        floor.set_material(Some(a))?;
    }
    for (key, v) in [("r", 0.65), ("g", 0.65), ("b", 0.65), ("castShadow", 0.)] {
        floor.set(key, 0, v)?;
    }
    sc.insert(floor);
    let mut cube = lib.create("cube", "Occluder", 180)?;
    for (key, v) in [("y", 0.85), ("x", 0.), ("z", 0.), ("castShadow", 1.)] {
        cube.set(key, 0, v)?;
    }
    let caster = cube.id.clone();
    sc.insert(cube);
    let mut sun = lib.create("directional", "Key", 180)?;
    for (k, v) in [
        ("rx", 36.),
        ("ry", 65.),
        ("shadowStrength", 1.),
        ("shadowSize", 9.),
    ] {
        sun.set(k, 0, v)?;
    }
    let id = sun.id.clone();
    sc.insert(sun);
    let mut r = Renderer::new(Gpu::headless()?)?;
    let mut draw = |p: &Project| -> Result<image::RgbaImage> {
        let view = View::new(p, p.source(&source).context("Scene")?, dir.path(), 0, [480, 270]);
        let pic = r.render(&view)?;
        ensure!(pic.warnings.is_empty(), "{:?}", pic.warnings);
        r.gpu.pixels(&pic.texture)
    };
    let shadow = draw(&p)?;
    ensure!(
        draw(&p)? == shadow,
        "A second camera pass must see identical shadows"
    );
    p.source_mut(&source)?.layer_mut(&caster)?.set("x", 0, 1.)?;
    ensure!(draw(&p)? != shadow, "Caster motion was missed");
    p.source_mut(&source)?.layer_mut(&caster)?.set("x", 0, 0.)?;
    ensure!(draw(&p)? == shadow, "Caster motion left stale shadow pixels");
    p.source_mut(&source)?.layer_mut(&id)?.set("ry", 0, -65.)?;
    ensure!(draw(&p)? != shadow, "A changed sun must update lighting");
    p.source_mut(&source)?.layer_mut(&id)?.set("ry", 0, 65.)?;
    ensure!(draw(&p)? == shadow, "Restoring the sun must restore the picture");
    p.source_mut(&source)?
        .layer_mut(&caster)?
        .set("castShadow", 0, 0.)?;
    let none = draw(&p)?;
    let darker = shadow
        .pixels()
        .zip(none.pixels())
        .filter(|(a, b)| b[0].saturating_sub(a[0]) > 24)
        .count();
    ensure!(darker > 400, "Expected a projected shadow, got {darker} pixels");
    p.source_mut(&source)?
        .layer_mut(&id)?
        .set("shadowStrength", 0, 0.)?;
    p.source_mut(&source)?
        .layer_mut(&caster)?
        .set("castShadow", 0, 1.)?;
    ensure!(draw(&p)? == none, "A disabled shadow still changes the scene");
    p.source_mut(&source)?
        .layer_mut(&id)?
        .set("shadowStrength", 0, 1.)?;
    ensure!(draw(&p)? == shadow, "Re-enabling shadows should rebuild depth");
    let stats = r.counts();
    assert_eq!((stats.shadow_hits, stats.shadow_passes), (1, 7));
    Ok(())
}

#[test]
fn folders_stay_in_one_library() -> Result<()> {
    let lib = Catalog::load()?;
    let mut p = Project::blank("Folders");
    let id = p.add_source(&lib, "Intro", false, 60)?;
    let scene = std::slice::from_ref(&id);
    let first = p.organize(
        &id,
        Request {
            title: "A",
            area: "scenes",
            action: "create",
            members: scene,
            ..Default::default()
        },
    )?;
    let child = p.organize(
        &id,
        Request {
            title: "B",
            area: "scenes",
            action: "create",
            parent: &first,
            ..Default::default()
        },
    )?;
    assert!(
        p.organize(
            &id,
            Request {
                area: "scenes",
                action: "move",
                target: &first,
                parent: &child,
                ..Default::default()
            }
        )
        .is_err()
    );
    assert!(
        p.organize(
            &id,
            Request {
                title: "A",
                area: "sets",
                action: "create",
                members: scene,
                ..Default::default()
            }
        )
        .is_err()
    );
    p.organize(
        &id,
        Request {
            area: "scenes",
            action: "add",
            target: &child,
            members: scene,
            ..Default::default()
        },
    )?;
    p.organize(
        &id,
        Request {
            area: "scenes",
            action: "ungroup",
            target: &child,
            ..Default::default()
        },
    )?;
    assert_eq!(p.collections("scenes").first().context("Parent")?.members, scene);
    Ok(())
}

#[test]
#[ignore = "Requires a hardware adapter"]
fn feather_is_inward_and_ring_has_physical_thickness() -> Result<()> {
    let lib = Catalog::load()?;
    let mut p = Project::blank("Masks");
    let id = p.add_source(&lib, "Frame", false, 60)?;
    let mut glow = lib.create("ellipse", "Feathered", 60)?;
    let key = glow.id.clone();
    for (name, value) in [
        ("width", 1.6),
        ("height", 1.6),
        ("x", 0.),
        ("y", 0.),
        ("r", 1.),
        ("g", 1.),
        ("b", 1.),
        ("opacity", 1.),
        ("round", 1.),
        ("feather", 1.),
        ("thickness", 1.),
    ] {
        glow.set(name, 0, value)?;
    }
    p.source_mut(&id)?.insert(glow);
    let mut r = Renderer::new(Gpu::headless()?)?;
    let mut draw = |p: &Project| -> Result<image::RgbaImage> {
        let view = View::new(p, p.source(&id).context("Scene")?, Path::new("."), 0, [400, 240]);
        let pic = r.render(&view)?;
        ensure!(pic.warnings.is_empty(), "{:?}", pic.warnings);
        r.gpu.pixels(&pic.texture)
    };
    let pic = draw(&p)?;
    let bg = pic.get_pixel(2, 2)[0];
    let red = |x, y| pic.get_pixel(x, y)[0];
    ensure!(
        red(200, 120) > 240 && red(248, 120) > bg.saturating_add(48),
        "Invalid gradient"
    );
    ensure!(
        red(293, 120).abs_diff(bg) < 5 && red(272, 192).abs_diff(bg) < 2,
        "Feather exposed the layer rectangle"
    );
    let glow = p.source_mut(&id)?.layer_mut(&key)?;
    glow.set("round", 0, 0.)?;
    glow.set("feather", 0, 0.)?;
    glow.set("width", 0, 3.2)?;
    glow.set("thickness", 0, 0.25)?;
    let pic = draw(&p)?;
    // 25% of the short radius is 24 pixels at either end of this oval.
    for (x, y, inside) in [
        (380, 120, true),
        (200, 204, true),
        (357, 120, false),
        (200, 181, false),
        (200, 120, false),
    ] {
        let v = pic.get_pixel(x, y)[0];
        ensure!(
            if inside { v > 240 } else { v.abs_diff(bg) < 2 },
            "Unexpected coverage at {x},{y}: {v}"
        );
    }
    Ok(())
}

#[test]
#[ignore = "Requires a hardware adapter"]
fn focus_keys_move_sharp_plane_and_preserve_alpha() -> Result<()> {
    let lib = Catalog::load()?;
    let mut p = Project::blank("Depth of field");
    let id = p.add_source(&lib, "Studio", false, 120)?;
    let sc = p.source_mut(&id)?;
    let mut camera = lib.create("camera", "Camera", 120)?;
    for (k, v) in [
        ("x", 0.),
        ("y", 0.),
        ("z", -4.),
        ("aimX", 0.),
        ("aimY", 0.),
        ("aimZ", 0.),
        ("fov", 45.),
        ("backgroundMode", 1.),
        ("focusRange", 0.02),
    ] {
        camera.set(k, 0, v)?;
    }
    for (t, v) in [(0, 0.), (30, 48.), (60, 48.), (90, 48.)] {
        camera.prop_mut("defocus")?.set(t, v, true)?;
    }
    for (t, v) in [(0, 0.), (30, 0.), (60, 8.), (90, 4.)] {
        camera.prop_mut("focusDistance")?.set(t, v, true)?;
    }
    sc.insert(camera);
    let output = sc.output().context("Output missing")?.id.clone();
    sc.layer_mut(&output)?.set("backgroundAlpha", 0, 0.)?;
    for (name, x, z, w) in [("Near", -1.25, 0., 1.), ("Far", 2.5, 4., 2.)] {
        let mut card = lib.create("cube", name, 120)?;
        for (k, v) in [
            ("x", x),
            ("y", 0.),
            ("z", z),
            ("sizeX", w),
            ("sizeY", w),
            ("sizeZ", 0.02),
        ] {
            card.set(k, 0, v)?;
        }
        sc.insert(card);
    }
    let mut renderer = Renderer::new(Gpu::headless()?)?;
    let mut sample = |t| -> Result<(usize, usize)> {
        let view = View::new(
            &p,
            p.source(&id).context("Source missing")?,
            Path::new("."),
            t,
            [480, 270],
        );
        let render = renderer.render(&view)?;
        ensure!(render.warnings.is_empty(), "{:?}", render.warnings);
        let pic = renderer.gpu.pixels(&render.texture)?;
        let count = |x| {
            pic.view(x, 0, 240, 270)
                .pixels()
                .filter(|(_, _, v)| (12..244).contains(&v[3]))
                .count()
        };
        Ok((count(0), count(240)))
    };
    use image::GenericImageView;
    let clear = sample(0)?;
    let at_target = sample(30)?;
    let far = sample(60)?;
    ensure!(
        at_target.0 == clear.0 && at_target.1 > clear.1 + 120,
        "Focus at aim: {at_target:?}, baseline {clear:?}"
    );
    ensure!(
        far.0 > clear.0 + 120 && far.1 == clear.1,
        "Focus on far object: {far:?}, baseline {clear:?}"
    );
    assert_eq!(sample(90)?, at_target);
    assert_eq!(sample(0)?, clear);
    Ok(())
}
