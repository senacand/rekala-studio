// SPDX-License-Identifier: MPL-2.0
//! The ghost and the committed drop share one resolved start frame.
use super::*;
use rekala_studio::{scope::Scope, timeline::Snap};

impl App {
    pub(super) fn preview_media_drop(&self, ui: &Ui, point: DropPoint<'_>, id: &str) -> i32 {
        let DropPoint { a, sc, at, .. } = point;
        let length = self
            .e
            .project
            .asset(id)
            .filter(|asset| matches!(s(asset, "kind"), "video" | "audio"))
            .map_or(0, |asset| {
                rekala_studio::model::int(asset, "frames", sc.ticks).max(1)
            });
        let magnet = (self.tracks.snap && !ui.input(|i| i.modifiers.alt)).then_some(Snap {
            playhead: self.e.focus.time,
            threshold: SNAP_DISTANCE / a.ppf,
        });
        let scope = Scope::current(&self.e).ok();
        let markers = scope
            .iter()
            .flat_map(|s| self.e.timeline_marks(s).map(|(t, _)| t));
        let (start, guide) = sc.drop_target(a.fractional_tick(at.x), length, magnet, markers);
        let p = ui.painter();
        let c = self.kit.colors;
        let x = a.x(start);
        if length > 0 {
            let band = rect(a.r.left(), at.y - 12., a.r.width(), 24.);
            let ghost = a.span(band, start, start.saturating_add(length));
            fill(p, ghost, c.teal.gamma_multiply(0.28));
            border(p, ghost, c.teal);
        }
        let line = |tick| a.x(tick).min(a.r.right() - 1.);
        vline(p, a.r, line(start), c.teal);
        if let Some(edge) = guide {
            vline(p, a.r, line(edge), c.ink);
        }
        let origin = scope.map_or(0, |s| s.origin);
        let code = |tick: i32| timecode(origin.saturating_add(tick));
        let title = if length > 0 {
            format!("{}  –  {}", code(start), code(start.saturating_add(length)))
        } else {
            code(start)
        };
        let w = (measure(p, &title, 12.) + 18.).min(a.r.width());
        let badge = rect(
            x.min(a.r.right() - w).max(a.r.left()),
            (at.y - 43.).max(a.r.top()),
            w,
            25.,
        );
        fill(p, badge, c.active);
        border(p, badge, if guide.is_some() { c.teal } else { c.edge });
        center(p, badge, &title, 12., c.teal);
        start
    }
}
