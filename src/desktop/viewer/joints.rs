// SPDX-License-Identifier: MPL-2.0
//! View-only overlay. Bone drags remain ordinary property edits and share
//! undo, keyframe, and selection behaviour with the Inspector.
use super::super::inspector::rig;
use super::*;
use rekala_studio::skeleton::Joint;

impl App {
    pub(in crate::desktop) fn pose_index(&self) -> Option<usize> {
        if self.e.focus.workspace != Workspace::World || self.e.focus.selected.len() != 1 {
            return None;
        }
        let layer = self.e.current()?;
        if layer.kind != "model" || layer.locked {
            return None;
        }
        rig::joint(&self.e.focus.channel).map(|v| v.0)
    }
    pub(super) fn pose_points(&self) -> Option<&[Joint]> {
        let id = self.e.focus.primary();
        self.preview
            .frame()?
            .picks
            .iter()
            .filter(|pick| pick.id == id)
            .find_map(|p| p.joints.as_deref())
    }
    pub(super) fn pose_joint(&self) -> Option<Joint> {
        self.pose_points()?.get(self.pose_index()?).copied()
    }
    pub(in crate::desktop) fn choose_bone(&mut self, index: usize, tool: Transform, reveal: bool) {
        let key = if tool == Transform::Rotate {
            format!("j{index}rx")
        } else {
            format!("j{index}x")
        };
        let Some(l) = self
            .e
            .current()
            .filter(|l| l.kind == "model" && l.prop(&key).is_some())
        else {
            return;
        };
        self.canvas.mode = tool;
        self.tracks.reveal_property(l, &key);
        if reveal {
            self.fields.reveal = Some((l.id.clone(), key.clone()));
        }
        self.e.focus.channel = key;
        self.e.focus.keys.clear();
        self.e.focus.playing = false;
    }
    pub(in crate::desktop) fn select_transform(&mut self, tool: Transform) {
        self.canvas.mode = tool;
        if let Some(index) = self.pose_index() {
            if matches!(tool, Transform::Move | Transform::Rotate) {
                self.choose_bone(index, tool, true);
            } else {
                self.leave_pose();
            }
        }
    }
    fn leave_pose(&mut self) {
        let key = if self.canvas.mode == Transform::Scale {
            "scale"
        } else {
            "x"
        };
        self.e.focus.channel = key.into();
        self.e.focus.keys.clear();
        self.fields.reveal = Some((self.e.focus.primary().into(), key.into()));
    }
    pub(in crate::desktop) fn toggle_pose(&mut self) {
        if self.pose_index().is_some() {
            self.canvas.mode = Transform::Move;
            self.leave_pose();
            return;
        }
        if let Some(row) = self.e.current() {
            let first = row
                .order
                .iter()
                .filter_map(|k| Some((rig::joint(k)?.0, row.prop(k)?)))
                .find(|(_, p)| !p.track.keys.is_empty())
                .map_or(0, |v| v.0);
            self.choose_bone(first, Transform::Rotate, true);
        }
    }
    pub(super) fn sync_pose_tool(&mut self) {
        if self.pose_index().is_some()
            && let Some((_, suffix)) = rig::joint(&self.e.focus.channel)
        {
            self.canvas.mode = if suffix.starts_with('r') {
                Transform::Rotate
            } else {
                Transform::Move
            };
        }
    }
    pub(super) fn nearest_bone(&self, r: Rect, pt: Pos2) -> Option<usize> {
        let selected = self.pose_index()?;
        let lens = self.preview.shown?;
        self.pose_points()?
            .iter()
            .filter_map(|j| {
                let point = to_screen(r, lens.project(r.aspect_ratio(), j.position)?);
                let d = point.distance(pt);
                (r.shrink(3.).contains(point) && d <= 9.).then_some((d, j.index))
            })
            .min_by(|a, b| {
                a.0.total_cmp(&b.0)
                    .then((a.1 != selected).cmp(&(b.1 != selected)))
            })
            .map(|v| v.1)
    }
    pub(super) fn draw_joints(&self, p: &Painter, r: Rect, layer: &Layer) {
        let (Some(selected), Some(lens), Some(joints)) =
            (self.pose_index(), self.preview.shown, self.pose_points())
        else {
            return;
        };
        let hover = p
            .ctx()
            .pointer_hover_pos()
            .filter(|pt| self.canvas.drag.is_none() && r.contains(*pt))
            .and_then(|pt| self.nearest_bone(r, pt));
        let points: Vec<_> = joints
            .iter()
            .map(|j| {
                lens.project(r.aspect_ratio(), j.position)
                    .map(|v| to_screen(r, v))
            })
            .collect();
        let ink = rgb(0x101522);
        let mint = rgb(0x7ce6d8);
        let label_color = rgb(0xffcd6b);
        let related = |i: usize| {
            let near = hover.unwrap_or(selected);
            let parent = |k: usize| joints.get(k).and_then(|j| j.parent);
            [selected, near]
                .into_iter()
                .any(|n| n == i || parent(n) == Some(i) || parent(i) == Some(n))
        };
        let mut count = 0;
        let mut dots = vec![];
        for j in joints {
            let active = j.index == selected || Some(j.index) == hover;
            if count >= 320 && !active {
                continue;
            }
            let Some(&Some(pt)) = points.get(j.index) else {
                continue;
            };
            let intensity = if active {
                1.
            } else if related(j.index) {
                0.92
            } else {
                0.51
            };
            let color = if active {
                label_color
            } else {
                mint.gamma_multiply(intensity)
            };
            let outline = ink.gamma_multiply(intensity);
            if let Some(Some(a)) = j.parent.and_then(|index| points.get(index)) {
                if !active && a.distance(pt) < 6. {
                    continue;
                }
                if r.intersects(Rect::from_two_pos(*a, pt)) {
                    p.line_segment([*a, pt], Stroke::new(if active { 3. } else { 2.5 }, outline));
                    p.line_segment([*a, pt], Stroke::new(if active { 2. } else { 1. }, color));
                }
            }
            if r.contains(pt) {
                dots.push((pt, active, color, outline));
                count += 1;
            }
        }
        for (pt, active, color, outline) in dots {
            draw_diamond(p, pt, if active { 7. } else { 4.2 }, outline, true);
            draw_diamond(p, pt, if active { 5.5 } else { 3. }, color, true);
        }
        let Some(index) = hover else { return };
        if let Some(&Some(at)) = points.get(index)
            && r.contains(at)
            && r.width() > 140.
            && r.height() > 55.
        {
            let name = self
                .e
                .project
                .asset(&layer.asset)
                .and_then(|a| arr(a, "joints").get(index))
                .and_then(|x| x.as_str())
                .map(rig::display_name)
                .unwrap_or("Bone");
            let w = (name.chars().count() as f32 * 8. + 20.)
                .clamp(72., 185.)
                .min(r.width() - 20.);
            let top = at.y - 37.;
            let pos = pos2(
                (at.x + 12.).clamp(r.left() + 7., r.right() - w - 7.),
                top.clamp(r.top() + 7., r.bottom() - 30.),
            );
            let bounds = Rect::from_min_size(pos, vec2(w, 23.));
            fill(p, bounds, ink);
            super::center(p, bounds, &ellipsis(p, name, 12., w - 8.), 12., label_color);
        }
    }
}
