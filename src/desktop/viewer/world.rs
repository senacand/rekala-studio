// SPDX-License-Identifier: MPL-2.0
use super::*;
mod controls;
mod markers;
#[derive(Default)]
pub(super) struct Overlay<'a> {
    pub handles: Vec<Gizmo>,
    pub monitor: Option<Rect>,
    marks: Vec<markers::Mark<'a>>,
}
impl Overlay<'_> {
    pub fn tooltip(&self, at: Pos2) -> Option<&str> {
        self.marks
            .iter()
            .rev()
            .find(|m| m.hit(at))
            .map(|m| m.row.name.as_str())
    }
}
use rekala_studio::{geometry::rotation, skeleton::Joint};
#[derive(Clone)]
pub(super) struct Gizmo {
    joint: Option<Arc<Joint>>,
    mode: Transform,
    axis: Option<usize>,
    direction: Vec2,
    center: Pos2,
    tip: Pos2,
    units: f32,
    depth_gain: f32,
    path: Vec<Pos2>,
}
fn light_target(row: &Layer, t: i32) -> Vec3 {
    row.xyz(t) + rotation(row, t) * Vec3::Z * row.f("radius", t, 1.).clamp(0.3, 2.)
}
impl Gizmo {
    pub(super) fn surface(lens: Lens, row: Option<&Layer>, t: i32) -> Self {
        let depth = row
            .map_or(1., |l| (l.xyz(t) - lens.eye).dot(lens.forward()))
            .max(0.1);
        Self {
            joint: None,
            mode: Transform::Move,
            axis: None,
            direction: Vec2::ZERO,
            center: Pos2::ZERO,
            tip: Pos2::ZERO,
            depth_gain: 0.,
            units: depth * 2. * (lens.fov.to_radians() * 0.5).tan(),
            path: vec![],
        }
    }
    pub(super) fn overlaps_preview(&self, preview: Rect) -> bool {
        let area = Rect::from_min_max(preview.min - vec2(0., 29.), preview.max);
        let mut handles = Rect::from_two_pos(self.center, self.tip);
        for &pt in &self.path {
            handles.extend_with(pt)
        }
        area.intersects(handles.expand(16.))
    }
    pub(super) fn close_to_pivot(&self, pt: Pos2) -> bool {
        self.center.distance(pt) < 6.
    }
    pub(super) fn bone_plane(lens: Lens, j: Joint) -> Self {
        let mut g = Self::surface(lens, None, 0);
        g.units =
            (j.position - lens.eye).dot(lens.forward()).max(0.01) * 2. * (lens.fov.to_radians() * 0.5).tan();
        g.joint = Some(Arc::new(j));
        g
    }
    /// Positive rotation follows the projected ring at the grab point.
    /// This also keeps dragging predictable when viewed from the back.
    fn grab(&self, pt: Pos2) -> Self {
        let mut g = self.clone();
        if self.mode == Transform::Rotate
            && let Some(segment) = self
                .path
                .windows(2)
                .min_by(|a, b| a[0].distance(pt).total_cmp(&b[0].distance(pt)))
        {
            let tangent = segment[1] - segment[0];
            if tangent.length_sq() > 0.001 {
                g.direction = tangent.normalized();
            }
        }
        g
    }
    fn hit(&self, pt: Pos2) -> bool {
        if !self.path.is_empty() {
            return self.path.iter().any(|p| p.distance(pt) < 6.5);
        }
        if self.mode == Transform::Adjust {
            return pt.x >= self.center.x && pt.x <= self.tip.x && (pt.y - self.center.y).abs() <= 12.;
        }
        let size = self.center.distance(self.tip);
        if size < 9. {
            return self.tip.distance(pt) < 5.;
        }
        let q = pt - self.center;
        let t = q.dot(self.direction);
        t > 8. && t < size + 7. && (q - t * self.direction).length() < 7.
    }
}
impl App {
    pub(in crate::desktop) fn focus_plane(&mut self, plane: rekala_studio::geometry::CanvasPlane) {
        let eye = &mut self.e.focus.inspect;
        let dir = plane.down.cross(plane.across).normalize_or_zero();
        let up = -plane.down.normalize_or_zero();
        let right = plane.across.normalize_or_zero();
        eye.target = plane.point(glam::Vec2::splat(0.5));
        let distance = plane.down.length().max(plane.across.length() * 0.65) * 1.45;
        eye.eye = eye.target - (dir + right * 0.18 - up * 0.13).normalize_or_zero() * distance;
        eye.roll = 0.;
        eye.ortho = 0.;
    }
    pub(in crate::desktop) fn frame_selection(&mut self) {
        if self.e.focus.workspace == Workspace::Canvas {
            if let Some(item) = self
                .preview
                .frame()
                .and_then(|frame| frame.items.iter().find(|x| x.id == self.e.focus.primary()))
            {
                let bounds = Rect::from_points(&item.corners().map(|v| pos2(v.x, v.y)));
                self.canvas.focus_rect(bounds);
            } else {
                self.canvas.home();
            }
            return;
        }
        let Some(l) = self.e.current() else {
            self.e.focus.inspect = Lens::default();
            return;
        };
        if !l.world()
            && l.canvas()
            && let Some(plane) = self.preview.frame().and_then(|v| v.sheet)
        {
            self.focus_plane(plane);
            return;
        }
        let mut target = l.xyz(self.e.focus.time);
        let mut distance = if l.kind == "camera" { 1.7 } else { 2.6 };
        if let Some(frame) = self.preview.frame() {
            let mut lo = Vec3::splat(f32::MAX);
            let mut hi = Vec3::splat(f32::MIN);
            for pick in frame.picks.iter().filter(|x| x.id == l.id) {
                let (a, b) = (pick.mesh.min, pick.mesh.max);
                for x in [a.x, b.x] {
                    for y in [a.y, b.y] {
                        for z in [a.z, b.z] {
                            let pt = pick.transform.transform_point3(Vec3::new(x, y, z));
                            lo = lo.min(pt);
                            hi = hi.max(pt);
                        }
                    }
                }
            }
            if (hi - lo).is_finite() {
                target = (lo + hi) * 0.5;
                distance = (hi - lo).length().max(0.3) * 1.4;
            }
        }
        if let Some(j) = self.pose_joint() {
            target = j.position;
            distance = j
                .parent
                .and_then(|p| self.pose_points()?.get(p))
                .map_or(0.7, |p| j.position.distance(p.position) * 5.)
                .clamp(0.12, 2.);
        }
        let lens = &mut self.e.focus.inspect;
        lens.eye = target - lens.forward() * distance;
        lens.target = target;
    }
    pub(super) fn fly(&mut self, ui: &Ui) {
        let lens = &mut self.e.focus.inspect;
        let (motion, focus) = ui.input(|i| {
            let axis = |a, b| f32::from(i.key_down(a)) - f32::from(i.key_down(b));
            let m = axis(Key::W, Key::S) * lens.forward()
                + axis(Key::D, Key::A) * lens.axes().0
                + axis(Key::E, Key::Q) * Vec3::Y;
            (
                m * i.stable_dt.clamp(0.001, 0.04) * if i.modifiers.shift { 8. } else { 2. },
                i.viewport().focused,
            )
        });
        if motion.length_squared() > 0. && focus != Some(false) {
            lens.eye += motion;
            lens.target += motion;
            ui.ctx().request_repaint();
        }
    }
    pub(super) fn draw_world<'a>(&self, p: &Painter, r: Rect, sc: &'a Source, overlay: &mut Overlay<'a>) {
        let handles = &mut overlay.handles;
        let c = self.kit.colors;
        let lens = self.preview.shown.unwrap_or(self.e.focus.inspect);
        let t = self.preview.tick.unwrap_or(self.e.focus.time);
        let project = |point| lens.project(r.aspect_ratio(), point).map(|pt| to_screen(r, pt));
        let path = |a, b, c| {
            if let (Some(x), Some(y)) = (project(a), project(b)) {
                line(p, x, y, c)
            }
        };
        overlay.marks = markers::layout(sc, lens, r, t, &self.e.focus.selected);
        for row in sc
            .layers
            .iter()
            .filter(|l| l.kind == "camera" && self.e.focus.selected.contains(&l.id))
        {
            let at = row.xyz(t);
            let tint = rgb(0x78e2d8);
            let cam = Lens::from_layer(row, t);
            let [w, h] = sc.dimensions(&self.e.project);
            let ratio = w as f32 / h.max(1) as f32;
            let (side, up) = cam.axes();
            let d = cam.reach();
            let radius = (cam.fov.to_radians() * 0.5).tan() * d;
            let corners = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
                .map(|(x, y)| at + d * cam.forward() + radius * (x * side * ratio + y * up));
            for i in 0..4 {
                path(at, corners[i], tint);
                path(corners[i], corners[(i + 1) % 4], tint);
            }
            let frame = at + d * cam.forward() + radius * up;
            path(frame - 0.25 * radius * side, frame + 0.23 * radius * up, tint);
            path(frame + 0.25 * radius * side, frame + 0.23 * radius * up, tint);
            if self.canvas.mode == Transform::Aim
                && let Some(aim) = project(cam.target)
            {
                p.circle_stroke(aim, 7., Stroke::new(1., tint));
            }
        }
        markers::draw(self, p, &overlay.marks, t, lens.eye, &path);
        if let Some(frame) = self.preview.frame()
            && let Some(plane) = frame.sheet
        {
            let outline = |pts: [glam::Vec2; 4], col| {
                for i in 0..4 {
                    path(plane.point(pts[i]), plane.point(pts[(i + 1) % 4]), col);
                }
            };
            outline(
                [glam::Vec2::ZERO, glam::Vec2::X, glam::Vec2::ONE, glam::Vec2::Y],
                c.weak,
            );
            for item in frame
                .items
                .iter()
                .filter(|it| self.e.focus.selected.contains(&it.id))
            {
                outline(item.corners(), c.edge);
            }
        }
        let Some(row) = sc
            .layer(self.e.focus.primary())
            .filter(|r| r.world() && !r.locked)
        else {
            return;
        };
        let tool = self.canvas.mode;
        let joint = if self.pose_index().is_some() {
            self.draw_joints(p, r, row);
            let Some(j) = self.pose_joint() else { return };
            Some(Arc::new(j))
        } else {
            None
        };
        let origin = if let Some(j) = &joint {
            j.position
        } else if tool == Transform::Direction && row.light() {
            let target = light_target(row, t);
            path(row.xyz(t), target, c.teal);
            target
        } else if tool == Transform::Aim && row.kind == "camera" {
            Lens::from_layer(row, t).target
        } else {
            row.xyz(t)
        };
        let Some(center) = project(origin) else { return };
        let units =
            (origin - lens.eye).dot(lens.forward()).max(0.01) * 2. * (lens.fov.to_radians() * 0.5).tan()
                / r.height().max(1.);
        let radius = units
            * if tool == Transform::Rotate {
                77.
            } else {
                (r.height() * 0.135).clamp(52., 86.)
            };
        let axis_color = [rgb(0xff6774), rgb(0x69e386), rgb(0x6ab1ff)];
        let axes = [Vec3::X, Vec3::Y, Vec3::Z];
        let basis = if matches!(tool, Transform::Scale | Transform::Rotate) {
            rotation(row, t)
        } else {
            Quat::IDENTITY
        };
        if tool == Transform::Adjust {
            *handles = controls::draw(p, r, c, lens, row, t, center);
            return;
        } else if tool == Transform::Lens {
            let tip = center + vec2(71., -49.);
            line(p, center, tip, c.teal);
            p.circle_filled(tip, 6., c.teal);
            handles.push(Gizmo {
                joint: None,
                mode: tool,
                axis: None,
                direction: (tip - center).normalized(),
                center,
                tip,
                units,
                depth_gain: 0.,
                path: vec![],
            });
        } else {
            for i in 0..3 {
                let vector = if let Some(j) = &joint {
                    if tool == Transform::Rotate {
                        j.rotate.col(i)
                    } else {
                        j.translate.col(i)
                    }
                } else {
                    basis * axes[i]
                };
                let axis = vector.normalize_or_zero();
                if !axis.is_finite() || axis == Vec3::ZERO {
                    continue;
                }
                let prop = match tool {
                    Transform::Scale => ["sizeX", "sizeY", "sizeZ"][i],
                    Transform::Rotate => ["rx", "ry", "rz"][i],
                    Transform::Aim => ["aimX", "aimY", "aimZ"][i],
                    _ => ["x", "y", "z"][i],
                };
                let locked = joint.is_none() && row.prop(prop).is_some_and(|p| p.track.locked);
                let ink = if locked { c.weak } else { axis_color[i] };
                let mut path = vec![];
                let Some(tip) = project(origin + axis * radius) else {
                    continue;
                };
                let dir = (tip - center).normalized();
                if tool == Transform::Rotate {
                    let u = if joint.is_some() {
                        axis.any_orthonormal_vector()
                    } else {
                        basis * axes[(i + 1) % 3]
                    };
                    let v = axis.cross(u);
                    for n in 0..=96 {
                        let theta = n as f32 * std::f32::consts::TAU / 96.;
                        let d = u * theta.cos() + v * theta.sin();
                        if let Some(point) = project(origin + radius * d) {
                            if let Some(&other) = path.last() {
                                p.line_segment([other, point], Stroke::new(1.8, ink));
                            }
                            path.push(point);
                        }
                    }
                } else {
                    let len = tip.distance(center);
                    let camera = row.kind == "camera" && tool == Transform::Move;
                    let scale = tool == Transform::Scale;
                    if !r.shrink(10.).contains(tip) {
                        continue;
                    }
                    let plate = rgb(0x14151a);
                    if len
                        < if camera {
                            24.
                        } else if scale {
                            13.
                        } else {
                            9.
                        }
                    {
                        if !camera && !scale {
                            fill(p, Rect::from_center_size(tip, Vec2::splat(10.)), ink);
                        } else {
                            continue;
                        }
                    } else {
                        let cap = scale || len < 31.;
                        let end = tip - dir * if cap { 4. } else { 9. };
                        let start = if camera { center + dir * 15. } else { center };
                        p.line_segment([start, end], Stroke::new(4., plate));
                        p.line_segment([start, end], Stroke::new(2., ink));
                        if cap {
                            let b = Rect::from_center_size(tip, Vec2::splat(10.));
                            fill(p, b.expand(1.), plate);
                            fill(p, b, ink);
                        } else {
                            if tool == Transform::Move || tool == Transform::Aim {
                                let v = vec2(-dir.y, dir.x) * 4.;
                                for sign in [-1., 1.] {
                                    p.line_segment([end, end - 8. * dir + sign * v], Stroke::new(2., ink));
                                }
                            }
                            let box_ = Rect::from_center_size(tip, Vec2::splat(20.));
                            let hot =
                                !locked && p.ctx().pointer_hover_pos().is_some_and(|pt| box_.contains(pt));
                            fill(p, box_, if hot { ink } else { plate });
                            super::center(p, box_, ["X", "Y", "Z"][i], 13., if hot { plate } else { ink });
                        }
                    }
                }
                if locked {
                    continue;
                }
                let (gain, depth_gain) = viewport::axis_gain(lens, origin, vector, r.height());
                handles.push(Gizmo {
                    joint: joint.clone(),
                    mode: tool,
                    axis: Some(i),
                    direction: dir,
                    center,
                    tip,
                    units: gain,
                    depth_gain,
                    path,
                });
            }
        }
        if tool == Transform::Scale {
            let core = Rect::from_center_size(center, Vec2::splat(14.));
            fill(p, core, c.teal);
            border(p, core, Color::BLACK);
        } else if row.kind != "camera" || tool == Transform::Aim {
            let core = Rect::from_center_size(center, Vec2::splat(9.));
            fill(p, core, Color::WHITE);
            border(p, core, Color::BLACK);
        }
    }
    pub(super) fn world_hit(&self, r: Rect, pos: Pos2, overlay: &Overlay<'_>) -> (Vec<String>, Option<Drag>) {
        let handles = &overlay.handles;
        if let Some(m) = overlay
            .marks
            .iter()
            .find(|m| m.moved() && !m.row.locked && m.hit(pos))
        {
            return (vec![m.row.id.clone()], None);
        }
        let lens = self.preview.shown.unwrap_or(self.e.focus.inspect);
        if let Some(h) = handles.first()
            && h.mode != Transform::Adjust
            && h.center.distance(pos) < 6.
        {
            if let Some(joint) = &h.joint {
                return (
                    vec![self.e.focus.primary().into()],
                    Some(Drag::World(Gizmo::bone_plane(lens, **joint))),
                );
            }
            let mut action = Gizmo::surface(
                lens,
                self.e.current(),
                self.preview.tick.unwrap_or(self.e.focus.time),
            );
            if matches!(h.mode, Transform::Scale | Transform::Aim | Transform::Direction) {
                action.mode = h.mode;
                action.units = h.units * r.height();
            }
            return (vec![self.e.focus.primary().into()], Some(Drag::World(action)));
        }
        if let Some(h) = handles.iter().filter(|g| g.hit(pos)).min_by(|a, b| {
            let distance = |g: &Gizmo| {
                g.path
                    .iter()
                    .map(|pt| pt.distance(pos))
                    .fold(g.tip.distance(pos), f32::min)
            };
            distance(a).total_cmp(&distance(b))
        }) {
            return (
                vec![self.e.focus.primary().into()],
                Some(Drag::World(h.grab(pos))),
            );
        }
        let mut choices = vec![];
        let (eye, dir) = lens.ray(r.aspect_ratio(), to_unit(r, pos));
        for m in overlay.marks.iter().rev().filter(|m| !m.row.locked && m.hit(pos)) {
            choices.push(m.row.id.clone())
        }
        if let Some(frame) = self.preview.frame() {
            let mut hits = frame
                .picks
                .iter()
                .filter_map(|p| p.distance(eye, dir).map(|t| (t, &p.id)))
                .collect::<Vec<_>>();
            if let Some((z, uv)) = frame.sheet.and_then(|v| v.intersect(eye, dir)) {
                // The sheet occludes more distant geometry. Equal distances
                // preserve front-to-back order in the 2D stack.
                hits.retain(|(distance, _)| *distance < z);
                hits.extend(
                    frame
                        .items
                        .iter()
                        .rev()
                        .filter(|it| !it.locked && it.contains(uv))
                        .map(|it| (z, &it.id)),
                );
            }
            hits.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (_, id) in hits {
                if !choices.contains(id) {
                    choices.push(id.clone())
                }
            }
        }
        (choices, None)
    }
}

pub(super) fn navigate(lens: &mut Lens, r: Rect, d: Vec2, kind: &Drag) {
    let forward = lens.forward();
    let distance = lens.eye.distance(lens.target).max(0.05);
    let (right, up) = lens.axes();
    if matches!(kind, Drag::Truck) {
        let motion =
            (up * d.y - right * d.x) * (distance * 2. * (lens.fov.to_radians() * 0.5).tan() / r.height());
        lens.eye += motion;
        lens.target += motion;
    } else {
        let next = Quat::from_rotation_y(d.x * 0.006) * Quat::from_axis_angle(right, d.y * 0.006) * forward;
        if next.y.abs() < 0.9997 {
            if matches!(kind, Drag::Orbit) {
                lens.eye = lens.target - next * distance
            } else {
                lens.target = lens.eye + next * distance
            }
        }
    }
}
pub(super) fn transform(editor: &mut Editor, r: Rect, g: &Gizmo, total: Vec2, snap: bool) -> Result<()> {
    editor.gesture(|p, f| {
        let sc = p.source_mut(&f.source)?;
        let (right, up) = f.inspect.axes();
        let t = f.time;
        let round = |n: f32, step: f32| if snap { (n / step).round() * step } else { n };
        let along = if g.tip.distance(g.center) < 12. {
            total.x - total.y
        } else {
            g.direction.dot(total)
        };
        let amount = viewport::axis_distance(along, g.units, g.depth_gain);
        let i = g.axis.unwrap_or(0).min(2);
        let angle = round(
            g.direction.dot(total) * (180. / (std::f32::consts::PI * 77.)),
            15.,
        );
        if let Some(j) = &g.joint {
            let row = sc.layer_mut(f.primary())?;
            row.editable()?;
            let rotate = g.mode == Transform::Rotate;
            let delta = if rotate {
                [Vec3::X, Vec3::Y, Vec3::Z][i] * angle
            } else if g.axis.is_some() {
                [Vec3::X, Vec3::Y, Vec3::Z][i] * round(amount, 0.01)
            } else {
                let world = (right * total.x - up * total.y) * g.units / r.height().max(1.);
                j.local_delta(world)
                    .context("This bone has no invertible parent transform")?
                    .map(|v| round(v, 0.01))
            };
            for (name, step) in ["x", "y", "z"].into_iter().zip(delta.to_array()) {
                if step.abs() < 1e-7 {
                    continue;
                }
                let key = format!("j{}{}{name}", j.index, if rotate { "r" } else { "" });
                row.set(&key, t, row.v(&key, t, 0.) + f64::from(step))?;
            }
            return Ok(());
        }
        let adjustment = if g.mode == Transform::Adjust {
            let primary = sc.layer(f.primary()).context("Select an object with controls")?;
            Some(
                (*viewport::adjustment_keys(primary, t)
                    .get(g.axis.context("Select an adjustment")?)
                    .context("Control is no longer available")?)
                .to_owned(),
            )
        } else {
            None
        };
        for id in &f.selected {
            let row = sc.layer_mut(id)?;
            if !row.world() || row.locked {
                continue;
            }
            if g.mode == Transform::Direction && row.light() {
                let delta = if g.axis.is_some() {
                    [Vec3::X, Vec3::Y, Vec3::Z][i] * round(amount, 0.25)
                } else {
                    (right * total.x - up * total.y) * g.units / r.height().max(1.)
                };
                row.aim_at(t, light_target(row, t) + delta)?;
                continue;
            }
            if let Some(key) = adjustment.as_deref() {
                if viewport::adjustment_keys(row, t).contains(&key)
                    && let Some(prop) = row.prop(key)
                    && !prop.track.locked
                {
                    let next = prop.at(t) + f64::from(round(amount, 0.1));
                    row.set(key, t, next)?;
                }
                continue;
            }
            let axis_size = row.prop(["sizeX", "sizeY", "sizeZ"][i]).is_some();
            let mut add = |k: &str, d: f32| -> Result<()> {
                if d.abs() > 0.000001 && row.prop(k).is_some_and(|p| !p.track.locked) {
                    row.set(k, t, row.v(k, t, 0.) + d as f64)?;
                }
                Ok(())
            };
            match g.mode {
                Transform::Move | Transform::Aim => {
                    let names = if g.mode == Transform::Aim {
                        ["aimX", "aimY", "aimZ"]
                    } else {
                        ["x", "y", "z"]
                    };
                    if g.axis.is_some() {
                        add(names[i], round(amount, 0.25))?;
                    } else {
                        let q = (right * total.x - up * total.y) * g.units / r.height().max(1.);
                        for (key, v) in names.into_iter().zip(q.to_array()) {
                            add(key, round(v, 0.25))?;
                        }
                    }
                }
                Transform::Scale => add(
                    if g.axis.is_some() && axis_size {
                        ["sizeX", "sizeY", "sizeZ"][i]
                    } else {
                        "scale"
                    },
                    round(along * 0.006, 0.1),
                )?,
                Transform::Rotate => add(["rx", "ry", "rz"][i], angle)?,
                Transform::Lens => add("fov", round(along * 0.2, 1.))?,
                Transform::Direction | Transform::Adjust => (),
            }
        }
        Ok(())
    })
}
