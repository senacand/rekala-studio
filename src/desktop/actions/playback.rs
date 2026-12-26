// SPDX-License-Identifier: MPL-2.0
//! Playback ranges, review markers and pre-render controls.
use super::*;

impl App {
    pub(super) fn review_note(&mut self, op: NoteAction) -> Result<()> {
        use NoteAction::*;
        let rename = matches!(op, Rename(_));
        match op {
            Pin => {
                let at = self
                    .e
                    .focus
                    .time
                    .saturating_add(timeline::timeline_origin(&self.e));
                self.e.mark("add", "", "", None)?;
                self.notify(&format!("Pinned {}", timecode(at)), false);
            }
            Resolve(mark) => {
                self.e.mark("delete", &mark, "", None)?;
            }
            Jump(mark) | Rename(mark) => {
                let marks = self.e.marks();
                let note = marks
                    .iter()
                    .find(|m| s(m, "id") == mark)
                    .context("Review note unavailable")?;
                let t = rekala_studio::scope::Scope::current(&self.e)?.local(int(note, "frame", 0));
                self.e.focus.playing = false;
                self.e.seek(t);
                self.e.focus.active_mark.clone_from(&mark);
                if rename {
                    self.dialogs
                        .push(Dialog::Marker(mark, s(note, "note").to_owned()));
                }
            }
            Add => self.dialogs.push(Dialog::Marker(String::new(), String::new())),
        }
        Ok(())
    }

    pub(super) fn seek_boundary(&mut self, end: bool) -> Result<()> {
        self.e.focus.playing = false;
        let t = if end { self.e.scene()?.ticks - 1 } else { 0 };
        self.jump_to(t);
        Ok(())
    }

    pub(super) fn set_range_edge(&mut self, start: bool) -> Result<()> {
        let time = self.e.focus.time;
        let end = self.e.scene()?.ticks - 1;
        let [lo, hi] = self.e.focus.range.unwrap_or([0, end]);
        self.e.focus.range = Some(if start {
            [time, if hi < time { end } else { hi }]
        } else {
            [if lo > time { 0 } else { lo }, time]
        });
        Ok(())
    }

    pub(super) fn set_scene_range(&mut self) -> Result<()> {
        let scope = rekala_studio::scope::Scope::current(&self.e)?;
        self.e.focus.range = Some([scope.local(scope.first), scope.local(scope.last)]);
        Ok(())
    }

    pub(super) fn jump_to_range(&mut self, start: bool, origin: Pos2) -> Result<()> {
        let [a, b] = self.e.focus.play_range(self.e.scene()?);
        self.jump_to(if start { a } else { b });
        self.time_action(timing::Command::Center, origin)?;
        Ok(())
    }

    pub(super) fn toggle_pre_render(&mut self) {
        let stop = self.preview.warm;
        self.e.live = true;
        self.e.focus.playing = false;
        self.preview.manage(if stop {
            CacheAction::Stop
        } else {
            CacheAction::Start
        });
        self.notify(
            if stop {
                "Pre-render paused"
            } else {
                "Caching from the playhead"
            },
            false,
        );
    }

    pub(super) fn cache_action(&mut self, cmd: CacheAction) {
        self.preview.manage(cmd);
        if cmd == CacheAction::Clear {
            self.notify("Cleared cached frames", false);
        }
    }
}
