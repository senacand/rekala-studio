// SPDX-License-Identifier: MPL-2.0
//! The Timeline and layer menus share actions and eligibility. Keep unavailable
//! entries visible in the main menu and omit them from compact context menus.
use super::*;
pub(super) use rekala_studio::timeline::PlayheadEdits;

impl App {
    pub(super) fn playhead_edits(&self) -> PlayheadEdits {
        let focus = &self.e.focus;
        self.e
            .active()
            .map(|sc| sc.playhead_edits(&focus.selected, focus.time))
            .unwrap_or_default()
    }
}

pub(super) fn playhead_entries(edits: PlayheadEdits, many: bool) -> [Entry; 3] {
    let mut split = Entry::new(
        Icon::Split,
        if many {
            "Split selection at playhead"
        } else {
            "Split at playhead"
        },
        Action::Split,
    );
    split.enabled = edits.split;
    let mut start = Entry::new(
        Icon::In,
        if many {
            "Trim selected starts to playhead"
        } else {
            "Trim start to playhead"
        },
        Action::Trim(Edge::Left),
    );
    start.enabled = edits.trim_start;
    let mut end = Entry::new(
        Icon::Out,
        if many {
            "Trim selected ends to playhead"
        } else {
            "Trim end to playhead"
        },
        Action::Trim(Edge::Right),
    );
    end.enabled = edits.trim_end;
    [split, start, end]
}
