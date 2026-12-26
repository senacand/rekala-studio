// SPDX-License-Identifier: MPL-2.0
use anyhow::{Context, Result, ensure};
use image::{ImageFormat, Rgba, RgbaImage};
use rekala_studio::material;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{Cursor, Write},
    path::Path,
};

fn write(path: &Path, head: &Value, data: &[u8]) -> Result<()> {
    let mut file = File::create(path)?;
    let manifest = serde_json::to_vec(head)?;
    file.write_all(b"MVL1")?;
    file.write_all(&u32::try_from(manifest.len())?.to_le_bytes())?;
    file.write_all(&manifest)?;
    file.write_all(data)?;
    Ok(())
}

#[test]
fn stationary_submesh_preserves_a_zero_deformation_channel() -> Result<()> {
    let mut doc = serde_json::to_vec(&json!({
        "asset":{"version":"2.0"},
        "buffers":[{"byteLength":36}],
        "bufferViews":[{"buffer":0,"byteLength":36}],
        "accessors":[
            {"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0],"bufferView":0},
            {"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[0,0,0]}
        ],
        "meshes":[{"primitives":[{"attributes":{"POSITION":0},"targets":[{"POSITION":1}]}]}],
        "nodes":[{"mesh":0}],"scenes":[{"nodes":[0]}],"scene":0
    }))?;
    while !doc.len().is_multiple_of(4) {
        doc.push(b' ')
    }
    let data: [f32; 9] = [0., 0., 0., 1., 0., 0., 0., 1., 0.];
    let mut glb = b"glTF".to_vec();
    glb.extend(2u32.to_le_bytes());
    glb.extend(u32::try_from(doc.len() + 64)?.to_le_bytes());
    glb.extend(u32::try_from(doc.len())?.to_le_bytes());
    glb.extend(b"JSON");
    glb.extend(doc);
    glb.extend(36u32.to_le_bytes());
    glb.extend(b"BIN\0");
    for x in data {
        glb.extend(x.to_le_bytes());
    }
    let model = rekala_studio::geometry::read_glb(&glb)?;
    let mesh = model.meshes().next().context("No mesh")?;
    let prim = mesh.primitives().next().context("No primitive")?;
    let reader = prim.reader(|_| model.blob.as_deref());
    let morph = reader
        .read_morph_targets()
        .next()
        .context("Lost stationary target")?;
    ensure!(morph.0.context("Missing delta channel")?.collect::<Vec<_>>() == vec![[0.; 3]; 3]);
    ensure!(reader.read_positions().context("Lost base")?.nth(1) == Some([1., 0., 0.]));
    Ok(())
}
fn fixture() -> Result<(Value, Vec<u8>)> {
    let mut png = Cursor::new(vec![]);
    RgbaImage::from_pixel(8, 4, Rgba([18, 110, 42, 191])).write_to(&mut png, ImageFormat::Png)?;
    let data = png.into_inner();
    let hash = format!("{:x}", Sha256::digest(&data));
    let head = json!({"kind":"unity","materialFormat":"mvstudio-2/png-v1",
        "materials":[{"name":"Mint","shader":"lilToon/TransparentOutline","textures":{"_MainTex":"$map:0"},"values":{"_BumpScale":0.62}},
                     {"name":"Label","shader":"lilToon","textures":{"_MainTex":"$map:0"}}],
        "images":[{"offset":0,"length":data.len(),"sha256":hash}]});
    Ok((head, data))
}

#[test]
fn textures_travel_with_the_material() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("旅行.rekalalook");
    let (head, mut data) = fixture()?;
    write(&path, &head, &data)?;
    let look = material::Library::default().read(dir.path(), "旅行.rekalalook")?;
    ensure!(look.materials.len() == 2);
    let slot = look.materials.first().context("Missing slot")?;
    ensure!(slot.toon() && slot.outline() && slot.scalar("_BumpScale", 0.) == 0.62);
    let id = slot.texture("_MainTex").context("Texture")?;
    let result = look.embedded_image(id)?;
    ensure!(
        result.dimensions() == (8, 4) && result.get_pixel_checked(5, 2) == Some(&Rgba([18, 110, 42, 191]))
    );
    ensure!(look.embedded_image("$map:1").is_err());
    // Detect a changed texture at use, even if the material table was cached.
    *data.last_mut().context("Empty image")? ^= 1;
    write(&path, &head, &data)?;
    ensure!(look.embedded_image(id).is_err());
    Ok(())
}

#[test]
fn reject_invalid_map_table_before_gpu_upload() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("no.rekalalook");
    let (source, data) = fixture()?;
    for (prop, new) in [
        ("/images/0/offset", json!(u64::MAX)),
        ("/images/0/length", json!(data.len() + 1)),
        ("/images/0/length", json!(24)),
        ("/images/0/sha256", json!("bad")),
        ("/materials/0/textures/_MainTex", json!("$map:-1")),
        ("/materials/1/textures/_MainTex", json!("../external.png")),
        ("/materials/1/textures/_MainTex", json!("$map:300")),
        ("/materialFormat", json!("future")),
    ] {
        let mut head = source.clone();
        *head.pointer_mut(prop).context("Fixture missing field")? = new;
        write(&path, &head, &data)?;
        ensure!(material::header(&path).is_err(), "Accepted bad property {prop}");
    }
    let mut large = data.clone();
    large
        .get_mut(16..20)
        .context("Missing IHDR")?
        .copy_from_slice(&16384_u32.to_be_bytes());
    write(&path, &source, &large)?;
    ensure!(material::header(&path).is_err());
    Ok(())
}
