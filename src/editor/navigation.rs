// SPDX-License-Identifier: MPL-2.0
//! Navigate source definitions and placements, retaining their independent clocks.
use super::*;

impl Editor {
    pub fn seek(&mut self, t: i32) {
        self.focus.time = t.clamp(0, self.active().map_or(0, |s| s.ticks.saturating_sub(1).max(0)));
    }
    /// Pointer scrubbing can snap. Explicit jumps, playback, frame stepping
    /// and MCP seeks always use the exact requested tick.
    pub fn scrub(&mut self, at: f64, radius: f64) {
        if !at.is_finite() {
            return;
        }
        let Some(scene) = self.active() else { return };
        let scope = (radius > 0.)
            .then(|| crate::scope::Scope::current(self).ok())
            .flatten();
        let marks = scope
            .iter()
            .flat_map(|scope| self.timeline_marks(scope).map(|(time, _)| time));
        let target = scene.scrub_target(at, radius, marks);
        self.focus.playing = false;
        self.seek(target);
    }
    pub fn bookmark(&self, path: &str) -> Option<[i32; 2]> {
        if path == self.focus.location() {
            self.focus.range
        } else {
            self.ranges.get(path).copied()
        }
    }
    fn recall_marks(&mut self) {
        let limit = self.active().map_or(0, |s| s.ticks);
        self.focus.range = Focus::checked_range(self.ranges.get(&self.focus.location()).copied(), limit);
    }
    pub(super) fn remember_position(&mut self) {
        let path = self.focus.location();
        if let Some(marked) = self.focus.range {
            self.ranges.insert(path, marked);
        } else {
            self.ranges.remove(&path);
        }
        // A placement uses the parent clock. Its cursor must never overwrite
        // the bookmark of an independently opened source.
        if self.focus.parents.is_empty() && !self.focus.source.is_empty() {
            self.positions.insert(self.focus.source.clone(), self.focus.time);
        }
    }
    pub fn open_source(&mut self, id: &str, placement: Option<&str>) -> Result<()> {
        self.remember_position();
        let target = self.project.source(id).context("Source not found")?;
        let mut at = self
            .positions
            .get(&target.id)
            .copied()
            .unwrap_or_default()
            .clamp(0, target.ticks - 1);
        if let Some(key) = placement {
            let sc = self.scene()?;
            let l = sc.layer(key).context("Missing placement")?;
            ensure!(
                l.source == target.id
                    && (matches!(l.kind.as_str(), "scene" | "set") || b(&l.meta, "sceneTexture")),
                "Invalid placement"
            );
            let (_, span) = l.scene_interval();
            let parent = if span.contains(&self.focus.time) {
                self.focus.time
            } else {
                span.start
            };
            at = l.time(l.input_tick(parent), target.ticks);
            if target.is_set {
                at = at
                    .saturating_add(l.f("phase", self.focus.time, 0.) as i32)
                    .rem_euclid(target.ticks)
            }
            self.focus.parents.push(Visit {
                source: sc.id.clone(),
                layer: l.id.clone(),
                time: self.focus.time,
                workspace: self.focus.workspace,
            });
        } else {
            self.focus.parents.clear();
        }
        self.focus.workspace = if target.is_set {
            Workspace::World
        } else {
            Workspace::Canvas
        };
        self.focus.source = target.id.clone();
        self.focus.time = at;
        self.focus.select(vec![]);
        self.recall_marks();
        self.focus.playing = false;
        Ok(())
    }
    pub fn back(&mut self) -> Result<()> {
        self.remember_position();
        let visit = self.focus.parents.pop().context("No parent Scene")?;
        let l = self
            .project
            .source(&visit.source)
            .and_then(|s| s.layer(&visit.layer))
            .context("Placement no longer exists")?;
        let (_, span) = l.scene_interval();
        let t = l
            .parent_tick(self.focus.time)
            .filter(|_| !span.is_empty())
            .map_or(visit.time, |t| t.clamp(span.start, span.end.saturating_sub(1)));
        self.focus.source = visit.source;
        self.focus.select(vec![visit.layer]);
        self.focus.workspace = visit.workspace;
        self.recall_marks();
        self.focus.playing = false;
        self.seek(t);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrub_uses_parent_markers_only_when_inside_a_placement() -> Result<()> {
        let mut e = Editor::empty(Arc::new(Catalog::load()?));
        e.file = Some("example.rekala".into());
        let outer = e.add_source("Film", false, 1000)?;
        let child = e.add_source("Detail", false, 180)?;
        e.seek(30);
        e.mark("add", "", "Independent note", None)?;
        e.open_source(&outer, None)?;
        let layer = e.add("scene", "Detail", "", &child, 70)?;
        e.seek(140);
        e.mark("add", "", "Placement note", None)?;
        e.open_source(&child, Some(&layer))?;
        e.scrub(72., 4.);
        assert_eq!(e.focus.time, 70);
        e.scrub(32., 4.);
        assert_eq!(e.focus.time, 32);
        e.open_source(&child, None)?;
        e.scrub(72., 4.);
        assert_eq!(e.focus.time, 72);
        e.scrub(32., 4.);
        assert_eq!(e.focus.time, 30);
        e.seek(32);
        assert_eq!(e.focus.time, 32);
        Ok(())
    }
}
