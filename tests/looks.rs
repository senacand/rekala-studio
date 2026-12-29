// SPDX-License-Identifier: MPL-2.0
use anyhow::{Context, Result, ensure};
use image::RgbaImage;
use rekala_studio::{
    gpu::Gpu,
    material::portable,
    model::*,
    render::{Renderer, View},
    timeline::Cut,
};
use std::path::Path;

#[test]
fn author_diagnostics() -> Result<()> {
    let root = tempfile::tempdir()?;
    let mut doc = Project::blank("Look dev");
    for kind in ["effect", "surface", "world", "2d", "transition"] {
        let id = doc.create_look(root.path(), kind, kind)?;
        let asset = doc.asset(&id).context("Look")?;
        ensure!(b(asset, "gpu") && s(asset, "scriptType") == kind);
        ensure!(arr(asset, "parameters").len() == 3);
        ensure!(doc.create_look(root.path(), kind, kind).is_err());
    }
    ensure!(doc.create_look(root.path(), "3d", "A").is_err());
    ensure!(doc.create_look(root.path(), "world", "../World").is_err());
    let bad = "// rekala: {\"kind\":\"2d\"}\nfn shade(uv:vec2f)->vec4f {return unknown;}";
    let msg = portable::manifest(bad)
        .err()
        .context("Accepted a broken shader")?
        .to_string();
    ensure!(
        msg.contains("unknown") && msg.contains(":2:"),
        "Missing source location {msg}"
    );
    let bad = "// rekala: {\"kind\":\"world\",\"parameters\":[{\"id\":\"2)\"}]}\n";
    ensure!(portable::manifest(bad).is_err());
    let source = "// rekala: {\"kind\":\"effect\"}\nfn shade(uv:vec2f)->vec4f {return vec4f(subject(uv));}";
    ensure!(b(&portable::manifest(source)?, "subjectMatte"));
    Ok(())
}

#[test]
#[ignore = "Requires a hardware adapter"]
fn canvas_plane_is_editor_only() -> Result<()> {
    use rekala_studio::geometry::Lens;
    let lib = Catalog::load()?;
    let mut r = Renderer::new(Gpu::headless()?)?;
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let mut doc = Project::blank("Camera reference");
    let id = doc.add_source(&lib, "Space", false, 100)?;
    let mut cam = lib.create("camera", "View", 100)?;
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
    let lens = Lens::from_layer(&cam, 0);
    let mut logo = lib.create("solid", "Logo", 100)?;
    for (k, v) in [
        ("x", 0.),
        ("y", 0.),
        ("width", 2.),
        ("height", 1.),
        ("r", 1.),
        ("g", 0.),
        ("b", 0.),
    ] {
        logo.set(k, 0, v)?;
    }
    let logo_id = logo.id.clone();
    let sc = doc.source_mut(&id)?;
    sc.insert(cam);
    sc.insert(logo);
    let original = paint(&mut r, &doc, &id, dir, 0)?;
    let mut view = View::new(&doc, doc.source(&id).context("scene")?, dir, 0, [288, 162]);
    view.lens = Some(lens);
    let clean = r.render(&view)?;
    ensure!(clean.sheet.is_none() && clean.items.is_empty());
    view.canvas_plane = true;
    let ref_view = r.render(&view)?;
    ensure!(
        ref_view.sheet.is_some() && ref_view.items.iter().any(|it| it.id == logo_id),
        "Missing 2D hit results"
    );
    let image = r.gpu.pixels(&ref_view.texture)?;
    ensure!(
        changed(&image, &r.gpu.pixels(&clean.texture)?) > 6500,
        "No live canvas visible"
    );
    let px = image.get_pixel(144, 81);
    ensure!(
        px[0] > 210 && px[1] < 35,
        "Plane renders the wrong layer or color {px:?}"
    );
    let after = paint(&mut r, &doc, &id, dir, 0)?;
    ensure!(original == after, "An editor overlay leaked into the camera");
    Ok(())
}
fn paint(r: &mut Renderer, p: &Project, sid: &str, dir: &Path, t: i32) -> Result<RgbaImage> {
    let img = r.render(&View::new(p, p.source(sid).context("Scene")?, dir, t, [288, 162]))?;
    ensure!(img.warnings.is_empty(), "{:?}", img.warnings);
    r.gpu.pixels(&img.texture)
}
fn changed(a: &RgbaImage, b: &RgbaImage) -> usize {
    a.pixels()
        .zip(b.pixels())
        .filter(|(x, y)| x.0.iter().zip(y.0).any(|(q, r)| q.abs_diff(r) > 8))
        .count()
}
#[test]
#[ignore = "Requires a hardware adapter"]
fn native_shaders() -> Result<()> {
    let lib = Catalog::load()?;
    let mut r = Renderer::new(Gpu::headless()?)?;
    let root = tempfile::tempdir()?;
    let dir = root.path();
    let mut p = Project::blank("Look dev");
    let id = p.add_source(&lib, "Stage", false, 180)?;
    let sky = p.create_look(dir, "world", "Dusk")?;
    let paint_id = p.create_look(dir, "surface", "Rim")?;
    let star_id = p.create_look(dir, "2d", "Star")?;
    let fx_id = p.create_look(dir, "effect", "Split")?;
    let join_id = p.create_look(dir, "transition", "Blade")?;
    let mut cam = lib.create("camera", "Camera", 180)?;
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
    let mut ball = lib.create("sphere", "Orb", 180)?;
    let sphere = ball.id.clone();
    for k in ["x", "y", "z"] {
        ball.set(k, 0, 0.)?;
    }
    ball.set_material(p.asset(&paint_id))?;
    let asset = p.asset(&sky).cloned().context("Dusk")?;
    let sc = p.source_mut(&id)?;
    let out = sc.output().context("Output")?.id.clone();
    sc.layer_mut(&out)?.set_material(Some(&asset))?;
    sc.insert(cam);
    sc.insert(ball);
    let before = paint(&mut r, &p, &id, dir, 0)?;
    p.source_mut(&id)?.layer_mut(&out)?.set("material_dusk", 0, 1.)?;
    let after = paint(&mut r, &p, &id, dir, 0)?;
    ensure!(
        changed(&before, &after) > 24000,
        "Sky input did not affect the gradient"
    );
    p.source_mut(&id)?
        .layer_mut(&sphere)?
        .set("material_edge", 0, 0.92)?;
    let obj = paint(&mut r, &p, &id, dir, 0)?;
    ensure!(
        changed(&after, &obj) > 90,
        "Surface parameters did not affect the rim"
    );
    let sc = p.source(&id).context("Scene")?;
    let mut glint = p.create_layer(&lib, sc, "script", "Glint", &star_id, "")?;
    glint.set("height", 0, 2.)?;
    glint.set("width", 0, 3.555)?;
    let glint_id = glint.id.clone();
    p.source_mut(&id)?.insert(glint);
    let over = paint(&mut r, &p, &id, dir, 0)?;
    ensure!(
        changed(&obj, &over) > 240 && changed(&obj, &over) < 18000,
        "Art did not composite with transparent edges"
    );
    let fx = p.effect_layer(&lib, &fx_id, &out, 180)?;
    let fx_layer = fx.id.clone();
    p.source_mut(&id)?.insert(fx);
    let fx_view = paint(&mut r, &p, &id, dir, 0)?;
    ensure!(changed(&over, &fx_view) > 100, "Missing channel offset");
    p.source_mut(&id)?
        .layer_mut(&fx_layer)?
        .set("param_amount", 0, 0.)?;
    let clean = paint(&mut r, &p, &id, dir, 0)?;
    ensure!(changed(&over, &clean) < 20);
    let cut = Cut {
        kind: "script".into(),
        incoming: glint_id,
        asset_id: join_id,
        ..Default::default()
    };
    let cross = p.add_transition(&id, cut, 33)?;
    let left = paint(&mut r, &p, &id, dir, cross.first)?;
    let right = paint(&mut r, &p, &id, dir, cross.last)?;
    let mid = paint(&mut r, &p, &id, dir, (cross.first + cross.last) / 2)?;
    ensure!(
        changed(&left, &obj) < 20
            && changed(&left, &right) > 240
            && changed(&left, &mid) > 100
            && changed(&mid, &right) > 100,
        "Transition endpoints or midpoint are wrong"
    );
    Ok(())
}

/// Compare low-frequency brightness to the gallery previews. This catches
/// disappearing noise layers without depending on exact samples or JPEG edges.
#[test]
#[ignore = "Requires a hardware adapter"]
fn effect_previews_match_bundled_posters() -> Result<()> {
    let mut renderer = Renderer::new(Gpu::headless()?)?;
    for (table, key, poster) in [
        ("effects", "motionBlur", "fx-motionBlur"),
        ("effects", "melt", "fx-melt"),
        ("effects", "fog", "fx-fog"),
        ("effects", "smoke", "fx-smoke"),
        ("transitions", "blaze", "join-blaze"),
    ] {
        let image = renderer.card(table, key, None)?;
        let actual = renderer.gpu.pixels(&image)?;
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("assets/gallery/{poster}.jpg"));
        let reference = image::open(file)?.into_rgba8();
        ensure!(actual.dimensions() == reference.dimensions());
        let reduced =
            |img: &RgbaImage| image::imageops::resize(img, 16, 9, image::imageops::FilterType::Triangle);
        let a = reduced(&actual);
        let b = reduced(&reference);
        let error = a
            .pixels()
            .zip(b.pixels())
            .flat_map(|(x, y)| {
                x.0.into_iter()
                    .zip(y.0)
                    .take(3)
                    .map(|(x, y)| u32::from(x.abs_diff(y)))
            })
            .sum::<u32>();
        let mean = f64::from(error) / (16.0 * 9.0 * 3.0);
        ensure!(
            mean < 3.0,
            "{key} deviates from its poster by {mean:.2} per channel"
        );
        ensure!(
            actual.pixels().any(|p| p[0] < 180),
            "{key} produced a white frame"
        );
    }
    Ok(())
}
