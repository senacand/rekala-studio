// SPDX-License-Identifier: MPL-2.0
//! A small, skinned model for testing pose edits without a private avatar.
use super::*;
use serde_json::json;
pub(super) fn setup(root: &Path, app: &mut App) -> Result<()> {
    let file = root.join("joint.glb");
    let mut data = vec![];
    for x in [-0.24f32, 0., 0., 0.24, 0., 0., 0., 0.43, 0.] {
        data.extend(x.to_le_bytes());
    }
    data.extend([0u8, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0]);
    for _ in 0..3 {
        data.extend(1f32.to_le_bytes());
        data.extend([0u8; 12]);
    }
    let doc = json!({
        "asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0,2]}],
        "nodes":[{"name":"Base","children":[1]},{"name":"Tip","translation":[0,0.6,0]},{"mesh":0,"skin":0}],
        "skins":[{"joints":[0,1]}],"meshes":[{"primitives":[{"attributes":{"POSITION":0,"JOINTS_0":1,"WEIGHTS_0":2},"material":0}]}],
        "materials":[{"doubleSided":true,"pbrMetallicRoughness":{"baseColorFactor":[0.05,0.37,0.6,1]}}],
        "buffers":[{"byteLength":data.len()}],
        "bufferViews":[{"buffer":0,"byteLength":36},{"buffer":0,"byteOffset":36,"byteLength":12},{"buffer":0,"byteOffset":48,"byteLength":48}],
        "accessors":[
            {"bufferView":0,"count":3,"type":"VEC3","componentType":5126,"min":[-0.24,0,0],"max":[0.24,0.43,0]},
            {"bufferView":1,"count":3,"type":"VEC4","componentType":5121},
            {"bufferView":2,"count":3,"type":"VEC4","componentType":5126}
        ]
    });
    let mut bytes = serde_json::to_vec(&doc)?;
    while !bytes.len().is_multiple_of(4) {
        bytes.push(b' ');
    }
    let mut glb = b"glTF".to_vec();
    glb.extend(2u32.to_le_bytes());
    glb.extend(u32::try_from(28 + bytes.len() + data.len())?.to_le_bytes());
    glb.extend(u32::try_from(bytes.len())?.to_le_bytes());
    glb.extend(b"JSON");
    glb.extend(bytes);
    glb.extend(u32::try_from(data.len())?.to_le_bytes());
    glb.extend(b"BIN\0");
    glb.extend(data);
    std::fs::write(&file, glb)?;
    app.e.create(root, "Posing")?;
    app.switched();
    let project = app.e.root.clone();
    let code = app.e.edit("Import model", |p, _, _| {
        p.import_asset(&file.canonicalize()?, &project)
    })?;
    let layer = app.e.place_asset(&code, 0, false)?;
    app.e.focus.select(vec![layer.clone()]);
    app.e.focus.workspace = Workspace::World;
    app.e.focus.inspect = Lens {
        eye: glam::Vec3::new(0., 0., -2.5),
        target: glam::Vec3::ZERO,
        ..Default::default()
    };
    app.e.seek(0);
    app.e.toggle(&layer, "j1x")?;
    app.e.seek(20);
    app.e.focus.select(vec![layer]);
    app.e.save()?;
    Ok(())
}
