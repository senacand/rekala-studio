// SPDX-License-Identifier: MPL-2.0
//! The editable skeleton uses the same breadth-first control indices as imported projects.
//! Each draw instance needs only a palette and a small vector of expression weights.
use crate::{
    geometry::{Mesh, Vertex},
    model::Layer,
};
use anyhow::{Context, Result, ensure};
use bytemuck::{Pod, Zeroable};
use glam::{EulerRot, Mat4, Quat, Vec3, Vec4};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

/// Manipulators for the exact pose submitted to the GPU. Positions are
/// in world units. Each column maps a unit change in an editable channel.
#[derive(Clone, Copy, Debug)]
pub struct Joint {
    pub index: usize,
    pub parent: Option<usize>,
    pub position: Vec3,
    pub translate: glam::Mat3,
    pub rotate: glam::Mat3,
}
impl Joint {
    pub fn local_delta(self, world: Vec3) -> Option<Vec3> {
        let det = self.translate.determinant();
        if det.abs() < 1e-14 || !det.is_finite() {
            return None;
        }
        let v = self.translate.inverse() * world;
        v.is_finite().then_some(v)
    }
}
#[derive(Default)]
pub struct Rig {
    nodes: Vec<Mat4>,
    parents: Vec<Option<usize>>,
    order: Vec<usize>,
    controls: Vec<usize>,
    pub names: Vec<String>,
    pub parent_indices: Vec<i32>,
    pub morphs: Vec<String>,
    shapes: HashMap<usize, usize>,
}
impl Rig {
    pub fn read(doc: &gltf::Document) -> Result<Self> {
        let count = doc.nodes().len();
        ensure!(count <= 32768, "Model has too many nodes");
        let mut parents = vec![None; count];
        let mut children = vec![vec![]; count];
        let mut nodes = Vec::with_capacity(count);
        let mut joints = HashSet::new();
        for skin in doc.skins() {
            joints.extend(skin.joints().map(|j| j.index()));
        }
        ensure!(joints.len() <= 2200, "Model contains over 2,200 editable joints");
        let mut shapes = HashMap::new();
        let mut morphs = vec![];
        let mut source_names = vec![];
        for node in doc.nodes() {
            let tr = Mat4::from_cols_array_2d(&node.transform().matrix());
            ensure!(tr.is_finite(), "Invalid node");
            nodes.push(tr);
            source_names.push(node.name().unwrap_or(""));
            for child in node.children() {
                ensure!(
                    parents[child.index()].replace(node.index()).is_none(),
                    "A joint has more than one parent"
                );
            }
            if let Some(mesh) = node.mesh()
                && !shapes.contains_key(&mesh.index())
            {
                let n = mesh
                    .primitives()
                    .map(|p| p.morph_targets().len())
                    .max()
                    .unwrap_or_default();
                ensure!(n + morphs.len() <= 2000, "Model contains over 2,000 expressions");
                let info: Option<serde_json::Value> = mesh
                    .extras()
                    .as_ref()
                    .and_then(|v| serde_json::from_str(v.get()).ok());
                shapes.insert(mesh.index(), morphs.len());
                for j in 0..n {
                    let name = info
                        .as_ref()
                        .and_then(|v| v.get("targetNames"))
                        .and_then(|v| v.get(j))
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    let label = unique(name, &morphs, "Shape");
                    morphs.push(label);
                }
            }
        }
        let mut order = vec![];
        for (i, p) in parents.iter().enumerate() {
            if let Some(p) = p {
                children[*p].push(i)
            } else {
                order.push(i)
            }
        }
        let mut k = 0;
        while let Some(&i) = order.get(k) {
            order.extend_from_slice(&children[i]);
            k += 1;
        }
        ensure!(order.len() == count, "Model hierarchy contains a loop");
        let mut controls = vec![];
        let mut names = vec![];
        let mut parent_indices = vec![];
        let mut nearest = vec![-1; count];
        for &i in &order {
            nearest[i] = parents[i].map_or(-1, |p| nearest[p]);
            if joints.contains(&i) {
                parent_indices.push(nearest[i]);
                nearest[i] = i32::try_from(controls.len())?;
                let label = unique(source_names[i], &names, "Bone");
                names.push(label);
                controls.push(i);
            }
        }
        Ok(Self {
            nodes,
            parents,
            order,
            controls,
            names,
            parent_indices,
            morphs,
            shapes,
        })
    }
    pub fn sample(&self, r: &Layer, t: i32) -> Pose {
        let mut matrices = self.nodes.clone();
        for (j, &k) in self.controls.iter().enumerate() {
            let v = |key: &str| r.f(&format!("j{j}{key}"), t, 0.);
            let offset = Vec3::new(v("x"), v("y"), v("z"));
            let rot = Quat::from_euler(
                EulerRot::YXZ,
                v("ry").to_radians(),
                v("rx").to_radians(),
                v("rz").to_radians(),
            );
            matrices[k] *= Mat4::from_quat(rot);
            matrices[k].w_axis += offset.extend(0.);
        }
        let root = Mat4::from_scale(Vec3::new(1., 1., -1.));
        for &k in &self.order {
            matrices[k] = self.parents[k].map_or(root, |i| matrices[i]) * matrices[k];
        }
        let weights = (0..self.morphs.len())
            .map(|j| r.f(&format!("m{j}"), t, 0.) * 0.01)
            .collect();
        Pose { matrices, weights }
    }
    /// The imported rest transform precedes Y-X-Z Euler deltas. Cross
    /// products preserve positive rotation on reflected glTF skeletons.
    pub fn handles(&self, pose: &Pose, model: Mat4, row: &Layer, tick: i32) -> Arc<[Joint]> {
        let root = Mat4::from_scale(Vec3::new(1., 1., -1.));
        self.joints(pose)
            .map(|(i, point)| {
                let node = self.controls[i];
                let parent = model * self.parents[node].map_or(root, |k| pose.matrices[k]);
                let rest = parent * self.nodes[node];
                let angle = |key: &str| row.f(&format!("j{i}{key}"), tick, 0.).to_radians();
                let yaw = rest * Mat4::from_rotation_y(angle("ry"));
                let pitch = yaw * Mat4::from_rotation_x(angle("rx"));
                let axis = |m: Mat4, a: Vec3, b: Vec3| {
                    m.transform_vector3(a)
                        .normalize_or_zero()
                        .cross(m.transform_vector3(b).normalize_or_zero())
                        .normalize_or_zero()
                };
                Joint {
                    index: i,
                    parent: self.parent_indices.get(i).and_then(|n| usize::try_from(*n).ok()),
                    position: model.transform_point3(point),
                    translate: glam::Mat3::from_mat4(parent),
                    rotate: glam::Mat3::from_cols(
                        axis(yaw, Vec3::Y, Vec3::Z),
                        axis(rest, Vec3::Z, Vec3::X),
                        axis(pitch, Vec3::X, Vec3::Y),
                    ),
                }
            })
            .collect()
    }
    pub fn joints<'a>(&'a self, p: &'a Pose) -> impl Iterator<Item = (usize, Vec3)> + 'a {
        self.controls
            .iter()
            .enumerate()
            .filter_map(move |(i, &k)| Some((i, p.matrices.get(k)?.w_axis.truncate())))
    }
}

mod packed;
#[cfg(test)]
mod handle_tests {
    use super::*;
    #[test]
    fn handles_match_pose_with_parent_rotation_and_reflection() -> Result<()> {
        let rig = Rig {
            nodes: vec![
                Mat4::from_rotation_x(0.4),
                Mat4::from_rotation_y(1.1),
                Mat4::from_translation(Vec3::new(0.2, 0.5, 0.1)),
            ],
            order: vec![0, 1, 2],
            controls: vec![1, 2],
            parents: vec![None, Some(0), Some(1)],
            parent_indices: vec![-1, 0],
            ..Rig::default()
        };
        let mut l = Layer::default();
        for (name, angle) in [
            ("j0rx", -35.),
            ("j0ry", 67.),
            ("j0rz", 11.),
            ("j0x", 0.1),
            ("j0y", 0.07),
            ("j0z", 0.18),
        ] {
            l.add_prop(name, name, angle, -360., 360., "number");
        }
        let model = Mat4::from_rotation_z(-0.33) * Mat4::from_scale(Vec3::splat(0.42));
        let pose = rig.sample(&l, 0);
        let points = rig.handles(&pose, model, &l, 0);
        assert_eq!(points[1].parent, Some(0));
        let delta = Vec3::new(1., 2., 3.);
        assert!(
            points[0]
                .local_delta(points[0].translate * delta)
                .context("Cannot drag joint")?
                .distance(delta)
                < 1e-5
        );
        for (i, k) in ["x", "y", "z"].iter().enumerate() {
            for rotate in [false, true] {
                let mut moved = l.clone();
                let key = format!("j0{}{k}", if rotate { "r" } else { "" });
                moved.set(&key, 0, l.v(&key, 0, 0.) + if rotate { 0.05 } else { 0.01 })?;
                let expected = if rotate {
                    let d = points[1].position - points[0].position;
                    points[0].rotate.col(i).cross(d) * 0.05_f32.to_radians()
                } else {
                    points[0].translate.col(i) * 0.01
                };
                let result =
                    rig.handles(&rig.sample(&moved, 0), model, &moved, 0)[1].position - points[1].position;
                assert!(result.distance(expected) < 1e-6, "{key}: {result} vs {expected}");
            }
        }
        Ok(())
    }
}
fn unique(label: &str, seen: &[String], base: &str) -> String {
    let raw = if label.trim().is_empty() {
        format!("{base} {}", seen.len() + 1)
    } else {
        label.trim().chars().take(128).collect()
    };
    let mut result = raw.clone();
    let mut n = 2;
    while seen.contains(&result) {
        result = format!("{raw} {n}");
        n += 1;
    }
    result
}
pub struct Pose {
    pub matrices: Vec<Mat4>,
    pub weights: Vec<f32>,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct SkinVertex {
    pub vertex: Vertex,
    pub joints: [u32; 4],
    pub weights: [f32; 4],
    first: u32,
    len: u32,
    pad: [u32; 2],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Delta {
    p: [f32; 3],
    shape: u32,
    n: [f32; 3],
    pad: u32,
}
pub struct Skin {
    pub vertices: Vec<SkinVertex>,
    pub deltas: Vec<Delta>,
    bind: Vec<(usize, Mat4)>,
    node: usize,
}
impl Skin {
    pub fn read(
        rig: &Rig,
        bin: &[u8],
        node: &gltf::Node<'_>,
        prim: &gltf::Primitive<'_>,
        vertices: &[Vertex],
        budget: &mut usize,
    ) -> Result<Option<Arc<Self>>> {
        let reader = prim.reader(|_| Some(bin));
        let mut bind = vec![];
        let n = vertices.len();
        if let Some(skin) = node.skin()
            && reader.read_joints(0).is_some()
        {
            let mut inv = skin.reader(|_| Some(bin)).read_inverse_bind_matrices();
            for j in skin.joints() {
                let m = if let Some(list) = inv.as_mut() {
                    Mat4::from_cols_array_2d(&list.next().context("Missing inverse bind matrix")?)
                } else {
                    Mat4::IDENTITY
                };
                ensure!(m.is_finite(), "Invalid bind matrix");
                bind.push((j.index(), m));
            }
            ensure!(!bind.is_empty(), "No joints");
        }
        if bind.is_empty() && prim.morph_targets().len() == 0 && rig.controls.is_empty() {
            return Ok(None);
        }
        let mut rest = vertices
            .iter()
            .map(|&vertex| SkinVertex {
                vertex,
                ..SkinVertex::zeroed()
            })
            .collect::<Vec<_>>();
        if !bind.is_empty() {
            for set in 0..2 {
                let Some(js) = reader.read_joints(set) else { break };
                let ws = reader
                    .read_weights(set)
                    .context("Missing joint weights")?
                    .into_f32();
                let js = js.into_u16();
                ensure!(
                    js.len() == n && ws.len() == n,
                    "Weight count does not match vertices"
                );
                for ((j, w), v) in js.zip(ws).zip(rest.iter_mut()) {
                    for (&index, &weight) in j.iter().zip(w.iter()) {
                        ensure!(
                            usize::from(index) < bind.len() && weight.is_finite() && weight >= 0.,
                            "Invalid skin"
                        );
                        if let Some(at) = v.weights.iter().position(|&x| weight > x) {
                            v.weights[at..].rotate_right(1);
                            v.joints[at..].rotate_right(1);
                            v.weights[at] = weight;
                            v.joints[at] = u32::from(index);
                        }
                    }
                }
            }
        } else {
            bind.push((node.index(), Mat4::IDENTITY))
        }
        for v in &mut rest {
            let sum = v.weights.iter().sum::<f32>();
            if sum <= 1.0e-8 {
                v.weights[0] = 1.;
            } else {
                for w in &mut v.weights {
                    *w /= sum;
                }
            }
        }
        let mut rows = vec![vec![]; n];
        let start = rig
            .shapes
            .get(&node.mesh().context("Missing skinned mesh")?.index())
            .copied()
            .unwrap_or_default();
        let mut count = 0;
        for (j, (it, mut normals, _)) in reader.read_morph_targets().enumerate() {
            let Some(it) = it else { continue };
            *budget = budget.checked_sub(n).context("Expression data exceeds budget")?;
            ensure!(
                it.len() == n && j + start < rig.morphs.len(),
                "Invalid expressions"
            );
            for (row, p) in rows.iter_mut().zip(it) {
                let n = normals.as_mut().and_then(Iterator::next).unwrap_or_default();
                if p == [0.; 3] && n == [0.; 3] {
                    continue;
                }
                ensure!(
                    Vec3::from(p).is_finite() && Vec3::from(n).is_finite(),
                    "Invalid expression vector"
                );
                count += 1;
                ensure!(count < 4_194_304, "Expression mesh exceeds GPU budget");
                row.push(Delta {
                    p,
                    n,
                    shape: u32::try_from(start + j)?,
                    pad: 0,
                });
            }
        }
        let mut deltas = Vec::with_capacity(count.max(1));
        for (v, row) in rest.iter_mut().zip(rows) {
            v.first = u32::try_from(deltas.len())?;
            v.len = u32::try_from(row.len())?;
            deltas.extend(row);
        }
        if deltas.is_empty() {
            deltas.push(Delta::zeroed());
        }
        Ok(Some(Arc::new(Self {
            vertices: rest,
            deltas,
            bind,
            node: node.index(),
        })))
    }
    pub fn palette(&self, pose: &Pose) -> Result<Vec<Mat4>> {
        self.bind
            .iter()
            .map(|(index, inverse)| {
                let m = *pose.matrices.get(*index).context("Unknown joint")? * *inverse;
                ensure!(m.is_finite(), "Non-finite pose at {}", self.node);
                Ok(m)
            })
            .collect()
    }
    // Picking must use the displayed pose, even after bones and expressions change.
    // Only run this CPU path on demand, so camera motion never reads the GPU back.
    pub fn pick_mesh(&self, source: &Mesh, pose: &Pose) -> Result<Mesh> {
        let mats = self.palette(pose)?;
        let mut copy = source.clone();
        let mut verts = source.vertices.to_vec();
        let mut low = Vec3::splat(f32::INFINITY);
        let mut high = -low;
        for (out, v) in verts.iter_mut().zip(self.vertices.iter()) {
            let mut pos = Vec3::from(v.vertex.p);
            for delta in self
                .deltas
                .get(v.first as usize..(v.first + v.len) as usize)
                .context("Invalid expression range")?
            {
                pos += Vec3::from(delta.p)
                    * pose
                        .weights
                        .get(delta.shape as usize)
                        .copied()
                        .unwrap_or_default();
            }
            let mut sum = Vec4::ZERO;
            for (&id, &weight) in v.joints.iter().zip(&v.weights) {
                if weight > 0. {
                    sum += (*mats.get(id as usize).context("Missing palette transform")? * pos.extend(1.))
                        * weight
                }
            }
            out.p = sum.truncate().into();
            low = low.min(sum.truncate());
            high = high.max(sum.truncate());
        }
        copy.vertices = verts.into();
        copy.model = Mat4::IDENTITY;
        copy.min = low;
        copy.max = high;
        Ok(copy)
    }
}
