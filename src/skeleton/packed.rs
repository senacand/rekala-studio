// SPDX-License-Identifier: MPL-2.0
//! Read the length-delimited mesh buffer produced by the bundled FBX importer
//! and the optional scripted-geometry worker. Coordinates are local-space.
use super::*;
use crate::{geometry::Geometry, model::arr};
use serde_json::Value;

struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn bytes(&mut self, n: usize) -> Result<&'a [u8]> {
        let (a, b) = self.0.split_at_checked(n).context("Truncated geometry")?;
        self.0 = b;
        Ok(a)
    }
    fn i32(&mut self) -> Result<i32> {
        Ok(i32::from_le_bytes(self.bytes(4)?.try_into()?))
    }
    fn count(&mut self, max: usize) -> Result<usize> {
        let n = usize::try_from(self.i32()?)?;
        ensure!(n <= max, "Geometry count above limit");
        Ok(n)
    }
    fn f32(&mut self) -> Result<f32> {
        let x = f32::from_le_bytes(self.bytes(4)?.try_into()?);
        ensure!(x.is_finite(), "Invalid coordinate");
        Ok(x)
    }
    fn array<const N: usize>(&mut self) -> Result<[f32; N]> {
        let mut a = [0.; N];
        for v in &mut a {
            *v = self.f32()?;
        }
        Ok(a)
    }
    fn matrix(&mut self) -> Result<Mat4> {
        Ok(Mat4::from_cols_array(&self.array()?).transpose())
    }
}
impl Geometry {
    pub fn packed(bytes: &[u8], fbx: bool) -> Result<Self> {
        let mut r = Reader(bytes);
        let mut rig = Rig::default();
        if fbx {
            let len = r.count(8 * 1024 * 1024)?;
            let meta: Value = serde_json::from_slice(r.bytes(len)?)?;
            let strings = |name: &str| -> Result<Vec<String>> {
                arr(&meta, name)
                    .iter()
                    .map(|v| v.as_str().map(str::to_string).context("Invalid name"))
                    .collect()
            };
            rig.names = strings("joints")?;
            rig.morphs = strings("morphs")?;
            rig.parent_indices = serde_json::from_value(meta["parents"].clone())?;
            ensure!(
                rig.morphs.len() <= 2000
                    && rig.names.len() <= 2200
                    && rig.parent_indices.len() == rig.names.len(),
                "Invalid control table"
            );
        }
        let count = r.count(32768)?;
        let mut globals = vec![Mat4::IDENTITY; count];
        if count > 0 {
            let root = r.matrix()?;
            rig.parents = vec![None; count];
            rig.nodes = (0..count).map(|_| r.matrix()).collect::<Result<Vec<_>>>()?;
            let mut done = vec![false; count];
            for _ in 0..count {
                let i = r.count(count - 1)?;
                let p = r.i32()?;
                ensure!(!done[i], "Duplicate node");
                let parent = if p < 0 {
                    root
                } else {
                    let k = p as usize;
                    ensure!(k < count && done[k], "Invalid parent");
                    rig.parents[i] = Some(k);
                    globals[k]
                };
                globals[i] = parent * rig.nodes[i];
                done[i] = true;
                rig.order.push(i);
            }
        }
        let controls = r.count(count)?;
        ensure!(controls == rig.names.len(), "Control count mismatch");
        for _ in 0..controls {
            rig.controls.push(r.count(count - 1)?);
        }
        let shapes = r.count(2000)?;
        ensure!(shapes == rig.morphs.len(), "Expression count mismatch");
        let mut images = HashMap::new();
        let mut parts = vec![];
        let mut budget = 5_000_000usize;
        let mut morph_budget = 4_194_304usize;
        let total = r.count(2048)?;
        ensure!(total > 0, "No model parts");
        for slot in 0..total {
            let n = r.count(budget.min(1_048_576))?;
            budget -= n;
            let num = r.count(16_000_000)?;
            let node = r.i32()?;
            ensure!(
                n > 0 && num > 0 && (node < 0 || (node as usize) < count) && r.0.len() >= n * 32 + num * 4,
                "Invalid mesh buffers"
            );
            let tint = r.array()?;
            let blend = r.i32()? != 0;
            let cutoff = r.f32()?;
            let unlit = r.i32()? != 0;
            let mut vertices = Vec::with_capacity(n);
            for _ in 0..n {
                vertices.push(Vertex {
                    p: r.array()?,
                    color: [1.; 4],
                    ..Vertex::zeroed()
                });
            }
            for v in &mut vertices {
                v.normal = r.array()?;
            }
            for v in &mut vertices {
                v.uv = r.array()?;
            }
            let mut indices = Vec::with_capacity(num);
            for _ in 0..num {
                indices.push(u32::try_from(r.count(n - 1)?)?);
            }
            let mut mesh = Mesh::new(vertices, indices)?;
            mesh.tint = tint;
            mesh.unlit = unlit;
            mesh.transparent = blend;
            mesh.cutoff = cutoff;
            mesh.slot = slot;
            if let Ok(i) = usize::try_from(node) {
                mesh.model = globals[i];
            }
            let sz = r.count(128 * 1024 * 1024)?;
            if sz > 0 {
                let buffer = r.bytes(sz)?;
                let mut reader =
                    image::ImageReader::new(std::io::Cursor::new(buffer)).with_guessed_format()?;
                let mut limits = image::Limits::default();
                limits.max_alloc = Some(256 * 1024 * 1024);
                limits.max_image_width = Some(16384);
                limits.max_image_height = Some(16384);
                reader.limits(limits);
                images.insert(slot, reader.decode()?.into_rgba8());
                mesh.image = Some(slot);
            }
            let joint_count = r.count(4096)?;
            let mut bind = vec![];
            let mut rest = mesh
                .vertices
                .iter()
                .map(|&vertex| SkinVertex {
                    vertex,
                    ..SkinVertex::zeroed()
                })
                .collect::<Vec<_>>();
            if joint_count > 0 {
                ensure!(count != 0, "Skin without armature");
                for v in &mut rest {
                    for j in &mut v.joints {
                        let k = r.f32()?;
                        ensure!(
                            k >= 0. && k < joint_count as f32 && k.fract() == 0.,
                            "Invalid joint index"
                        );
                        *j = k as u32;
                    }
                }
                for v in &mut rest {
                    v.weights = r.array()?;
                    let sum = v.weights.iter().sum::<f32>();
                    ensure!(
                        v.weights.iter().all(|w| *w >= 0.) && sum.is_finite(),
                        "Invalid weights"
                    );
                    if sum <= 1e-8 {
                        v.weights[0] = 1.;
                    } else {
                        for w in &mut v.weights {
                            *w /= sum;
                        }
                    }
                }
                let slots = (0..joint_count)
                    .map(|_| r.count(count - 1))
                    .collect::<Result<Vec<_>>>()?;
                for i in slots {
                    bind.push((i, r.matrix()?));
                }
            } else if node >= 0 {
                bind.push((node as usize, Mat4::IDENTITY));
                for v in &mut rest {
                    v.weights[0] = 1.;
                }
            }
            let changes = r.count(shapes)?;
            if changes > 0 || joint_count > 0 || node >= 0 && !rig.names.is_empty() {
                let mut rows = vec![Vec::new(); n];
                for _ in 0..changes {
                    let index = r.count(shapes - 1)? as u32;
                    let coords = (0..n).map(|_| r.array::<3>()).collect::<Result<Vec<_>>>()?;
                    let normals = r.i32()? != 0;
                    for (p, items) in coords.into_iter().zip(&mut rows) {
                        let nv = if normals { r.array()? } else { [0.; 3] };
                        if p == [0.; 3] && nv == [0.; 3] {
                            continue;
                        }
                        morph_budget = morph_budget
                            .checked_sub(1)
                            .context("Too many expression deltas")?;
                        items.push(Delta {
                            p,
                            n: nv,
                            shape: index,
                            pad: 0,
                        });
                    }
                }
                let mut deltas = vec![];
                for (v, row) in rest.iter_mut().zip(rows) {
                    v.first = u32::try_from(deltas.len())?;
                    v.len = u32::try_from(row.len())?;
                    deltas.extend(row);
                }
                if deltas.is_empty() {
                    deltas.push(Delta::zeroed());
                }
                ensure!(!bind.is_empty(), "No skin bindings");
                mesh.skin = Some(Arc::new(Skin {
                    vertices: rest,
                    deltas,
                    bind,
                    node: node.max(0) as usize,
                }));
            }
            parts.push(mesh);
        }
        ensure!(r.0.is_empty(), "Unexpected trailing mesh data");
        Ok(Self {
            parts,
            images,
            rig: Arc::new(rig),
        })
    }
}
