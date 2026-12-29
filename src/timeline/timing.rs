// SPDX-License-Identifier: MPL-2.0
//! Clip timing in scene ticks. The UI and MCP only translate input into
//! commands. The project expands linked audio, updates timing and anchors
//! transitions once. Invoke inside Editor::edit or Editor::gesture.
use super::{Edge, Layer, MAX_TICKS, Project, Source};
use anyhow::{Context, Result, ensure};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TimingEdit {
    MoveBy(i32),
    /// Keep the playhead frame on either side of the trim.
    TrimTo(Edge, i32),
    /// A relative edit, including a valid zero delta at the start of a drag.
    TrimBy(Edge, i32),
    Span {
        start: i32,
        length: i32,
    },
    WholeScene,
    Slip(i32),
}

#[derive(Clone, Copy, Debug)]
pub enum SequenceEdit<'a> {
    Roll { right: &'a str, start: i32 },
    Reorder { clip: &'a str, start: i32 },
    CloseGaps,
}

#[derive(Clone, Copy, Debug)]
pub struct Snap {
    pub playhead: i32,
    pub threshold: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct ClipDrag<'a> {
    pub edge: Option<Edge>,
    pub delta: i32,
    pub snap: Option<Snap>,
    pub before: Option<&'a str>,
}

impl Layer {
    pub(crate) fn trim_span(&mut self, start: i32, length: i32) -> Result<()> {
        ensure!((1..=MAX_TICKS).contains(&length), "Choose a valid duration");
        let end = start.saturating_add(length);
        if start >= self.end() {
            self.trim(Edge::Right, end)?;
        }
        self.trim(Edge::Left, start)?;
        self.trim(Edge::Right, end)
    }

    fn edit_timing(&mut self, edit: TimingEdit, ticks: i32) -> Result<()> {
        match edit {
            TimingEdit::MoveBy(delta) => self.shift(delta),
            TimingEdit::TrimTo(Edge::Left, at) => self.trim(Edge::Left, at),
            // Layer::trim expects the exclusive end.
            TimingEdit::TrimTo(Edge::Right, at) => self.trim(Edge::Right, at.saturating_add(1)),
            TimingEdit::TrimBy(edge, delta) => {
                let origin = match edge {
                    Edge::Left => self.start,
                    Edge::Right => self.end(),
                };
                self.trim(edge, origin.saturating_add(delta))
            }
            TimingEdit::Span { start, length } => self.trim_span(start, length),
            TimingEdit::WholeScene => {
                ensure!(
                    !matches!(self.kind.as_str(), "scene" | "video" | "audio"),
                    "Use source timing for media clips"
                );
                self.start = 0;
                self.offset = 0.;
                self.length = ticks;
                Ok(())
            }
            TimingEdit::Slip(delta) => {
                ensure!(
                    matches!(self.kind.as_str(), "scene" | "video" | "audio"),
                    "Choose an audio, video or Scene clip"
                );
                let offset = self.offset + f64::from(delta);
                ensure!(offset >= 0., "No more media on the left");
                self.offset = offset;
                Ok(())
            }
        }
    }
}

/// Availability of non-destructive cuts that keep the current frame.
/// A split acts on clips under the playhead. A trim acts on the entire
/// selection, including linked audio, so every member must keep a frame.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayheadEdits {
    pub split: bool,
    pub trim_start: bool,
    pub trim_end: bool,
}

impl Source {
    pub fn playhead_edits(&self, selected: &[String], at: i32) -> PlayheadEdits {
        let Ok(ids) = self.related(selected, false) else {
            return PlayheadEdits::default();
        };
        let mut edits = PlayheadEdits::default();
        let mut split_blocked = false;
        let mut start_allowed = true;
        let mut end_allowed = true;
        for layer in ids.iter().filter_map(|id| self.layer(id)) {
            if !layer.has_clip() {
                return PlayheadEdits::default();
            }
            let within = layer.start < at && at < layer.end();
            edits.split |= within;
            split_blocked |= within && layer.locked;
            start_allowed &= !layer.locked && at < layer.end();
            end_allowed &= !layer.locked && at >= layer.start;
            edits.trim_start |= at > layer.start;
            edits.trim_end |= at < layer.end() - 1;
        }
        edits.split &= !split_blocked;
        edits.trim_start &= start_allowed;
        edits.trim_end &= end_allowed;
        edits
    }

    fn edit_members(&mut self, members: &[String], edit: TimingEdit) -> Result<()> {
        let mut end = self.ticks;
        for id in members {
            let l = self.layer(id).context("Missing clip")?;
            l.editable()?;
            ensure!(
                !l.effect(),
                "Use the effect enable track to change when it is active"
            );
        }
        for id in members {
            let ticks = self.ticks;
            let layer = self.layer_mut(id)?;
            layer.edit_timing(edit, ticks)?;
            end = end.max(layer.end());
        }
        self.extend_for(end)
    }

    fn edit_linked(&mut self, groups: &[String], edit: TimingEdit) -> Result<()> {
        let members = self.related(groups, false)?;
        self.edit_members(&members, edit)
    }

    fn sequence(&mut self, edit: SequenceEdit<'_>) -> Result<()> {
        let mut order = self
            .layers
            .iter()
            .filter(|l| l.picture_clip())
            .map(|l| (l.id.clone(), l.start, l.end()))
            .collect::<Vec<_>>();
        order.sort_by_key(|r| r.1);
        ensure!(
            order.windows(2).all(|w| w[0].2 <= w[1].1),
            "Overlapping clips have no single sequence order"
        );
        match edit {
            SequenceEdit::Roll { right, start } => {
                let i = order
                    .iter()
                    .position(|r| r.0 == right)
                    .filter(|&i| i > 0)
                    .context("Select a clip after the cut")?;
                let left = &order[i - 1];
                ensure!(left.2 == order[i].1, "There is a gap at this cut");
                self.edit_linked(
                    std::slice::from_ref(&left.0),
                    TimingEdit::TrimTo(Edge::Right, start.saturating_sub(1)),
                )?;
                return self.edit_linked(
                    std::slice::from_ref(&order[i].0),
                    TimingEdit::TrimTo(Edge::Left, start),
                );
            }
            SequenceEdit::Reorder { clip, start } => {
                let i = order.iter().position(|r| r.0 == clip).context("Select a clip")?;
                let moving = order.remove(i);
                let to = order.partition_point(|r| r.1 < start);
                order.insert(to, moving);
            }
            SequenceEdit::CloseGaps => (),
        }
        let mut at = 0;
        for (id, start, end) in order {
            self.edit_linked(&[id], TimingEdit::MoveBy(at - start))?;
            at += end - start;
        }
        Ok(())
    }
}

impl Project {
    pub fn edit_timing(&mut self, sid: &str, ids: &[String], edit: TimingEdit) -> Result<()> {
        self.source_mut(sid)?.edit_linked(ids, edit)?;
        self.resync_cuts();
        Ok(())
    }

    pub fn edit_sequence(&mut self, sid: &str, edit: SequenceEdit<'_>) -> Result<()> {
        self.source_mut(sid)?.sequence(edit)?;
        self.resync_cuts();
        Ok(())
    }

    pub fn drag_clips(&mut self, sid: &str, ids: &[String], drag: ClipDrag<'_>) -> Result<()> {
        let sc = self.source_mut(sid)?;
        let members = sc.related(ids, false)?;
        let delta = drag.resolve(sc, &members);
        let edit = match drag.edge {
            Some(edge) => TimingEdit::TrimBy(edge, delta),
            None => TimingEdit::MoveBy(delta),
        };
        sc.edit_members(&members, edit)?;
        // Links couple time only. Reordering picture layers must not change
        // the user's arrangement of companion audio tracks.
        if drag.edge.is_none()
            && let Some(before) = drag.before
        {
            sc.reorder(ids, Some(before))?;
        }
        self.resync_cuts();
        Ok(())
    }
}

impl Source {
    /// Resolve both edges before insertion, while the playhead still points to
    /// its original tick. A drop can extend the scene past its exclusive end.
    /// The second value identifies the guide to paint on the snapped edge.
    pub fn drop_target(
        &self,
        at: f64,
        length: i32,
        magnet: Option<Snap>,
        markers: impl Iterator<Item = i32>,
    ) -> (i32, Option<i32>) {
        let at = at.clamp(0., f64::from(MAX_TICKS));
        let mut target = (at.round() as i32, None);
        let Some(snap) = magnet.filter(|s| s.threshold.is_finite() && s.threshold > 0.) else {
            return target;
        };
        let radius = f64::from(snap.threshold);
        let mut best = radius;
        let mut consider = |stop: i32, offset: i32| {
            let candidate = stop.saturating_sub(offset);
            let distance = (f64::from(candidate) - at).abs();
            if (0..=MAX_TICKS).contains(&candidate) && distance < best {
                best = distance;
                target = (candidate, Some(stop));
            }
        };
        let edges = self
            .layers
            .iter()
            .filter(|l| !l.effect() && l.kind != "output")
            .flat_map(|l| [l.start, l.end()]);
        for stop in [snap.playhead, 0, self.ticks]
            .into_iter()
            .chain(markers)
            .chain(edges)
        {
            consider(stop, 0);
            if length > 0 {
                consider(stop, length);
            }
        }
        for offset in [0, length] {
            let edge = at + f64::from(offset);
            for beat in self
                .beats_from((edge - radius).floor() as i32)
                .take_while(|&t| f64::from(t) <= edge + radius)
            {
                consider(beat, offset);
            }
        }
        target
    }

    /// A scrub uses the fractional pointer position. Rounding it before the
    /// distance comparison changes the magnetic radius with zoom. Exclude the
    /// playhead itself, and keep clip ends exclusive even at a shared cut.
    pub fn scrub_target(&self, at: f64, radius: f64, markers: impl Iterator<Item = i32>) -> i32 {
        let last = self.ticks.saturating_sub(1).max(0);
        let at = at.clamp(0., f64::from(last));
        let mut target = at.round() as i32;
        if !radius.is_finite() || radius <= 0. {
            return target;
        }
        let beats = self
            .beats_from((at - radius).floor() as i32)
            .take_while(|&tick| f64::from(tick) <= at + radius);
        let edges = self
            .layers
            .iter()
            .filter(|l| !l.effect() && l.kind != "output")
            .flat_map(|l| [l.start, l.end()]);
        let mut best = radius;
        for tick in markers.chain(beats).chain(edges).chain([0, last]) {
            let distance = (f64::from(tick) - at).abs();
            if (0..=last).contains(&tick) && distance < best {
                best = distance;
                target = tick;
            }
        }
        target
    }
}

impl ClipDrag<'_> {
    fn resolve(&self, sc: &Source, members: &[String]) -> i32 {
        let moving = || sc.layers.iter().filter(|l| members.contains(&l.id));
        let mut delta = self.delta;
        if let Some(snap) = self.snap {
            let stops = [snap.playhead, 0, sc.ticks]
                .into_iter()
                .chain(sc.beats_from(0))
                .chain(
                    sc.layers
                        .iter()
                        .filter(|l| !members.contains(&l.id))
                        .flat_map(|l| [l.start, l.end()]),
                )
                .collect::<Vec<_>>();
            let mut best = snap.threshold;
            for l in moving() {
                for (side, t) in [(Edge::Left, l.start), (Edge::Right, l.end())] {
                    if self.edge.is_some_and(|e| e != side) {
                        continue;
                    }
                    for stop in &stops {
                        let candidate = *stop - t;
                        let dist = self.delta.abs_diff(candidate) as f32;
                        if dist < best {
                            best = dist;
                            delta = candidate;
                        }
                    }
                }
            }
        }
        for l in moving() {
            match self.edge {
                Some(Edge::Left) => {
                    delta = delta.min(l.length - 1);
                    if !l.repeat && matches!(l.kind.as_str(), "video" | "audio" | "scene") && l.speed > 0. {
                        delta = delta.max(-((l.offset / l.speed).max(0.).floor() as i32));
                    }
                }
                Some(Edge::Right) => delta = delta.max(1 - l.length),
                None => delta = delta.max(1 - l.end()),
            }
        }
        delta
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Catalog;
    use crate::timeline::Cut;

    fn linked() -> Result<(Project, String, [String; 2])> {
        let lib = Catalog::load()?;
        let mut doc = Project::blank("Timing");
        let id = doc.add_source(&lib, "Scene", false, 160)?;
        let mut picture = lib.create("video", "Video", 60)?;
        picture.start = 10;
        picture.offset = 13.;
        picture.prop_mut("visible")?.set(14, 1., true)?;
        let mut sound = lib.create("audio", "Audio", 60)?;
        sound.start = 10;
        sound.offset = 4.;
        let ids = [picture.id.clone(), sound.id.clone()];
        let sc = doc.source_mut(&id)?;
        sc.insert(picture);
        sc.insert(sound);
        sc.link(&ids[0], &ids[1..], true)?;
        Ok((doc, id, ids))
    }

    #[test]
    fn scrub_resolves_nearest_edge_beat_or_marker_without_snapping_to_itself() -> Result<()> {
        let (mut doc, id, _) = linked()?;
        let sc = doc.source_mut(&id)?;
        let mut beats = sc.beats();
        beats.ticks = vec![36, 76];
        sc.put_beats(beats)?;
        let target = |t| sc.scrub_target(t, 6.5, [40, 65].into_iter());
        assert_eq!(target(5.), 10);
        assert_eq!(target(60.), 65);
        assert_eq!(target(67.5), 65);
        assert_eq!(target(68.25), 70);
        assert_eq!(target(74.), 76);
        assert_eq!(target(34.), 36);
        assert_eq!(target(51.), 51);
        assert_eq!(target(0.2), 0);
        assert_eq!(target(999.), 159);
        Ok(())
    }

    #[test]
    fn asset_drop_snaps_either_end_or_keeps_the_exact_pointer_frame() -> Result<()> {
        let (mut doc, id, _) = linked()?;
        let sc = doc.source_mut(&id)?;
        let mut beats = sc.beats();
        beats.ticks = vec![36];
        sc.put_beats(beats)?;
        let snap = Some(Snap {
            playhead: 88,
            threshold: 3.5,
        });
        let drop = |at, len| sc.drop_target(at, len, snap, [50].into_iter());
        assert_eq!(drop(91.4, 60), (88, Some(88)));
        assert_eq!(drop(91.6, 60), (92, None));
        assert_eq!(drop(69., 60), (70, Some(70)));
        assert_eq!(drop(26., 60), (28, Some(88)));
        assert_eq!(drop(18., 50), (20, Some(70)));
        assert_eq!(drop(34., 80), (36, Some(36)));
        assert_eq!(drop(51., 80), (50, Some(50)));
        assert_eq!(drop(159.7, 60), (160, Some(160)));
        assert_eq!(drop(173., 60), (173, None));
        assert_eq!(sc.drop_target(90.6, 60, None, [91].into_iter()), (91, None));
        Ok(())
    }

    #[test]
    fn actions_follow_linked_locks_and_do_not_offer_empty_trims() -> Result<()> {
        let (mut doc, id, ids) = linked()?;
        let sc = doc.source_mut(&id)?;
        let choices = |sc: &Source, t| sc.playhead_edits(&ids[..1], t);
        assert_eq!(choices(sc, 9), PlayheadEdits::default());
        assert_eq!(
            choices(sc, 10),
            PlayheadEdits {
                trim_end: true,
                ..Default::default()
            }
        );
        assert_eq!(
            choices(sc, 69),
            PlayheadEdits {
                split: true,
                trim_start: true,
                trim_end: false
            }
        );
        assert_eq!(choices(sc, 70), PlayheadEdits::default());
        sc.layer_mut(&ids[1])?.locked = true;
        assert_eq!(choices(sc, 50), PlayheadEdits::default());
        sc.layer_mut(&ids[1])?.locked = false;
        sc.layer_mut(&ids[1])?.start = 80;
        let edits = choices(sc, 50);
        assert!(edits.split && !edits.trim_end);
        Ok(())
    }

    fn drag(edge: Option<Edge>, delta: i32) -> ClipDrag<'static> {
        ClipDrag {
            edge,
            delta,
            snap: None,
            before: None,
        }
    }

    #[test]
    fn drag_and_command_keep_linked_sound_keys_and_fade_in_sync() -> Result<()> {
        let (mut doc, id, ids) = linked()?;
        doc.add_transition(
            &id,
            Cut {
                incoming: ids[0].clone(),
                ..Default::default()
            },
            8,
        )?;
        let mut other = doc.clone();
        let mut d = drag(None, 8);
        d.snap = Some(Snap {
            playhead: 19,
            threshold: 2.,
        });
        doc.drag_clips(&id, &ids[..1], d)?;
        other.edit_timing(&id, &ids[1..], TimingEdit::MoveBy(9))?;
        assert_eq!(doc, other);
        assert_eq!(doc.cuts().first().map(|x| x.first), Some(19));
        let sc = doc.source(&id).context("Scene")?;
        assert!(ids.iter().all(|k| sc.layer(k).is_some_and(|l| l.start == 19)));
        assert!(
            sc.layer(&ids[0])
                .and_then(|l| l.prop("visible"))
                .is_some_and(|p| p.track.key(23))
        );
        Ok(())
    }

    #[test]
    fn absolute_trims_include_the_playhead_and_zero_delta_keeps_the_clip() -> Result<()> {
        let (mut doc, id, ids) = linked()?;
        let original = doc.clone();
        for side in [Edge::Left, Edge::Right] {
            doc.drag_clips(&id, &ids, drag(Some(side), 0))?;
        }
        assert_eq!(doc, original);
        doc.edit_timing(&id, &ids, TimingEdit::TrimTo(Edge::Left, 31))?;
        doc.edit_timing(&id, &ids, TimingEdit::TrimTo(Edge::Right, 31))?;
        let sc = doc.source(&id).context("Scene")?;
        assert!(
            ids.iter()
                .all(|k| sc.layer(k).is_some_and(|l| l.start == 31 && l.end() == 32))
        );
        Ok(())
    }

    #[test]
    fn shortest_source_handle_limits_group_and_a_locked_link_blocks_the_drag() -> Result<()> {
        let (mut doc, id, ids) = linked()?;
        doc.drag_clips(&id, &ids[..1], drag(Some(Edge::Left), -100))?;
        let sc = doc.source(&id).context("Scene")?;
        assert!(ids.iter().all(|k| sc.layer(k).is_some_and(|l| l.start == 6)));
        doc.source_mut(&id)?.layer_mut(&ids[1])?.locked = true;
        let saved = doc.clone();
        assert!(doc.drag_clips(&id, &ids[..1], drag(None, 20)).is_err());
        assert_eq!(doc, saved);
        Ok(())
    }
}
