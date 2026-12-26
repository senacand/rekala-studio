// SPDX-License-Identifier: MPL-2.0
//! Window geometry. Only user choices live in preferences. Hiding a panel or
//! constraining a small window must not change its requested size.
use super::{CursorIcon, Pos2, Rect, Sense, Ui, Vec2, area, egui, pos2, rect, region};
use serde::{Deserialize, Serialize};

const MAX_SIDE: f32 = 620.;
const BAR: f32 = 52.;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Sizes {
    #[serde(rename = "left")]
    library: f32,
    #[serde(rename = "right")]
    inspector: f32,
    #[serde(rename = "bottom")]
    timeline: f32,
    #[serde(rename = "header")]
    tracks: f32,
}

impl Default for Sizes {
    fn default() -> Self {
        Self {
            library: 260.,
            inspector: 288.,
            timeline: 0.,
            tracks: 276.,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct State {
    pub library: bool,
    pub inspector: bool,
    pub maximized: bool,
    /// Last measured origin, for commands opened without a pointer.
    origin: Pos2,
}

impl Default for State {
    fn default() -> Self {
        Self {
            library: true,
            inspector: true,
            maximized: false,
            origin: pos2(Sizes::default().library, BAR),
        }
    }
}

impl State {
    pub fn show_inspector(&mut self) {
        self.maximized = false;
        self.inspector = true;
    }
    pub fn show_library(&mut self) {
        self.maximized = false;
        self.library = true;
    }
    pub fn menu_anchor(&self) -> Pos2 {
        self.origin + egui::vec2(20., 40.)
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Layout {
    pub top: Rect,
    pub left: Rect,
    pub viewer: Rect,
    pub right: Rect,
    pub bottom: Rect,
}

/// A splitter edits the actual extent on screen, even if the preferred
/// extent is much larger. Its hit target need not be inside either panel.
struct Split {
    id: &'static str,
    min: f32,
    max: f32,
    default: f32,
    direction: Vec2,
}

impl Split {
    fn apply(&self, value: &mut f32, shown: f32, delta: Vec2, reset: bool) {
        let change = delta.dot(self.direction);
        if reset {
            *value = self.default;
        } else if change != 0. {
            *value = (shown + change).clamp(self.min, self.max.max(self.min));
        }
    }

    fn interact(&self, ui: &Ui, hit: Rect, shown: f32, value: &mut f32) {
        if shown <= 0. || !hit.is_positive() {
            return;
        }
        let cursor = if self.direction.x == 0. {
            CursorIcon::ResizeVertical
        } else {
            CursorIcon::ResizeHorizontal
        };
        let hit = region(ui, hit, self.id, Sense::click_and_drag())
            .on_hover_cursor(cursor)
            .on_hover_text("Drag to resize  ·  Double-click to reset");
        self.apply(value, shown, hit.drag_delta(), hit.double_clicked());
    }
}

struct Measure {
    layout: Layout,
    library: Split,
    inspector: Split,
    timeline: Split,
}

impl State {
    fn measure(&self, r: Rect, requested: Sizes) -> Measure {
        let (w, h) = (r.width().max(0.), r.height().max(0.));
        let bar = BAR.min(h);
        let narrow = w < 1110.;
        let min_viewer = if narrow { 448. } else { 550. };
        let default = Sizes::default();
        let base_left = if narrow { 218. } else { default.library };
        let base_right = if narrow { 250. } else { default.inspector };
        // Below the supported window size (e.g. during minimization),
        // collapse panels in place rather than returning intersecting rects.
        let mut left = if self.library && !self.maximized {
            base_left
        } else {
            0.
        };
        let mut right = if self.inspector && !self.maximized {
            base_right
        } else {
            0.
        };
        if w < left + right + min_viewer {
            right = 0.;
        }
        if w < left + min_viewer {
            left = 0.;
        }
        let extra = |base: f32, want: f32| {
            if base > 0. {
                (want.min(MAX_SIDE) - base).max(0.)
            } else {
                0.
            }
        };
        let a = extra(left, requested.library);
        let b = extra(right, requested.inspector);
        let spare = (w - left - right - min_viewer).max(0.);
        let portion = (spare / (a + b).max(1.)).min(1.);
        left += (a * portion).floor();
        right += (b * portion).floor();

        let (minimum, reserve) = if h < 710. { (175., 240.) } else { (292., 359.) };
        let room = (h - bar - reserve).max(minimum);
        let bottom = if self.maximized || h < bar + minimum + reserve {
            0.
        } else if requested.timeline > 0. {
            requested.timeline.clamp(minimum, room)
        } else {
            (h * 0.38).floor().clamp(minimum, 475f32.min(room))
        };
        let body = h - bar - bottom;
        let layout = Layout {
            top: area(r, 0., 0., w, bar),
            left: area(r, 0., bar, left, body),
            right: area(r, w - right, bar, right, body),
            viewer: area(r, left, bar, w - left - right, body),
            bottom: area(r, 0., h - bottom, w, bottom),
        };
        Measure {
            layout,
            library: Split {
                id: "left edge",
                min: base_left,
                max: (w - right - min_viewer).min(MAX_SIDE),
                default: default.library,
                direction: Vec2::X,
            },
            inspector: Split {
                id: "right edge",
                min: base_right,
                max: (w - left - min_viewer).min(MAX_SIDE),
                default: default.inspector,
                direction: -Vec2::X,
            },
            timeline: Split {
                id: "timeline top",
                min: minimum,
                max: room,
                default: default.timeline,
                direction: -Vec2::Y,
            },
        }
    }

    pub fn layout(&mut self, ui: &Ui, r: Rect, sizes: &mut Sizes) -> Layout {
        let measured = self.measure(r, *sizes);
        let layout = measured.layout;
        self.origin = layout.viewer.min;
        let body = layout.viewer.height();
        let left = layout.left.width();
        measured.library.interact(
            ui,
            area(layout.left, left - 3., 0., 6., body),
            left,
            &mut sizes.library,
        );
        measured.inspector.interact(
            ui,
            area(layout.right, -3., 0., 6., body),
            layout.right.width(),
            &mut sizes.inspector,
        );
        measured.timeline.interact(
            ui,
            area(layout.bottom, 0., -3., r.width(), 6.),
            layout.bottom.height(),
            &mut sizes.timeline,
        );
        layout
    }
}

impl Sizes {
    pub fn reset_timeline(&mut self) {
        self.timeline = Self::default().timeline;
    }

    pub fn track_header(&mut self, ui: &Ui, timeline: Rect, bar_height: f32) -> f32 {
        let split = Split {
            id: "track divider",
            min: 226.,
            max: (timeline.width() * 0.44).clamp(226., MAX_SIDE),
            default: Self::default().tracks,
            direction: Vec2::X,
        };
        let shown = self.tracks.clamp(split.min, split.max);
        let hit = rect(
            timeline.left() + shown - 3.,
            timeline.top() + bar_height,
            6.,
            timeline.height() - bar_height - 2.,
        );
        split.interact(ui, hit, shown, &mut self.tracks);
        shown
    }
}

// The original workspace uses one design point per logical pixel until
// either dimension would cut into the minimum working area. Keep OS DPI
// separate. egui scales painting, text editing, and pointer input together.
fn workspace_zoom(available: Vec2) -> f32 {
    if !available.is_finite() || available.min_elem() <= 0. {
        return 1.;
    }
    (available.x / 1248.).min(available.y / 710.).clamp(0.5, 1.)
}

pub(super) fn fit_workspace(ctx: &egui::Context) {
    let zoom = ctx.zoom_factor();
    // content_rect is already expressed in zoomed points. Undo that
    // scale before solving for the next frame to avoid a resize loop.
    let size = ctx.content_rect().size() * zoom;
    if size.min_elem() <= 1. {
        return;
    }
    let target = workspace_zoom(size);
    if (target - zoom).abs() > 0.0001 {
        ctx.set_zoom_factor(target);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn small_large_and_hidden_panels_never_intersect() {
        for mask in 0u8..8 {
            let state = State {
                library: mask & 1 > 0,
                inspector: mask & 2 > 0,
                maximized: mask & 4 > 0,
                ..Default::default()
            };
            for (w, h) in [
                (1., 1.),
                (650., 401.),
                (990., 664.),
                (1248., 710.),
                (1536., 864.),
                (3440., 1440.),
            ] {
                let bounds = rect(17., 31., w, h);
                for desired in [-100., 0., 400., 10000.] {
                    let sizes = Sizes {
                        library: desired,
                        inspector: desired,
                        timeline: desired,
                        tracks: desired,
                    };
                    let layout = state.measure(bounds, sizes).layout;
                    let mut area = 0.;
                    for panel in [
                        layout.top,
                        layout.left,
                        layout.viewer,
                        layout.right,
                        layout.bottom,
                    ] {
                        assert!(bounds.contains_rect(panel), "{panel:?} outside {bounds:?}");
                        area += panel.area();
                    }
                    assert!((area - bounds.area()).abs() < 0.5);
                    assert_eq!(layout.left.right(), layout.viewer.left());
                    assert_eq!(layout.viewer.right(), layout.right.left());
                    assert_eq!(layout.top.bottom(), layout.viewer.top());
                    assert_eq!(layout.viewer.bottom(), layout.bottom.top());
                    if w >= 1248. {
                        assert!(layout.viewer.width() >= 550.);
                    }
                    if state.maximized {
                        assert_eq!(layout.viewer.width(), w);
                        assert_eq!(layout.bottom.height(), 0.);
                    }
                }
            }
        }
    }

    #[test]
    fn dragging_and_reset_respect_direction_and_limits() {
        let mut sizes = Sizes::default();
        let state = State::default();
        let m = state.measure(rect(0., 0., 1536., 864.), sizes);
        assert_eq!(m.layout.viewer, rect(260., 52., 988., 484.));
        m.inspector
            .apply(&mut sizes.inspector, 288., -Vec2::X * 80., false);
        assert_eq!(sizes.inspector, 368.);
        m.timeline.apply(&mut sizes.timeline, 328., Vec2::Y * 200., false);
        assert_eq!(sizes.timeline, 292.);
        m.library.apply(&mut sizes.library, 260., Vec2::X * 900., false);
        assert_eq!(sizes.library, 620.);
        let m = state.measure(rect(0., 0., 1248., 710.), sizes);
        assert!(m.layout.left.width() < sizes.library);
        m.library
            .apply(&mut sizes.library, m.layout.left.width(), Vec2::ZERO, false);
        assert_eq!(sizes.library, 620.);
        m.library
            .apply(&mut sizes.library, m.layout.left.width(), Vec2::X, true);
        assert_eq!(sizes.library, 260.);
    }
}
