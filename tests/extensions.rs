// SPDX-License-Identifier: MPL-2.0
use anyhow::{Context, Result};
use rekala_studio::{extensions, geometry::Geometry, media, model::*};
use serde_json::json;
use std::sync::Arc;

#[test]
fn approved_callback() -> Result<()> {
    let folder = tempfile::tempdir()?;
    let mut p = Project::blank("Scripts");
    let mut callbacks = extensions::Callback::default();
    for kind in ["3d", "2d", "effect", "transition"] {
        let file = extensions::template(kind)?;
        let mut info = extensions::metadata(&file)?;
        let path = format!("object_{kind}.py");
        let local = folder.path().join(&path);
        std::fs::copy(file, &local)?;
        info["id"] = json!(kind);
        info["path"] = json!(path);
        info["hash"] = json!(media::digest(&local)?);
        p.assets.push(Arc::new(info.clone()));
        let mut args = json!({});
        for param in arr(&info, "parameters") {
            args[s(param, "id")] = param["start"].clone();
        }
        let query = json!({"w":240,"h":144,"t":0.5,"args":args});
        let data = || {
            vec![
                vec![255u8; 240 * 144 * 4];
                match kind {
                    "transition" => 2,
                    "effect" => 1,
                    _ => 0,
                }
            ]
        };
        assert!(
            callbacks
                .run(&p, folder.path(), kind, query.clone(), data())
                .is_err()
        );
        p.grants.approve(folder.path(), &info)?;
        let result = callbacks.run(&p, folder.path(), kind, query.clone(), data())?;
        if kind == "3d" {
            let mesh = Geometry::packed(&result, false)?;
            assert!(mesh.parts.first().context("Geometry missing")?.vertices.len() > 20);
        } else {
            assert_eq!(result.len(), 240 * 144 * 4);
        }
        std::fs::write(&local, "# changed")?;
        assert!(callbacks.run(&p, folder.path(), kind, query, data()).is_err());
    }
    Ok(())
}

#[test]
fn same_path_same_time_script_needs_new_approval() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path();
    let file = root.join("effect.py");
    std::fs::write(&file, b"level = 1\n")?;
    let stamp = file.metadata()?.modified()?;
    let doc = Project::blank("Review");
    let old = json!({"kind":"script","gpu":false,"path":"effect.py","hash":media::digest(&file)?});
    doc.grants.approve(root, &old)?;
    extensions::check(&doc, root, &old)?;
    assert!(!doc.grants.withdraw_changed(root, &old));
    std::fs::write(&file, b"level = 2\n")?;
    std::fs::File::options()
        .write(true)
        .open(&file)?
        .set_modified(stamp)?;
    let mut new = old.clone();
    new["hash"] = json!(media::digest(&file)?);
    // Both the stale document and a reload with the correct new digest must fail.
    assert!(extensions::check(&doc, root, &old).is_err());
    assert!(extensions::check(&doc, root, &new).is_err());
    assert!(doc.grants.withdraw_changed(root, &old));
    assert!(!doc.grants.allowed(root, &old));
    assert!(doc.grants.approve(root, &old).is_err());
    doc.grants.approve(root, &new)?;
    assert!(!doc.grants.withdraw_changed(root, &old));
    extensions::check(&doc, root, &new)?;
    std::fs::remove_file(&file)?;
    assert!(doc.grants.withdraw_changed(root, &new));
    Ok(())
}

#[test]
fn file_review_is_atomic() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let sample = |name: &str| -> Result<serde_json::Value> {
        let file = root.join(name);
        std::fs::write(&file, b"# content\n")?;
        Ok(json!({"kind":"script","gpu":false,"path":name,"hash":media::digest(&file)?}))
    };
    let first = sample("one.py")?;
    let second = sample("two.py")?;
    let grants = extensions::Grants::default();
    grants.approve(root, &first)?;
    std::fs::write(root.join("two.py"), b"# edited\n")?;
    assert!(
        grants
            .apply_review(root, [(&first, false), (&second, true)])
            .is_err()
    );
    assert!(grants.allowed(root, &first));
    assert!(!grants.allowed(root, &second));
    grants.clear();
    assert!(
        grants
            .apply_review(root, [(&first, true), (&second, true)])
            .is_err()
    );
    assert!(!grants.allowed(root, &first));
    let updated = sample("two.py")?;
    grants.apply_review(root, [(&first, true), (&updated, true)])?;
    assert!(grants.allowed(root, &first) && grants.allowed(root, &updated));
    std::fs::remove_file(root.join("one.py"))?;
    grants.apply_review(root, [(&first, false)])?;
    assert!(!grants.allowed(root, &first));
    assert!(grants.allowed(root, &updated));
    Ok(())
}

#[test]
fn scripted_properties_survive_typing_roundtrip_and_reload() -> Result<()> {
    use rekala_studio::{
        documents::{apply, read_scene},
        editor::Editor,
    };
    let dir = tempfile::tempdir()?;
    let mut e = Editor::empty(Arc::new(Catalog::load()?));
    e.create(dir.path(), "Controls")?;
    let path = dir.path().join("controls.py");
    let body = |params: &serde_json::Value| {
        format!(
            "# coding: utf-8\n# rekala: {}\nraise RuntimeError('Inspection must never execute a script')\n",
            json!({"kind":"2d","parameters":params})
        )
    };
    let mut params = json!([
        {"kind":"text","id":"word","default":"Ink"},
        {"kind":"choice","id":"side","options":["Left","Right"],"default":1},
        {"kind":"toggle","id":"show","default":true},
        {"kind":"angle","id":"lean","default":-10,"min":-30,"max":30,"step":0.25}
    ]);
    std::fs::write(&path, body(&params))?;
    let root = e.root.clone();
    let id = e.edit("Import", |p, _, _| p.import_asset(&path, &root))?;
    let layer = e.place_asset(&id, 0, false)?;
    let row = e.scene()?.layer(&layer).context("Placed script")?;
    assert_eq!(row.text("param_word"), "Ink");
    assert_eq!(row.prop("param_side").context("Choice")?.max, 1.);
    assert_eq!(row.v("param_show", 0, 0.), 1.);
    assert_eq!(row.prop("param_lean").context("Angle")?.step, 0.25);
    e.save()?;
    e.type_text(&layer, "param_word", "A")?;
    e.type_text(&layer, "param_word", "A title")?;
    e.undo()?;
    assert!(!e.dirty());
    e.redo()?;
    e.save()?;
    e.type_text(&layer, "param_word", "A title 2")?;
    e.undo()?;
    assert!(!e.dirty());
    assert!(e.type_text(&layer, "param_word", "one\ntwo").is_err());
    assert!(e.toggle(&layer, "param_word").is_err());
    e.toggle(&layer, "param_lean")?;
    e.seek(12);
    e.set_value(&layer, "param_lean", 26., false)?;
    let plan = read_scene(&e.project, &e.focus.source, "test", "full", "")?["document"].clone();
    let result = apply(&e.project, &e.lib, &root, &plan, false)?;
    assert!(result.changes.is_empty(), "{:?}", result.changes);
    let file = root.join(s(e.project.asset(&id).context("Script asset")?, "path"));
    let before = e.project.clone();
    params[3]["max"] = json!(20.);
    std::fs::write(&file, body(&params))?;
    assert!(e.reload_asset(&id).is_err());
    params[3]["max"] = json!(80.);
    let mut shorter = params.clone();
    shorter.as_array_mut().context("Parameter list")?.remove(0);
    std::fs::write(&file, body(&shorter))?;
    assert!(e.reload_asset(&id).is_err());
    assert!(e.project == before);
    params[0]["label"] = json!("Title");
    std::fs::write(&file, body(&params))?;
    e.reload_asset(&id)?;
    e.save()?;
    e.open(&root)?;
    let row = e.scene()?.layer(&layer).context("Reopened script")?;
    assert_eq!(row.text("param_word"), "A title");
    assert_eq!(row.prop("param_word").context("Title")?.label, "Title");
    assert_eq!(row.v("param_lean", 12, 0.), 26.);
    Ok(())
}
#[test]
fn packed_rejects_short_data() {
    assert!(Geometry::packed(&[0u8; 36], true).is_err());
}
#[test]
#[ignore = "Requires a local FBX test file"]
fn fbx_asset() -> Result<()> {
    let file = std::env::var_os("REKALA_STUDIO_FBX_TEST").context("Missing FBX test path")?;
    let model = Geometry::load(std::path::Path::new(&file))?;
    assert!(!model.parts.is_empty());
    println!(
        "{} parts, {} joints, {} expressions",
        model.parts.len(),
        model.rig.names.len(),
        model.rig.morphs.len()
    );
    Ok(())
}

use anyhow::ensure;
use glam::Vec3;
use rekala_studio::{
    geometry::Lens,
    gpu::Gpu,
    render::{Renderer, View},
};
#[test]
#[ignore = "Local rigged FBX and GPU"]
fn fbx_bones_deform() -> Result<()> {
    let file = std::env::var_os("REKALA_STUDIO_FBX_TEST").context("Missing FBX test path")?;
    let path = std::path::Path::new(&file);
    let folder = tempfile::tempdir()?;
    let root = folder.path();
    let lib = Catalog::load()?;
    let mut p = Project::blank("Rig");
    let id = p.add_source(&lib, "Shot", false, 60)?;
    let a = p.import_asset(path, root)?;
    let mesh = Geometry::load(path)?;
    let obj = p.create_layer(&lib, p.source(&id).context("Scene")?, "model", "Actor", &a, "")?;
    let oid = obj.id.clone();
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = -lo;
    let pose = mesh.rig.sample(&obj, 0);
    for part in &mesh.parts {
        let Some(skin) = &part.skin else { continue };
        let m = skin.pick_mesh(part, &pose)?;
        lo = lo.min(m.min);
        hi = hi.max(m.max);
    }
    let center = (lo + hi) * 0.5;
    let size = (hi - lo).length();
    ensure!(center.is_finite() && size > 0., "Invalid rig dimensions");
    let lens = Lens {
        eye: center - Vec3::Z * (size * 1.3),
        target: center,
        ..Default::default()
    };
    let mut render = Renderer::new(Gpu::headless()?)?;
    let mut draw = |doc: &Project| -> Result<image::RgbaImage> {
        let mut v = View::new(doc, doc.source(&id).context("Scene")?, root, 0, [400, 360]);
        v.lens = Some(lens);
        let pic = render.render(&v)?;
        ensure!(pic.warnings.is_empty(), "{:?}", pic.warnings);
        render.gpu.pixels(&pic.texture)
    };
    p.source_mut(&id)?.insert(obj);
    let still = draw(&p)?;
    let mut biggest = 0;
    for index in 0..mesh.rig.names.len() {
        let k = format!("j{index}rz");
        p.source_mut(&id)?.layer_mut(&oid)?.set(&k, 0, 25.)?;
        let moved = draw(&p)?;
        let count = still.pixels().zip(moved.pixels()).filter(|(a, b)| a != b).count();
        biggest = biggest.max(count);
        p.source_mut(&id)?.layer_mut(&oid)?.set(&k, 0, 0.)?;
        if count > 1000 {
            break;
        }
    }
    println!("Rig rotation changed {biggest} pixels, bounds {lo} {hi}");
    ensure!(biggest > 100, "A rig control failed to affect the GPU pose");
    Ok(())
}

#[test]
#[ignore = "GPU and bundled runtime"]
fn render_extensions() -> Result<()> {
    let folder = tempfile::tempdir()?;
    let root = folder.path();
    let lib = Catalog::load()?;
    let mut p = Project::blank("Extensions");
    let id = p.add_source(&lib, "Shot", false, 60)?;
    let mut r = Renderer::new(Gpu::headless()?)?;
    let mut draw = |doc: &Project| -> Result<image::RgbaImage> {
        let v = View::new(doc, doc.source(&id).context("Scene")?, root, 0, [256, 144]);
        let pic = r.render(&v)?;
        ensure!(pic.warnings.is_empty(), "{:?}", pic.warnings);
        r.gpu.pixels(&pic.texture)
    };
    let sc = p.source_mut(&id)?;
    let mut card = lib.create("solid", "Red", 60)?;
    let oid = card.id.clone();
    for (k, v) in [
        ("width", 4.),
        ("height", 2.),
        ("x", 0.),
        ("y", 0.),
        ("r", 1.),
        ("g", 0.),
        ("b", 0.),
    ] {
        card.set(k, 0, v)?;
    }
    sc.insert(card);
    for (name, table) in [
        ("1d", "LUT_1D_SIZE 2\n1 1 1\n0 0 0\n"),
        (
            "3d",
            "LUT_3D_SIZE 2\n0 0 0\n0 1 1\n0 0 0\n1 1 1\n0 0 0\n1 1 1\n0 0 0\n1 1 1\n",
        ),
    ] {
        let path = root.join(format!("{name}.cube"));
        std::fs::write(&path, table)?;
        let a = p.import_asset(&path, root)?;
        let fx = p.effect_layer(&lib, &a, &oid, 60)?;
        let fxid = fx.id.clone();
        p.source_mut(&id)?.layers.push(Arc::new(fx));
        let out = draw(&p)?;
        let c = out.get_pixel(128, 72);
        ensure!(
            c[0] < 5 && c[1] > 250 && c[2] > 250,
            "LUT {name} expected cyan, got {c:?}"
        );
        p.source_mut(&id)?.layer_mut(&fxid)?.set("strength", 0, 0.)?;
        let out = draw(&p)?;
        ensure!(
            out.get_pixel(128, 72)[0] > 250,
            "Zero strength altered the source"
        );
    }
    let mut cam = lib.create("camera", "Camera", 60)?;
    for (k, v) in [
        ("x", 0.),
        ("y", 0.),
        ("z", -2.),
        ("aimX", 0.),
        ("aimY", 0.),
        ("aimZ", 0.),
        ("fov", 45.),
    ] {
        cam.set(k, 0, v)?;
    }
    p.source_mut(&id)?.insert(cam);
    for kind in ["3d", "2d", "effect"] {
        let file = extensions::template(kind)?;
        let a = p.import_asset(&file, root)?;
        let row = if kind == "effect" {
            let sc = p.source(&id).context("Scene")?;
            p.effect_layer(&lib, &a, &sc.output().context("Output")?.id, 60)?
        } else {
            p.create_layer(&lib, p.source(&id).context("Scene")?, "script", "Test", &a, "")?
        };
        let before = draw(&p)?;
        p.source_mut(&id)?.insert(row);
        ensure!(draw(&p).is_err(), "An unapproved script was evaluated");
        p.grants.approve(root, p.asset(&a).context("Script")?)?;
        let after = draw(&p)?;
        ensure!(before != after, "No image change from {kind}");
        ensure!(draw(&p)? == after, "Non deterministic script");
        p.grants.revoke(root, p.asset(&a).context("Script")?);
        ensure!(draw(&p).is_err(), "Cached output after revoke");
        p.grants.approve(root, p.asset(&a).context("Script")?)?;
    }
    Ok(())
}
