// SPDX-License-Identifier: MPL-2.0
//! Camera-facing editing surface shared by the GPU, picking and overlays.
//! It has no representation in the saved Scene and cannot enter an export.
use super::*;

#[derive(Clone, Copy, Debug)]
pub struct CanvasPlane {
    pub origin: Vec3,
    pub across: Vec3,
    pub down: Vec3,
    pub distance: f32,
}
impl Lens {
    pub fn reach(&self) -> f32 {
        (self.eye.distance(self.target) * 0.44).clamp(0.12, 1.6)
    }
}
impl CanvasPlane {
    pub fn for_scene(project: &Project, sc: &Source, t: i32) -> Option<Self> {
        if sc.is_set {
            return None;
        }
        let camera = sc
            .layers
            .iter()
            .filter(|r| r.kind == "camera")
            .min_by_key(|r| !r.visible(t));
        let lens = if let Some(cam) = camera {
            Lens::from_layer(cam, t)
        } else {
            Lens {
                eye: Vec3::new(3., 2.4, -4.5),
                target: Vec3::new(0., 0.6, 0.),
                ..Default::default()
            }
        };
        let [w, h] = sc.dimensions(project);
        Self::from_lens(lens, w as f32 / h.max(1) as f32)
    }
    fn from_lens(cam: Lens, aspect: f32) -> Option<Self> {
        let distance = cam.reach() * 0.70;
        let (right, up) = cam.axes();
        let height = if cam.ortho > 0. {
            cam.ortho
        } else {
            distance * 2. * (cam.fov.clamp(1., 178.) * 0.5).to_radians().tan()
        };
        let across = right * height * aspect;
        let down = -up * height;
        let origin = cam.eye + cam.forward() * distance - (across + down) * 0.5;
        (origin.is_finite() && across.cross(down).length_squared() > 1e-17).then_some(Self {
            origin,
            across,
            down,
            distance,
        })
    }
    pub fn matrix(&self) -> Mat4 {
        Mat4::from_cols(
            self.across.extend(0.),
            self.down.extend(0.),
            self.across.cross(self.down).normalize_or_zero().extend(0.),
            self.origin.extend(1.),
        )
    }
    pub fn point(&self, uv: Vec2) -> Vec3 {
        self.origin + uv.x * self.across + uv.y * self.down
    }
    pub fn intersect(&self, eye: Vec3, dir: Vec3) -> Option<(f32, Vec2)> {
        let normal = self.across.cross(self.down);
        let axis = normal.dot(dir);
        if axis.abs() < 1e-4 * normal.length() {
            return None;
        }
        let depth = normal.dot(self.origin - eye) / axis;
        if !depth.is_finite() || depth < 0. {
            return None;
        }
        let d = eye + dir * depth - self.origin;
        let uv = Vec2::new(d.cross(self.down).dot(normal), self.across.cross(d).dot(normal))
            / normal.length_squared();
        (uv.min_element() >= -1e-5 && uv.max_element() <= 1.00001)
            .then_some((depth, uv.clamp(Vec2::ZERO, Vec2::ONE)))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sheet_matches_camera_pixels_and_intersects_from_both_sides() -> Result<()> {
        for aspect in [0.5625, 1., 1.777778] {
            for ortho in [0., 4.] {
                let lens = Lens {
                    fov: 37.,
                    roll: -31.,
                    ortho,
                    ..Default::default()
                };
                let sheet = CanvasPlane::from_lens(lens, aspect).context("plane")?;
                for uv in [Vec2::new(0.17, 0.21), Vec2::splat(0.5), Vec2::new(0.81, 0.94)] {
                    let pt = sheet.point(uv);
                    assert!(
                        lens.project(aspect, pt)
                            .is_some_and(|screen| screen.distance(uv) < 1e-4)
                    );
                    assert!(sheet.matrix().transform_point3(uv.extend(0.)).distance(pt) < 1e-5);
                    for side in [-1., 1.] {
                        let d = lens.forward() * side;
                        let (dist, v) = sheet.intersect(pt - d, d).context("click outside")?;
                        assert!((dist - 1.).abs() < 1e-5 && uv.distance(v) < 1e-4);
                    }
                    assert!(sheet.intersect(pt, sheet.across.normalize_or_zero()).is_none());
                    assert!(sheet.intersect(pt + lens.forward(), lens.forward()).is_none());
                }
            }
        }
        Ok(())
    }
}
