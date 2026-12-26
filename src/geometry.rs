// SPDX-License-Identifier: MPL-2.0
//! Model coordinates follow Rekala Studio (Y up, forward +Z). glTF mirrors Z at the root.
mod sheet;
use crate::model::*;
use anyhow::{Context, Result, bail, ensure};
use bytemuck::{Pod, Zeroable};
use glam::{EulerRot, Mat4, Quat, Vec2, Vec3, Vec4};
pub use sheet::CanvasPlane;
use std::{
    collections::{HashMap, HashSet},
    f32::consts::{PI, TAU},
    path::Path,
    sync::Arc,
};

pub fn rotation(r: &Layer, t: i32) -> Quat {
    Quat::from_euler(
        EulerRot::YXZ,
        r.f("ry", t, 0.).to_radians(),
        r.f("rx", t, 0.).to_radians(),
        r.f("rz", t, 0.).to_radians(),
    )
}
pub fn local(r: &Layer, t: i32) -> Mat4 {
    let scale =
        Vec3::new(r.f("sizeX", t, 1.), r.f("sizeY", t, 1.), r.f("sizeZ", t, 1.)) * r.f("scale", t, 1.);
    Mat4::from_scale_rotation_translation(scale, rotation(r, t), r.xyz(t))
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lens {
    pub eye: Vec3,
    pub target: Vec3,
    pub fov: f32,
    pub roll: f32,
    pub near: f32,
    pub far: f32,
    pub ortho: f32,
}
impl Default for Lens {
    fn default() -> Self {
        Self {
            eye: Vec3::new(3.2, 2.35, -5.25),
            target: Vec3::new(0., 0.68, 0.),
            fov: 50.,
            roll: 0.,
            near: 0.015,
            far: 2000.,
            ortho: 0.,
        }
    }
}
impl Lens {
    pub fn from_layer(row: &Layer, t: i32) -> Self {
        Self {
            eye: row.xyz(t),
            target: Vec3::new(row.f("aimX", t, 0.), row.f("aimY", t, 0.), row.f("aimZ", t, 0.)),
            fov: row.f("fov", t, 37.),
            roll: row.f("bank", t, 0.),
            near: row.f("near", t, 0.005),
            far: row.f("far", t, 2000.),
            ortho: 0.,
        }
    }
    pub fn forward(&self) -> Vec3 {
        (self.target - self.eye).try_normalize().unwrap_or(Vec3::Z)
    }
    pub fn axes(&self) -> (Vec3, Vec3) {
        let fwd = self.forward();
        let y = if fwd.y.abs() > 0.99999 { Vec3::Z } else { Vec3::Y };
        let side = Quat::from_axis_angle(fwd, -self.roll.to_radians()) * y.cross(fwd).normalize_or_zero();
        (side, fwd.cross(side))
    }
    pub fn vp(&self, aspect: f32) -> Mat4 {
        let near = self.near.clamp(0.0005, 1e3);
        let far = self.far.max(near + 0.001);
        let aspect = aspect.max(0.001);
        let projection = if self.ortho > 0. {
            let half = self.ortho * 0.5;
            Mat4::orthographic_lh(-half * aspect, half * aspect, -half, half, near, far)
        } else {
            Mat4::perspective_lh(self.fov.clamp(1., 178.).to_radians(), aspect, near, far)
        };
        projection * Mat4::look_to_lh(self.eye, self.forward(), self.axes().1)
    }
    pub fn project(&self, aspect: f32, world: Vec3) -> Option<Vec2> {
        let q = self.vp(aspect) * world.extend(1.);
        if !q.is_finite() || q.w <= 0. || q.z < 0. || q.z > q.w {
            return None;
        }
        Some(q.truncate().truncate() / q.w * Vec2::new(0.5, -0.5) + Vec2::splat(0.5))
    }
    pub fn ray(&self, aspect: f32, p: Vec2) -> (Vec3, Vec3) {
        let inv = self.vp(aspect).inverse();
        let q = (p - Vec2::splat(0.5)) * Vec2::new(2., -2.);
        let a = inv.project_point3(q.extend(0.));
        let b = inv.project_point3(q.extend(0.5));
        (a, (b - a).normalize_or_zero())
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Vertex {
    pub p: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub color: [f32; 4],
}
impl Vertex {
    pub fn new(p: Vec3, normal: Vec3, uv: Vec2) -> Self {
        Self {
            p: p.into(),
            normal: normal.into(),
            uv: uv.into(),
            color: [1.; 4],
        }
    }
}
/// The base texture uploads with the mesh. Other embedded maps stay
/// compressed until the active Surface actually requests them.
pub(crate) struct OriginalSurface {
    pub slot: crate::surface::Slot,
    pub maps: HashMap<usize, Arc<[u8]>>,
}
pub(crate) fn embedded_texture(bytes: &[u8]) -> Result<image::RgbaImage> {
    ensure!(
        bytes.len() <= 128 * 1024 * 1024,
        "Embedded texture exceeds 128 MiB"
    );
    let reader = || image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format();
    let (w, h) = reader()?.into_dimensions()?;
    ensure!(
        w.max(h) <= 8192 && u64::from(w) * u64::from(h) <= 32 * 1024 * 1024,
        "Oversized embedded texture"
    );
    Ok(reader()?.decode()?.into_rgba8())
}
fn image_data<'a>(source: gltf::Image<'_>, bin: &'a [u8]) -> Result<&'a [u8]> {
    let gltf::image::Source::View { view, .. } = source.source() else {
        bail!("Use embedded model images")
    };
    bin.get(view.offset()..view.offset().saturating_add(view.length()))
        .context("Invalid glTF texture")
}
#[derive(Clone)]
pub struct Mesh {
    pub(crate) original: Option<Arc<OriginalSurface>>,
    pub vertices: Arc<[Vertex]>,
    pub indices: Arc<[u32]>,
    pub model: Mat4,
    pub tint: [f32; 4],
    pub image: Option<usize>,
    pub unlit: bool,
    pub cutoff: f32,
    pub min: Vec3,
    pub max: Vec3,
    pub label: String,
    pub slot: usize,
    pub auxiliary: Option<Arc<[[f32; 4]]>>,
    pub skin: Option<Arc<crate::skeleton::Skin>>,
    pub transparent: bool,
}
impl Mesh {
    pub fn new(verts: Vec<Vertex>, indices: Vec<u32>) -> Result<Self> {
        ensure!(
            !verts.is_empty()
                && indices.len() >= 3
                && indices.len().is_multiple_of(3)
                && indices.iter().all(|&i| (i as usize) < verts.len()),
            "Invalid triangle list"
        );
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = -lo;
        for v in &verts {
            let p = Vec3::from(v.p);
            ensure!(
                p.is_finite() && Vec3::from(v.normal).is_finite() && Vec2::from(v.uv).is_finite(),
                "Invalid vertex"
            );
            lo = lo.min(p);
            hi = hi.max(p)
        }
        Ok(Self {
            vertices: verts.into(),
            indices: indices.into(),
            model: Mat4::IDENTITY,
            tint: [1.; 4],
            image: None,
            unlit: false,
            cutoff: 0.001,
            min: lo,
            max: hi,
            label: String::new(),
            original: None,
            slot: 0,
            auxiliary: None,
            skin: None,
            transparent: false,
        })
    }
    pub fn hit(&self, model: Mat4, o: Vec3, d: Vec3) -> Option<f32> {
        let m = (model * self.model).inverse();
        if !m.is_finite() {
            return None;
        }
        let origin = m.transform_point3(o);
        let dir = m.transform_vector3(d);
        let a = (self.min - Vec3::splat(0.0001) - origin) / dir;
        let b = (self.max + Vec3::splat(0.0001) - origin) / dir;
        let entry = a.min(b).max_element();
        let leave = a.max(b).min_element();
        if leave < 0. || entry > leave {
            return None;
        }
        let mut nearest = f32::INFINITY;
        let vertex = |n: u32| self.vertices.get(n as usize).map(|v| Vec3::from(v.p));
        for ix in self.indices.as_chunks::<3>().0 {
            let v = vertex(ix[0])?;
            let ab = vertex(ix[1])? - v;
            let ac = vertex(ix[2])? - v;
            let p = dir.cross(ac);
            let det = ab.dot(p);
            if det.abs() < 1.0e-9 {
                continue;
            }
            let rel = origin - v;
            let u = p.dot(rel) / det;
            if !(0.0..=1.0).contains(&u) {
                continue;
            }
            let q = rel.cross(ab);
            let vv = dir.dot(q) / det;
            if vv < 0. || u + vv > 1. {
                continue;
            }
            let t = ac.dot(q) / det;
            if t > 0. {
                nearest = nearest.min(t)
            }
        }
        nearest.is_finite().then_some(nearest)
    }
}
// glTF 2.0 §5.1.1 permits an accessor without a buffer view. It means
// zero displacement everywhere. gltf-rs expects a view or a sparse entry.
// Share one 16-byte zero sample across empty morphs. Do not allocate a dense
// delta array per submesh, rewrite files on disk or disable validation.
fn zero_morphs(header: &mut serde_json::Value, glb: &mut gltf::binary::Glb<'_>) -> Result<bool> {
    use serde_json::{Value, json};
    let fields = arr(header, "meshes")
        .iter()
        .flat_map(|m| arr(m, "primitives"))
        .flat_map(|p| arr(p, "targets"))
        .flat_map(|a| {
            ["POSITION", "NORMAL", "TANGENT"]
                .into_iter()
                .filter_map(move |name| a.get(name)?.as_u64())
        })
        .filter_map(|id| usize::try_from(id).ok())
        .collect::<HashSet<_>>();
    let mut missing = vec![];
    for id in fields {
        let Some(a) = arr(header, "accessors").get(id) else {
            continue;
        };
        if a.get("bufferView").is_none()
            && a.get("sparse").is_none()
            && a.get("extensions").is_none()
            && a.get("byteOffset").is_none()
            && s(a, "type") == "VEC3"
            && a["componentType"] == 5126
            && a["count"].as_u64().is_some_and(|n| (1..=5_000_000).contains(&n))
        {
            missing.push(id);
        }
    }
    if missing.is_empty() {
        return Ok(false);
    }
    let Some(data) = glb.bin.as_mut() else {
        return Ok(false);
    };
    let Some(buffer) = header.pointer_mut("/buffers/0") else {
        return Ok(false);
    };
    let len = data.len();
    let Some(used) = buffer["byteLength"]
        .as_u64()
        .and_then(|v| usize::try_from(v).ok())
    else {
        return Ok(false);
    };
    ensure!(
        buffer.get("uri").is_none()
            && used <= len
            && len - used <= 3
            && len % 4 == 0
            && len <= 512 * 1024 * 1024,
        "Invalid embedded morph buffer"
    );
    data.to_mut().extend_from_slice(&[0; 16]);
    buffer["byteLength"] = Value::from(len + 16);
    let views = header
        .get_mut("bufferViews")
        .and_then(Value::as_array_mut)
        .context("Missing GLB mesh views")?;
    let index = views.len();
    views.push(json!({"buffer":0,"byteOffset":len,"byteLength":4}));
    views.push(json!({"buffer":0,"byteOffset":len+4,"byteLength":12}));
    let items = header
        .get_mut("accessors")
        .and_then(Value::as_array_mut)
        .context("Missing morph accessors")?;
    for id in missing {
        let a = items.get_mut(id).context("Missing morph")?;
        a["sparse"] = json!({"count":1,"indices":{"bufferView":index,"componentType":5125},"values":{"bufferView":index+1}});
    }
    Ok(true)
}
/// Normalize zero displacements and legacy negative UV sentinels in memory.
/// Both paths must pass the same validation as an untouched GLB.
pub fn read_glb(bytes: &[u8]) -> Result<gltf::Gltf> {
    match gltf::Gltf::from_slice(bytes) {
        Ok(g) => Ok(g),
        Err(e) => {
            let mut glb = gltf::binary::Glb::from_slice(bytes)?;
            let mut header: serde_json::Value = serde_json::from_slice(&glb.json)?;
            let mut changed = zero_morphs(&mut header, &mut glb)?;
            if let Some(items) = header.get_mut("materials").and_then(|list| list.as_array_mut()) {
                for mat in items {
                    for path in [
                        "/pbrMetallicRoughness/baseColorTexture/texCoord",
                        "/pbrMetallicRoughness/metallicRoughnessTexture/texCoord",
                        "/normalTexture/texCoord",
                        "/emissiveTexture/texCoord",
                        "/occlusionTexture/texCoord",
                    ] {
                        if let Some(coord) = mat.pointer_mut(path)
                            && coord.as_i64() == Some(-1)
                        {
                            *coord = 0.into();
                            changed = true;
                        }
                    }
                }
            }
            if !changed {
                return Err(e.into());
            }
            glb.json = std::borrow::Cow::Owned(serde_json::to_vec(&header)?);
            Ok(gltf::Gltf::from_slice(&glb.to_vec()?)?)
        }
    }
}
pub struct Geometry {
    pub rig: Arc<crate::skeleton::Rig>,
    pub parts: Vec<Mesh>,
    pub images: HashMap<usize, image::RgbaImage>,
}
impl Geometry {
    pub fn primitive(kind: &str) -> Result<Self> {
        let mut vs = vec![];
        let mut ix = vec![];
        let mut face = |c: Vec3, x: Vec3, y: Vec3, n: Vec3| {
            let base = vs.len() as u32;
            for (i, j) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
                vs.push(Vertex::new(c + x * (i - 0.5) + y * (0.5 - j), n, Vec2::new(i, j)));
            }
            ix.extend([base, base + 2, base + 1, base, base + 3, base + 2]);
        };
        match kind {
            "plane" => face(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::NEG_Z),
            "cube" | "floor" => {
                for (n, h, v) in [
                    (Vec3::X, Vec3::Z, Vec3::Y),
                    (Vec3::Y, Vec3::X, Vec3::Z),
                    (Vec3::Z, Vec3::X, Vec3::Y),
                ] {
                    for sign in [-1., 1.] {
                        face(n * sign * 0.5, h * sign, v, n * sign);
                    }
                }
            }
            "sphere" | "cylinder" => {
                let n = 64_u32;
                let sphere = kind == "sphere";
                let rows = if sphere { 40 } else { 1 };
                for j in 0..=rows {
                    let v = j as f32 / rows as f32;
                    let tilt = (0.5 - v) * PI;
                    for i in 0..=n {
                        let u = i as f32 / n as f32;
                        let theta = u * TAU;
                        let flat = Vec3::new(theta.sin(), 0., theta.cos());
                        let norm = if sphere {
                            flat * tilt.cos() + Vec3::Y * tilt.sin()
                        } else {
                            flat
                        };
                        let p = if sphere {
                            norm * 0.5
                        } else {
                            flat * 0.5 + Vec3::Y * (0.5 - v)
                        };
                        vs.push(Vertex::new(p, norm, Vec2::new(u, v)));
                        if i < n && j < rows {
                            let a = j * (n + 1) + i;
                            let b = a + n + 1;
                            ix.extend([a, b, a + 1, b, b + 1, a + 1]);
                        }
                    }
                }
                if !sphere {
                    for side in [-1., 1.] {
                        let center = vs.len() as u32;
                        let normal = Vec3::Y * side;
                        vs.push(Vertex::new(normal * 0.5, normal, Vec2::splat(0.5)));
                        for i in 0..=n {
                            let a = TAU * i as f32 / n as f32;
                            vs.push(Vertex::new(
                                Vec3::new(a.sin(), side, a.cos()) * 0.5,
                                normal,
                                Vec2::new(0.5 + a.sin() * 0.5, 0.5 + a.cos() * 0.5),
                            ));
                            if i < n {
                                ix.extend([center, center + i + 1, center + i + 2]);
                            }
                        }
                    }
                }
            }
            _ => bail!("Unknown primitive {kind}"),
        }
        Ok(Self {
            rig: Arc::default(),
            parts: vec![Mesh::new(vs, ix)?],
            images: HashMap::new(),
        })
    }
    pub fn load(file: &Path) -> Result<Self> {
        if file.extension().is_some_and(|v| v.eq_ignore_ascii_case("fbx")) {
            return crate::extensions::fbx(file);
        }
        Self::glb(file)
    }
    pub fn glb(file: &Path) -> Result<Self> {
        ensure!(
            file.metadata()?.len() <= 512 * 1024 * 1024,
            "3D model exceeds 512 MiB"
        );
        let bytes = std::fs::read(file)?;
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| Self::parse(&bytes)))
            .map_err(|_| anyhow::anyhow!("Could not decode {}", file.display()))?
    }
    fn parse(bytes: &[u8]) -> Result<Self> {
        let doc = read_glb(bytes)?;
        let bin = doc
            .blob
            .as_deref()
            .context("An embedded GLB buffer is required")?;
        ensure!(
            doc.buffers()
                .all(|b| matches!(b.source(), gltf::buffer::Source::Bin) && b.length() <= bin.len()),
            "External model buffers cannot be loaded"
        );
        let mut budget = 50_000_000_usize;
        let fallback_slot = doc.materials().count();
        let rig = Arc::new(crate::skeleton::Rig::read(&doc.document)?);
        let scene = doc
            .default_scene()
            .or_else(|| doc.scenes().next())
            .context("No glTF scene")?;
        let mut visited = HashSet::new();
        let mut total = 0;
        let mut parts = vec![];
        let mut images = HashMap::new();
        let mut bulk = HashMap::<usize, Arc<[u8]>>::new();
        let mut surfaces = HashMap::<usize, Arc<OriginalSurface>>::new();
        let mut compressed = 0usize;
        let mut decoded = 0usize;
        let mut nodes: Vec<_> = scene
            .nodes()
            .map(|n| (n, Mat4::from_scale(Vec3::new(1., 1., -1.))))
            .collect();
        while let Some((node, parent)) = nodes.pop() {
            ensure!(
                visited.insert(node.index()) && visited.len() <= 32768,
                "Invalid model tree"
            );
            let tr = parent * Mat4::from_cols_array_2d(&node.transform().matrix());
            ensure!(tr.is_finite(), "Invalid model transform");
            nodes.extend(node.children().map(|c| (c, tr)));
            let Some(mesh) = node.mesh() else { continue };
            for p in mesh
                .primitives()
                .filter(|p| p.mode() == gltf::mesh::Mode::Triangles)
            {
                let read = p.reader(|_| Some(bin));
                let positions = read.read_positions().context("Mesh without positions")?;
                ensure!(positions.len() <= 5_000_000, "Mesh is too large");
                total += positions.len();
                ensure!(
                    total <= 5_000_000 && parts.len() < 8192,
                    "Model exceeds the geometry budget"
                );
                let mut normal = read.read_normals();
                let mut colors = read.read_colors(0).map(|x| x.into_rgba_f32());
                let mut uv = read.read_tex_coords(0).map(|x| x.into_f32());
                let mut verts = positions
                    .map(|xyz| Vertex {
                        p: xyz,
                        normal: normal.as_mut().and_then(Iterator::next).unwrap_or([0.; 3]),
                        uv: uv.as_mut().and_then(Iterator::next).unwrap_or([0.; 2]),
                        color: colors.as_mut().and_then(Iterator::next).unwrap_or([1.; 4]),
                    })
                    .collect::<Vec<_>>();
                let indices: Vec<u32> = if let Some(ids) = read.read_indices() {
                    let ids = ids.into_u32();
                    ensure!(ids.len() <= 30_000_000, "Too many triangles");
                    ids.collect()
                } else {
                    (0..u32::try_from(verts.len())?).collect()
                };
                if normal.is_none() {
                    for tri in indices.as_chunks::<3>().0 {
                        let pt = |i: u32| {
                            verts
                                .get(i as usize)
                                .map(|v| Vec3::from(v.p))
                                .context("Invalid vertex index")
                        };
                        let a = pt(tri[0])?;
                        let norm = (pt(tri[1])? - a).cross(pt(tri[2])? - a);
                        for &i in tri {
                            if let Some(v) = verts.get_mut(i as usize) {
                                v.normal = (Vec3::from(v.normal) + norm).to_array();
                            }
                        }
                    }
                    for v in &mut verts {
                        v.normal = Vec3::from(v.normal).normalize_or_zero().into();
                    }
                }
                let mut part = Mesh::new(verts, indices)?;
                part.model = tr;
                if let Some(extra) = p.get(&gltf::Semantic::Extras("STUDIO".to_string())) {
                    ensure!(
                        extra.count() == part.vertices.len()
                            && extra.dimensions() == gltf::accessor::Dimensions::Vec4
                            && extra.data_type() == gltf::accessor::DataType::F32,
                        "Invalid model auxiliary stream"
                    );
                    let vals = gltf::accessor::Iter::<[f32; 4]>::new(extra, |_| Some(bin))
                        .context("Unreadable model auxiliary attributes")?
                        .collect::<Vec<_>>();
                    ensure!(
                        vals.len() == part.vertices.len() && vals.iter().flatten().all(|v| v.is_finite()),
                        "Invalid model attribute values"
                    );
                    part.auxiliary = Some(vals.into());
                } else if let Some(stream) = read.read_tex_coords(1) {
                    let vals = stream.into_f32().map(|[u, v]| [u, v, 0., 0.]).collect::<Vec<_>>();
                    ensure!(
                        vals.len() == part.vertices.len() && vals.iter().flatten().all(|v| v.is_finite()),
                        "Invalid secondary UV stream"
                    );
                    part.auxiliary = Some(vals.into());
                }
                part.skin = crate::skeleton::Skin::read(&rig, bin, &node, &p, &part.vertices, &mut budget)?;
                let mat = p.material();
                part.slot = mat.index().unwrap_or(fallback_slot);
                part.transparent = mat.alpha_mode() == gltf::material::AlphaMode::Blend;
                let look = mat.pbr_metallic_roughness();
                part.label = mat.name().unwrap_or("Material").into();
                part.unlit = mat.unlit();
                part.cutoff = mat.alpha_cutoff().unwrap_or(0.001);
                let rgba = Vec4::from(look.base_color_factor());
                part.tint = rgba.into();
                if let Some(color) = look.base_color_texture() {
                    let idx = color.texture().source().index();
                    part.image = Some(idx);
                    if let std::collections::hash_map::Entry::Vacant(slot) = images.entry(idx) {
                        let data = embedded_texture(image_data(color.texture().source(), bin)?)?;
                        decoded = decoded.saturating_add(data.len());
                        ensure!(
                            decoded <= 1024 * 1024 * 1024,
                            "Model images exceed the decode budget"
                        );
                        slot.insert(data);
                    }
                }
                if let std::collections::hash_map::Entry::Vacant(dst) = surfaces.entry(part.slot) {
                    let slot = crate::surface::glb_slot(mat, fallback_slot);
                    let mut maps = HashMap::new();
                    for map in slot.textures.values().filter(|tex| Some(tex.image) != part.image) {
                        if let std::collections::hash_map::Entry::Vacant(entry) = bulk.entry(map.image) {
                            let image = doc.images().nth(map.image).context("Missing material image")?;
                            let bytes = image_data(image, bin)?;
                            compressed = compressed.saturating_add(bytes.len());
                            ensure!(compressed <= 512 * 1024 * 1024, "Compressed map budget exceeded");
                            entry.insert(Arc::from(bytes));
                        }
                        if let Some(bytes) = bulk.get(&map.image) {
                            maps.insert(map.image, bytes.clone());
                        }
                    }
                    dst.insert(Arc::new(OriginalSurface { slot, maps }));
                }
                part.original = surfaces.get(&part.slot).cloned();
                parts.push(part)
            }
        }
        ensure!(!parts.is_empty(), "No triangles in the selected model");
        Ok(Self { rig, parts, images })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn projection_and_pick() -> Result<()> {
        let lens = Lens::default();
        let uv = lens.project(1.5, lens.target).context("center")?;
        assert!(uv.distance(Vec2::splat(0.5)) < 1e-4);
        let (a, d) = lens.ray(1.5, uv);
        let g = Geometry::primitive("sphere")?;
        let ball = g.parts.first().context("sphere")?;
        assert!(ball.hit(Mat4::from_translation(lens.target), a, d).is_some());
        assert!(
            ball.hit(Mat4::IDENTITY, Vec3::new(0.48, 0.48, -2.), Vec3::Z)
                .is_none()
        );
        Ok(())
    }
}
