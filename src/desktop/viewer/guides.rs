// SPDX-License-Identifier: MPL-2.0
//! Canvas guide controls, UI kit drawing and pointer snapping.
use super::*;
use rekala_studio::viewport::{
    GUIDE_NAMES,
    guides::{Geometry, Glyph},
};

pub(in crate::desktop) fn menu(active: &str) -> Vec<Entry> {
    let mut main = Vec::new();
    let mut other = Vec::new();
    for (id, name) in GUIDE_NAMES {
        let social = matches!(id, "tiktok" | "reels" | "shorts" | "combined");
        let note = match id {
            "safe" => "5% and 10% insets with a center mark",
            "thirds" => "Align subjects at the intersections",
            "center" => "Center a face, title or horizon",
            "golden" => "Place details at 38% or 62%",
            "tiktok" => "Estimated caption and action areas",
            "reels" => "Estimated Reels controls and caption",
            "shorts" => "Estimated description and action areas",
            "combined" => "Extra room for controls and longer captions",
            "grid" => "Divide the picture into eighths",
            "action" => "Keep important action inside the 5% margin",
            _ => "Preview a different frame shape",
        };
        let icon = if name == active {
            Icon::Check
        } else if social {
            Icon::Portrait
        } else {
            Icon::Guides
        };
        let row = Entry::new(icon, name, Action::Guide(name.to_owned()))
            .badge(if social { "9:16" } else { "" })
            .help(note);
        if matches!(
            id,
            "grid" | "action" | "square" | "portrait" | "vertical" | "cinema"
        ) {
            other.push(row)
        } else {
            main.push(row)
        }
    }
    main.push(
        Entry::new(
            Icon::Guides,
            "More guides",
            Action::More("More guides".into(), other),
        )
        .help("Grid, action safe and alternate aspect ratios"),
    );
    main
}

fn ink([r, g, b, a]: [u8; 4]) -> Color {
    Color::from_rgba_unmultiplied(r, g, b, a)
}
pub(super) fn show(p: &Painter, kit: &Kit, canvas: Rect, name: &str) {
    if name.is_empty() {
        return;
    }
    let g = Geometry::make(canvas, name);
    for (r, c) in g.ink(1.) {
        fill(p, r, ink(c));
    }
    for &(center, sz, glyph) in &g.icons {
        if p.clip_rect()
            .contains_rect(Rect::from_center_size(center, Vec2::splat(sz)))
        {
            let icon = match glyph {
                Glyph::Circle => Icon::Circle,
                Glyph::Note => Icon::Note,
                Glyph::Music => Icon::Music,
                Glyph::More => Icon::More,
            };
            kit.icon(p, center, icon, sz, ink(g.icon_ink()));
        }
    }
}

/// Only collect stops once, so the image moving under the pointer can
/// never chase itself as successive preview frames arrive.
pub(super) struct Snap {
    origin: Rect,
    stops: Geometry,
    x: Option<f32>,
    y: Option<f32>,
    horizontal: Option<bool>,
}
impl Snap {
    pub(super) fn begin(items: &[CanvasItem], selected: &[String], r: Rect, name: &str) -> Option<Self> {
        let mut origin = Rect::NOTHING;
        let mut stops = Geometry::make(r, name);
        for item in items {
            let box_rect = Rect::from_points(&item.corners().map(|v| to_screen(r, v)));
            if !box_rect.is_positive() || !box_rect.is_finite() {
                continue;
            }
            if selected.contains(&item.id) {
                origin = origin.union(box_rect);
            } else if r.intersects(box_rect) {
                stops.stops(box_rect, true);
            }
        }
        origin.is_positive().then_some(Self {
            origin,
            stops,
            x: None,
            y: None,
            horizontal: None,
        })
    }
    fn nearest(values: &[f32], middle: f32, half: f32, delta: f32) -> (f32, Option<f32>) {
        if delta.abs() < 0.1 {
            return (delta, None);
        }
        let mut best = 5.;
        let mut result = (delta, None);
        for &stop in values {
            let center = stop - middle - delta;
            let distance = if center.abs() > half * 0.5 {
                center - center.signum() * half
            } else {
                center
            };
            if distance.abs() < best {
                best = distance.abs();
                result = (delta + distance, Some(stop));
            }
        }
        result
    }
    pub(super) fn apply(&mut self, mut delta: Vec2, active: bool, mods: egui::Modifiers) -> Vec2 {
        self.x = None;
        self.y = None;
        if mods.shift {
            if delta.length_sq() > 1. {
                let horizontal = *self
                    .horizontal
                    .get_or_insert_with(|| delta.x.abs() > delta.y.abs());
                if horizontal { delta.y = 0. } else { delta.x = 0. }
            }
        } else {
            self.horizontal = None;
            if active && !mods.alt && !mods.command {
                let c = self.origin.center();
                (delta.x, self.x) = Self::nearest(&self.stops.x, c.x, self.origin.width() * 0.5, delta.x);
                (delta.y, self.y) = Self::nearest(&self.stops.y, c.y, self.origin.height() * 0.5, delta.y);
            }
        }
        delta
    }
    pub(super) fn paint(&self, p: &Painter, r: Rect) {
        let ink = rgb(0xf4f4f5);
        if let Some(x) = self.x {
            selection::safe_line(p, pos2(x, r.top()), pos2(x, r.bottom()), ink, 1.45);
        }
        if let Some(y) = self.y {
            selection::safe_line(p, pos2(r.left(), y), pos2(r.right(), y), ink, 1.45);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn align_edges_without_moving_an_untouched_axis() {
        assert_eq!(Snap::nearest(&[120.], 90., 10., 18.), (20., Some(120.)));
        assert_eq!(Snap::nearest(&[120.], 90., 10., 34.), (30., Some(120.)));
        assert_eq!(Snap::nearest(&[120.], 90., 10., 46.), (46., None));
        assert_eq!(Snap::nearest(&[120.], 118., 8., 0.), (0., None));
    }
    #[test]
    fn shift_latches_dominant_axis_and_alt_temporarily_releases_snap() {
        let mut snap = Snap {
            origin: rect(30., 30., 30., 40.),
            stops: Geometry::make(rect(0., 0., 200., 100.), ""),
            x: None,
            y: None,
            horizontal: None,
        };
        let a = vec2(16., 12.);
        assert_eq!(snap.apply(a, true, egui::Modifiers::SHIFT), vec2(16., 0.));
        assert_eq!(
            snap.apply(vec2(11., 33.), true, egui::Modifiers::SHIFT),
            vec2(11., 0.)
        );
        assert_eq!(
            snap.apply(vec2(53., 0.), true, egui::Modifiers::ALT),
            vec2(53., 0.)
        );
        assert_eq!(
            snap.apply(vec2(53., 0.), true, egui::Modifiers::NONE),
            vec2(55., 0.)
        );
    }
}
