// SPDX-License-Identifier: MPL-2.0
//! Real glTF fixture with two independently addressable mesh regions.
use anyhow::{Context, Result, ensure};
use image::{Rgba, RgbaImage};
use rekala_studio::{documents::*, model::*};
use serde_json::{Value, json};
use std::{fs, io::Cursor, path::Path};

const INK: &str = r#"// rekala: {"kind":"surface","timeDependent":false,"textures":[{"id":"cloth","role":"baseColorTexture"},{"id":"decals","default":"black"}],"parameters":[{"id":"glow","role":"emission","default":0,"min":0,"max":16}]}
fn shade(v:Surface)->vec4f {
    return vec4f(tex_cloth(v.uv).rgb+tex_decals(v.uv).rgb*param_glow(),1.);
}
"#;

fn png(color: [u8; 4]) -> Result<Vec<u8>> {
    let mut out = Cursor::new(vec![]);
    RgbaImage::from_pixel(8, 8, Rgba(color)).write_to(&mut out, image::ImageFormat::Png)?;
    Ok(out.into_inner())
}
fn glb(dir: &Path) -> Result<()> {
    let mut data = vec![];
    for (bottom, top) in [(0f32, 0.92), (0.92, 1.5)] {
        for (x, y) in [
            (-0.53, bottom),
            (0.53, bottom),
            (0.53, top),
            (-0.53, bottom),
            (0.53, top),
            (-0.53, top),
        ] {
            for v in [x, y, 0.] {
                data.extend_from_slice(&v.to_le_bytes());
            }
        }
    }
    for x in [0f32, 0., 1., 0., 1., 1., 0., 0., 1., 1., 0., 1.] {
        data.extend_from_slice(&x.to_le_bytes());
    }
    let green = png([0, 224, 0, 255])?;
    let blue = png([0, 0, 246, 255])?;
    let offset = data.len();
    data.extend(&green);
    let next = data.len().next_multiple_of(4);
    data.resize(next, 0);
    data.extend(&blue);
    data.resize(data.len().next_multiple_of(4), 0);

    let model = json!({
        "asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],"nodes":[{"mesh":0}],
        "meshes":[{"primitives":[
            {"attributes":{"POSITION":0,"TEXCOORD_0":2},"material":0},
            {"attributes":{"POSITION":1,"TEXCOORD_0":2},"material":1}
        ]}],
        "textures":[{"source":0},{"source":1}],
        "images":[{"name":"Original","bufferView":2,"mimeType":"image/png"},{"name":"Spots","bufferView":3,"mimeType":"image/png"}],
        "materials":[
            {"name":"Clothing","doubleSided":true,"pbrMetallicRoughness":{"baseColorTexture":{"index":0},"metallicFactor":0},"emissiveTexture":{"index":1}},
            {"name":"Hair","doubleSided":true,"pbrMetallicRoughness":{"baseColorFactor":[0.8,0.4,0.17,1]}}
        ],
        "buffers":[{"byteLength":data.len()}],
        "bufferViews":[
            {"buffer":0,"byteLength":144},{"buffer":0,"byteOffset":144,"byteLength":48},
            {"buffer":0,"byteOffset":offset,"byteLength":green.len()},{"buffer":0,"byteOffset":next,"byteLength":blue.len()}
        ],
        "accessors":[
            {"bufferView":0,"componentType":5126,"count":6,"type":"VEC3","min":[-0.53,0,0],"max":[0.53,0.92,0]},
            {"bufferView":0,"byteOffset":72,"componentType":5126,"count":6,"type":"VEC3","min":[-0.53,0.92,0],"max":[0.53,1.5,0]},
            {"bufferView":1,"componentType":5126,"count":6,"type":"VEC2"}
        ]
    });
    let mut text = serde_json::to_vec(&model)?;
    text.resize(text.len().next_multiple_of(4), b' ');
    let mut out = b"glTF".to_vec();
    for x in [
        2u32,
        (28 + text.len() + data.len()) as u32,
        text.len() as u32,
        0x4e4f534a,
    ] {
        out.extend(x.to_le_bytes());
    }
    out.extend(text);
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(0x004e4942u32.to_le_bytes());
    out.extend(data);
    fs::write(dir.join("Model.glb"), out)?;
    Ok(())
}

fn pair(dir: &Path) -> Result<Outcome> {
    glb(dir)?;
    fs::write(dir.join("Red.png"), png([245, 0, 0, 255])?)?;
    fs::write(dir.join("Ink.rekalalook"), INK)?;
    let doc = json!({"version":2,
        "assets":{"model":"Model.glb","red":"Red.png","ink":"Ink.rekalalook"},
        "materials":[{"new":"tee","name":"Shared shirt","shader":"toon","values":{"rimStrength":0.18,"emissiveFactor":[1,1,1],"emission":0}}],
        "scenes":[{"new":"shot","name":"Two models","duration":90,"layers":[
            {"new":"cam","kind":"camera","values":{"z":-4,"y":0.8,"aimY":0.8,"fov":31}},
            {"new":"a","kind":"model","name":"First","asset":"@model","values":{"x":-0.68},"materials":{"Clothing":{
                "material":"@tee","textures":{"baseColorTexture":"@red"},
                "values":{"bands":4},"keys":{"emission":[[0,0],[60,1]],"rimColor":[[0,[0.4,0.5,0.6]],[42,[0.2,0.1,1]]]}}}},
            {"new":"b","kind":"model","name":"Second","asset":"@model","values":{"x":0.68},"materials":{"slot0":"@tee"}},
            {"new":"sun","kind":"directional","values":{"rx":47,"ry":19,"intensity":1.2}}
        ]}]
    });
    apply(
        &Project::blank("Shared materials"),
        &Catalog::load()?,
        dir,
        &doc,
        true,
    )
}

fn alias(v: &Value, k: &str) -> Result<String> {
    v[k].as_str()
        .map(str::to_owned)
        .with_context(|| format!("Missing alias {k} in {v}"))
}
fn ids(edit: &Outcome) -> Result<[String; 4]> {
    let sc = alias(&edit.created["sources"], "@shot")?;
    let layers = &edit.created["layers"][&sc];
    Ok([
        sc,
        alias(layers, "@a")?,
        alias(layers, "@b")?,
        alias(&edit.created["materials"], "@tee")?,
    ])
}
fn layer<'a>(p: &'a Project, sc: &str, id: &str) -> Result<&'a Layer> {
    p.source(sc).and_then(|x| x.layer(id)).context("Missing model")
}
fn same(p: &Project, dir: &Path) -> Result<()> {
    let lib = Catalog::load()?;
    for mode in ["index", "structure", "compact", "full", "schema"] {
        let read = read_project(p, "stamp", mode)?;
        let edit = apply(p, &lib, dir, &read["document"], true).with_context(|| format!("reading {mode}"))?;
        ensure!(
            edit.project.as_ref() == p,
            "Round trip changed {mode} {:?}",
            edit.changes
        );
    }
    Ok(())
}
#[test]
fn shared_and_local_survive_switches() -> Result<()> {
    let folder = tempfile::tempdir()?;
    let edit = pair(folder.path())?;
    let [sc, a, b, mat] = ids(&edit)?;
    let red = alias(&edit.created["assets"], "@red")?;
    let ink = alias(&edit.created["assets"], "@ink")?;
    let mut p = edit.project.as_ref().clone();
    let first = layer(&p, &sc, &a)?;
    let slot = p.slot(first, "Clothing")?;
    assert_eq!(slot.id, "slot0");
    assert_eq!(slot.main().context("base map")?.name, "Original");
    assert_eq!(
        slot.textures.get("emissiveTexture").context("emission")?.name,
        "Spots"
    );
    assert_eq!(p.material_usage(&mat).len(), 2);
    assert_eq!(first.slot_material("slot1"), "");
    assert_eq!(first.slot_material("slot0"), mat);
    assert_eq!(
        first.meta["slotBindings"]["slot0"]["textures"]["baseColorTexture"],
        red
    );
    let second = layer(&p, &sc, &b)?.clone();
    assert!(second.prop("mat_0_emission").is_none());
    let keys = first.prop("mat_0_emission").context("emission")?.track.clone();
    assert_eq!(keys.keys.len(), 2);
    same(&p, folder.path())?;
    p.edit_material(&mat, &json!({"shader":ink}))?;
    let first = layer(&p, &sc, &a)?;
    assert!(first.prop("mat_0_emission").is_none());
    assert!(first.prop("mat_0_rimColor_r").is_none());
    assert_eq!(
        first.prop("mat_0_glow").context("remap emission")?.track.keys,
        keys.keys
    );
    assert_eq!(first.meta["slotBindings"]["slot0"]["textures"]["cloth"], red);
    assert_eq!(p.material(&mat)?.values.get("glow"), Some(&json!(0.)));
    let (mut p, _) = Project::decode(p.encode(1)?)?;
    p.edit_material(&mat, &json!({"shader":"toon"}))?;
    let first = layer(&p, &sc, &a)?;
    assert_eq!(
        first
            .prop("mat_0_emission")
            .context("restore emission")?
            .track
            .keys,
        keys.keys
    );
    assert_eq!(
        first
            .prop("mat_0_rimColor_g")
            .context("restore color")?
            .track
            .keys
            .len(),
        2
    );
    assert_eq!(first.v("mat_0_bands", 0, 0.), 4.);
    assert_eq!(
        first.meta["slotBindings"]["slot0"]["textures"]["baseColorTexture"],
        red
    );
    assert_eq!(
        layer(&p, &sc, &b)?.slot_material("slot0"),
        second.slot_material("slot0")
    );
    assert!(layer(&p, &sc, &b)?.prop("mat_0_glow").is_none());
    assert_eq!(p.material(&mat)?.values.get("rimStrength"), Some(&json!(0.18)));
    let independent = p.independent(&sc, &a, "slot0", None)?;
    p.edit_material(&independent, &json!({"values":{"bands":7}}))?;
    assert_eq!(p.material_usage(&mat).len(), 1);
    assert_eq!(p.material_usage(&independent).len(), 1);
    assert!(!p.material(&mat)?.values.contains_key("bands"));
    same(&p, folder.path())?;
    Ok(())
}

#[test]
fn material_failure_is_atomic_and_specific() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let edit = pair(dir.path())?;
    let [sc, a, _, mat] = ids(&edit)?;
    let p = edit.project;
    let lib = Catalog::load()?;
    for (patch, reason) in [
        (json!({"Hat":"@missing"}), "Hat"),
        (json!({"slot0":"@missing"}), "@missing"),
        (json!({"Clothing":{"values":{"bands":17}}}), "bands"),
        (json!({"Clothing":{"keys":{"bands":[[5,2.5]]}}}), "bands"),
        (json!({"slot0":{"textures":{"bad":"white"}}}), "bad"),
        (json!({"slot0":{"textures":{"rimMask":mat}}}), "image asset"),
        (json!({"slot0":"@copy","Clothing":"@copy"}), "twice"),
    ] {
        let doc = json!({"version":2,"materials":[{"new":"copy","copy":mat}],"scenes":[{"source":sc,"layers":[{"id":a,"materials":patch}]}]});
        let error = apply(&p, &lib, dir.path(), &doc, true)
            .err()
            .context("Invalid edit accepted")?;
        ensure!(format!("{error:#}").contains(reason), "Wrong error {error:#}");
        assert_eq!(p.material_usage(&mat).len(), 2);
        assert_eq!(p.assets.len(), 4);
    }
    assert!(!dir.path().join("Assets").exists());
    Ok(())
}

#[test]
#[ignore = "Requires a hardware adapter"]
fn gpu_slot_isolation_and_original_maps() -> Result<()> {
    use rekala_studio::{
        gpu::Gpu,
        render::{Renderer, View},
    };
    let folder = tempfile::tempdir()?;
    let edit = pair(folder.path())?;
    let [sc, a, b, mat] = ids(&edit)?;
    let ink = alias(&edit.created["assets"], "@ink")?;
    let mut p = edit.project.as_ref().clone();
    let mut renderer = Renderer::new(Gpu::headless()?)?;
    let render = |r: &mut Renderer, p: &Project, t: i32, name: &str| -> Result<RgbaImage> {
        let frame = r.render(&View::new(
            p,
            p.source(&sc).context("Scene")?,
            folder.path(),
            t,
            [512, 288],
        ))?;
        ensure!(frame.warnings.is_empty(), "{:?}", frame.warnings);
        let img = r.gpu.pixels(&frame.texture)?;
        if let Some(dir) = std::env::var_os("MV_MATERIAL_CHECK") {
            img.save(Path::new(&dir).join(format!("{name}.png")))?;
        }
        Ok(img)
    };
    let start = render(&mut renderer, &p, 0, "initial")?;
    let end = render(&mut renderer, &p, 60, "animated")?;
    let changed = |x: &RgbaImage, y: &RgbaImage, offset: u32| {
        x.enumerate_pixels()
            .filter(|(i, j, c)| {
                *i >= offset
                    && *i < offset + 256
                    && c.0
                        .iter()
                        .zip(y.get_pixel(*i, *j).0)
                        .any(|(a, b)| a.abs_diff(b) > 4)
            })
            .count()
    };
    let counts = [0, 256].map(|x| changed(&start, &end, x));
    ensure!(
        counts.contains(&0) && counts.iter().any(|v| *v > 2000),
        "One model should emit blue light {counts:?}"
    );
    ensure!(
        renderer.loads.embedded == 2,
        "Original color and emission maps should be uploaded once"
    );
    let colors = |img: &RgbaImage| {
        [
            img.pixels().filter(|p| p[0] > 30 && p[1] < 5 && p[2] < 5).count(),
            img.pixels().filter(|p| p[1] > 30 && p[0] < 5 && p[2] < 5).count(),
        ]
    };
    ensure!(
        colors(&start).iter().all(|count| *count > 1400),
        "Expected red and green materials {:?}",
        colors(&start)
    );
    p.edit_material(&mat, &json!({"shader":ink}))?;
    let custom = render(&mut renderer, &p, 60, "custom")?;
    ensure!(
        colors(&custom).iter().all(|count| *count > 1400),
        "Missing custom maps {:?}",
        colors(&custom)
    );
    p.edit_material(&mat, &json!({"shader":"toon"}))?;
    let restored = render(&mut renderer, &p, 60, "restored")?;
    ensure!(end == restored, "Shader round trip changed pixels");
    p.edit_material(&mat, &json!({"shader":"lit"}))?;
    render(&mut renderer, &p, 60, "lit")?;
    p.edit_material(&mat, &json!({"shader":"unlit"}))?;
    render(&mut renderer, &p, 60, "unlit")?;
    let own = p.independent(&sc, &a, "Clothing", None)?;
    p.edit_material(&own, &json!({"values":{"baseColorFactor":[0,0,1,1]}}))?;
    let single = render(&mut renderer, &p, 60, "independent")?;
    assert_eq!(p.material_usage(&mat).len(), 1);
    ensure!(
        colors(&single)[0] == 0 && colors(&single)[1] > 1400,
        "Changing one material leaked to another"
    );
    p.assign_slot(&sc, &a, "Clothing", "")?;
    p.assign_slot(&sc, &b, "Clothing", "")?;
    render(&mut renderer, &p, 60, "unassigned")?;
    ensure!(
        renderer.loads.models == 1,
        "Material-only edits must keep mesh buffers resident"
    );
    Ok(())
}

#[test]
fn previous_material_sidecars_keep_their_path_and_edit_protection() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let edit = pair(dir.path())?;
    let [_, _, _, id] = ids(&edit)?;
    let mut project = edit.project.as_ref().clone();
    let old = format!("Assets/Materials/{id}.mvmat");
    for item in &mut project.assets {
        if s(item, "id") == id {
            std::sync::Arc::make_mut(item)["path"] = json!(old);
        }
    }
    let file = dir.path().join("Cast.mvstudio");
    project.save(&file, 1)?;
    let sidecar = dir.path().join(&old);
    let bytes = fs::read(&sidecar)?;
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes)?["format"],
        "MV Studio Material"
    );
    let (mut restored, _) = Project::open(&file)?;
    restored.save(&file, 2)?;
    assert_eq!(fs::read(&sidecar)?, bytes);
    restored.edit_material(&id, &json!({"values":{"rimStrength":0.5}}))?;
    restored.save(&file, 3)?;
    assert!(!sidecar.with_extension("rekalamat").exists());
    assert_ne!(fs::read(&sidecar)?, bytes);
    fs::write(&sidecar, b"edited outside the application")?;
    assert!(restored.save(&file, 4).is_err());
    assert_eq!(Project::open(&file)?.1, 3);
    Ok(())
}

#[test]
fn sidecar_follows_save_and_imports_without_overwriting() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let edit = pair(dir.path())?;
    let [sc, _, _, id] = ids(&edit)?;
    let mut p = edit.project.as_ref().clone();
    let red = alias(&edit.created["assets"], "@red")?;
    let ink = alias(&edit.created["assets"], "@ink")?;
    let path = dir.path().join("Surfaces.rekala");
    let file = dir.path().join(s(p.asset(&id).context("asset")?, "path"));
    p.edit_material(&id, &json!({"shader":ink,"textures":{"cloth":red}}))?;
    assert!(p.forget(&ink).is_err());
    assert!(p.forget(&red).is_err());
    assert!(p.forget(&id).is_err());
    assert!(!file.exists());
    p.save(&path, 1)?;
    let old = fs::read(&file)?;
    let (mut p, _) = Project::open(&path)?;
    p.edit_material(&id, &json!({"values":{"glow":4.0}}))?;
    p.save(&path, 2)?;
    assert_ne!(fs::read(&file)?, old);
    let (p, rev) = Project::open(&path)?;
    assert_eq!(rev, 2);
    assert_eq!(p.material_usage(&id).len(), 2);
    let destination = tempfile::tempdir()?;
    let root = destination.path();
    let mut copy = Project::blank("Copy");
    let missing = copy.import_asset(&file, root);
    ensure!(
        missing.is_err() && copy.assets.is_empty(),
        "Do not accept dangling material references"
    );
    let red2 = copy.import_asset(&dir.path().join("Red.png"), root)?;
    let ink2 = copy.import_asset(&dir.path().join("Ink.rekalalook"), root)?;
    let other = copy.import_asset(&file, root)?;
    let material = copy.material(&other)?;
    assert_ne!(id, other);
    assert_eq!(material.shader, ink2);
    assert_eq!(material.textures.get("cloth"), Some(&red2));
    assert_eq!(material.values.get("glow"), Some(&json!(4.0)));
    assert!(p.source(&sc).is_some());
    let mut v: Value = serde_json::from_slice(&old)?;
    v["name"] = json!("User changes");
    fs::write(&file, serde_json::to_vec(&v)?)?;
    assert!(p.save(&path, 3).is_err());
    assert_eq!(Project::open(&path)?.1, 2);
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(&file)?)?["name"],
        "User changes"
    );
    Ok(())
}
#[test]
fn unsaved_material_package_remaps_active_and_retained_assets() -> Result<()> {
    use rekala_studio::{
        editor::Editor,
        packages::{self, Bundle, Choice, Transfers},
    };
    use std::{
        sync::Arc,
        time::{Duration, Instant},
    };
    let complete = |jobs: &mut Transfers, editor: &mut Editor| -> Result<Value> {
        let begin = Instant::now();
        while jobs.active() {
            jobs.poll(editor);
            ensure!(
                begin.elapsed() < Duration::from_secs(10),
                "Stalled package transfer"
            );
            std::thread::yield_now();
        }
        ensure!(jobs.result["state"] == "done", "Transfer failed {}", jobs.result);
        Ok(jobs.result.clone())
    };
    let dir = tempfile::tempdir()?;
    let mut e = Editor::empty(Arc::new(Catalog::load()?));
    e.create(dir.path(), "Source")?;
    let edit = pair(&e.root)?;
    let [sc, a, _, mat] = ids(&edit)?;
    let red = alias(&edit.created["assets"], "@red")?;
    let ink = alias(&edit.created["assets"], "@ink")?;
    let mut p = edit.project.as_ref().clone();
    p.edit_material(&mat, &json!({"shader":ink,"textures":{"decals":red}}))?;
    p.edit_material(&mat, &json!({"shader":"toon"}))?;
    e.project = Arc::new(p);
    let roots = Choice {
        sources: vec![sc.clone()],
        assets: vec![],
    };
    let package = Bundle::from_project(&e.project, &e.root, &roots, &e.lib)?;
    let name = dir.path().join("Merged.rekalapackage");
    let mut jobs = Transfers::default();
    jobs.launch_export(&e, package, name.clone())?;
    complete(&mut jobs, &mut e)?;
    assert!(name.exists());
    let mut dest = Editor::empty(e.lib.clone());
    dest.create(dir.path(), "Destination")?;
    let index = packages::inspect(&name, &Choice::default(), &dest.lib)?;
    jobs.launch_import(&dest, index, name)?;
    let result = complete(&mut jobs, &mut dest)?;
    let asset = |k: &str| result["assets"][k].as_str().context("Imported mapping");
    let m = asset(&mat)?;
    assert_ne!(mat, m);
    let ink2 = asset(&ink)?;
    let red2 = asset(&red)?;
    assert_eq!(dest.project.material_usage(m).len(), 2);
    let source = result["sources"][&sc].as_str().context("Imported scene")?;
    let shot = dest.project.source(source).context("Merged shot")?;
    let first = shot
        .layers
        .iter()
        .find(|l| l.name == "First")
        .context("Merged model")?;
    assert_ne!(first.id, a);
    assert_eq!(first.slot_material("slot0"), m);
    assert_eq!(
        first.meta["slotBindings"]["slot0"]["textures"]["baseColorTexture"],
        red2
    );
    assert_eq!(
        first
            .prop("mat_0_rimColor_b")
            .context("Animated color")?
            .track
            .keys
            .len(),
        2
    );
    let mut check = dest.project.as_ref().clone();
    check.edit_material(m, &json!({"shader":ink2}))?;
    assert_eq!(
        check.material(m)?.textures.get("decals").map(String::as_str),
        Some(red2)
    );
    assert_eq!(
        layer(&check, source, &first.id)?
            .prop("mat_0_glow")
            .context("Remapped emission")?
            .track
            .keys
            .len(),
        2
    );
    check.validate()?;
    dest.save()?;
    let saved = dest
        .root
        .join(s(dest.project.asset(m).context("Imported material")?, "path"));
    assert!(saved.exists());
    Ok(())
}

#[test]
fn older_project_discovers_slots_without_editing_model() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let edit = pair(dir.path())?;
    let [sc, a, b, _] = ids(&edit)?;
    let mut p = edit.project.as_ref().clone();
    p.assign_slot(&sc, &a, "Clothing", "")?;
    p.assign_slot(&sc, &b, "Clothing", "")?;
    let model = alias(&edit.created["assets"], "@model")?;
    let mut source = p.encode(3)?;
    let asset = source["sequence"]["library"]
        .as_array_mut()
        .and_then(|a| a.iter_mut().find(|x| x["id"] == model))
        .context("Model")?;
    asset
        .as_object_mut()
        .context("Model asset")?
        .remove("materialSlots");
    let file = dir.path().join("Old.rekala");
    let bytes = serde_json::to_vec(&source)?;
    fs::write(&file, &bytes)?;
    let (p, _) = Project::open(&file)?;
    assert_eq!(p.slot(layer(&p, &sc, &a)?, "Hair")?.id, "slot1");
    assert_eq!(fs::read(file)?, bytes);
    Ok(())
}

#[test]
fn narrower_shader_does_not_discard_a_wider_value_or_its_animation() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let edit = pair(dir.path())?;
    let [source, a, _, mat] = ids(&edit)?;
    let mut p = edit.project.as_ref().clone();
    let short = dir.path().join("Short.rekalalook");
    fs::write(&short, INK.replace(r#""max":16"#, r#""max":0.4"#))?;
    let narrow = p.import_asset(&short, dir.path())?;
    p.edit_material(&mat, &json!({"values":{"emission":2.75}}))?;
    let before = layer(&p, &source, &a)?
        .prop("mat_0_emission")
        .context("Missing strength")?
        .track
        .clone();
    p.edit_material(&mat, &json!({"shader":narrow}))?;
    assert!(layer(&p, &source, &a)?.prop("mat_0_glow").is_none());
    p.edit_material(&mat, &json!({"shader":"toon"}))?;
    assert_eq!(p.material(&mat)?.values["emission"], json!(2.75));
    assert_eq!(
        layer(&p, &source, &a)?
            .prop("mat_0_emission")
            .context("Missing restored control")?
            .track,
        before
    );
    p.validate()
}

#[test]
fn reload_updates_active_and_inactive_shader_inputs_as_one_edit() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let edit = pair(dir.path())?;
    let [sc, a, _, mat] = ids(&edit)?;
    let ink = alias(&edit.created["assets"], "@ink")?;
    let red = alias(&edit.created["assets"], "@red")?;
    let mut p = edit.project.as_ref().clone();
    p.edit_material(&mat, &json!({"shader":ink,"values":{"glow":0.25}}))?;
    let file = resolve(dir.path(), s(p.asset(&ink).context("look")?, "path"))?;
    let next = INK
        .replace("glow", "shimmer")
        .replace("cloth", "pattern")
        .replace("\"max\":16", "\"max\":3");
    fs::write(&file, &next)?;
    p.reload(dir.path(), &ink)?;
    let l = layer(&p, &sc, &a)?;
    ensure!(l.prop("mat_0_glow").is_none(), "outdated property");
    let t = l.prop("mat_0_shimmer").context("renamed control")?;
    assert_eq!(t.track.keys.len(), 2);
    assert_eq!(t.max, 3.);
    assert_eq!(t.track.id, format!("{a}.mat_0_shimmer"));
    assert_eq!(l.meta["slotBindings"]["slot0"]["textures"]["pattern"], red);
    assert_eq!(p.material(&mat)?.values.get("shimmer"), Some(&json!(0.25)));
    let saved = p.encode(1)?;
    fs::write(&file, next.replace("\"max\":3", "\"max\":0.5"))?;
    ensure!(p.reload(dir.path(), &ink).is_err(), "would have erased a key");
    assert_eq!(p.encode(1)?, saved);
    fs::write(
        &file,
        next.replace("baseColorTexture", "occlusionTexture")
            .replace("pattern", "occlusion"),
    )?;
    ensure!(p.reload(dir.path(), &ink).is_err(), "would have lost the binding");
    assert_eq!(p.encode(1)?, saved);
    p.edit_material(&mat, &json!({"shader":"toon"}))?;
    fs::write(&file, INK)?;
    p.reload(dir.path(), &ink)?;
    let r = layer(&p, &sc, &a)?.binding("slot0")?.context("slot")?;
    assert_eq!(
        r.retained
            .get(&ink)
            .context("history")?
            .tracks
            .get("glow")
            .context("original key")?
            .first()
            .context("scalar")?
            .keys
            .len(),
        2
    );
    p.edit_material(&mat, &json!({"shader":ink}))?;
    assert_eq!(
        layer(&p, &sc, &a)?
            .prop("mat_0_glow")
            .context("restored parameter")?
            .track
            .keys
            .len(),
        2
    );
    Ok(())
}

#[test]
fn locked_controls_survive_reset_and_replacing_a_model_checks_slot_identity() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let edit = pair(dir.path())?;
    let [sc, a, _, _] = ids(&edit)?;
    let mut p = edit.project.as_ref().clone();
    let row = p.source_mut(&sc)?.layer_mut(&a)?;
    row.prop_mut("mat_0_emission")?.track.locked = true;
    let model = row.asset.clone();
    let saved = p.encode(1)?;
    assert!(
        p.edit_slot(&sc, &a, "slot0", &json!({"values":{"emission":null}}), 0)
            .is_err()
    );
    assert!(p.assign_slot(&sc, &a, "slot0", "").is_err());
    let file = resolve(dir.path(), s(p.asset(&model).context("model")?, "path"))?;
    let mut bytes = fs::read(&file)?;
    let start = bytes
        .windows(8)
        .position(|b| b == b"Clothing")
        .context("Clothing slot")?;
    bytes[start..start + 8].copy_from_slice(b"Footwear");
    fs::write(&file, bytes)?;
    ensure!(
        p.reload(dir.path(), &model).is_err(),
        "Wrong part would inherit the shirt"
    );
    assert_eq!(p.encode(1)?, saved);
    Ok(())
}
