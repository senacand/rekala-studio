// SPDX-License-Identifier: MPL-2.0
//! Viewer-only composition guides. A single geometry calculation defines
//! both the visible lines and the positions a dragged object can snap to.
use super::*;
use rekala_studio::viewport::{GUIDE_NAMES, guide_code};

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

#[derive(Default)]
struct Geometry {
    x: Vec<f32>,
    y: Vec<f32>,
    marks: Vec<(Pos2, Pos2, Color)>,
    blocks: Vec<(Rect, Color)>,
    icons: Vec<(Pos2, f32, Icon)>,
}
fn tint(hex: u32, alpha: u8) -> Color {
    let c = rgb(hex);
    if hex == 0x191b20 {
        // The original overlays composite in linear light. egui blends the
        // GUI in display space. Fit the scrim at a dark and a light sample
        // so framing remains legible over both shadows and highlights.
        let mix = f32::from(alpha) / 255.;
        let linear = |x: f32| ((x / 255. + 0.055) / 1.055).powf(2.4);
        let composite = |base: f32, fg: f32| {
            let light = linear(base) * (1. - mix) + linear(fg) * mix;
            255. * (1.055 * light.powf(1. / 2.4) - 0.055)
        };
        let weight = (composite(245., 27.) - composite(55., 27.)) / 190.;
        let opacity = (1. - weight).max(0.001);
        let channel = |v: u8| ((composite(55., f32::from(v)) - weight * 55.) / opacity).round() as u8;
        return Color::from_rgba_unmultiplied(
            channel(c.r()),
            channel(c.g()),
            channel(c.b()),
            (opacity * 255.).round() as u8,
        );
    }
    let coverage = (f32::from(alpha) / 255.).powf(1. / 2.2);
    Color::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (coverage * 255.).round() as u8)
}
impl Geometry {
    fn stops(&mut self, r: Rect, center: bool) {
        if center {
            self.x.push(r.center().x);
            self.y.push(r.center().y);
        }
        self.x.extend([r.left(), r.right()]);
        self.y.extend([r.top(), r.bottom()]);
    }
    fn outline(&mut self, r: Rect, c: Color) {
        self.stops(r, false);
        self.marks.extend([
            (r.left_top(), r.right_top(), c),
            (r.left_bottom(), r.right_bottom(), c),
            (r.left_top(), r.left_bottom(), c),
            (r.right_top(), r.right_bottom(), c),
        ]);
    }
    fn mask(&mut self, outer: Rect, inner: Rect, shade: Color) {
        for block in [
            Rect::from_min_max(outer.min, pos2(outer.right(), inner.top())),
            Rect::from_min_max(pos2(outer.left(), inner.bottom()), outer.max),
            Rect::from_min_max(pos2(outer.left(), inner.top()), inner.left_bottom()),
            Rect::from_min_max(inner.right_top(), pos2(outer.right(), inner.bottom())),
        ] {
            if block.is_positive() {
                self.blocks.push((block, shade));
            }
        }
    }
    fn make(canvas: Rect, name: &str) -> Self {
        let mut g = Self::default();
        g.stops(canvas, true);
        let c = tint(0x78e2d8, 209);
        let inset = |margin| canvas.shrink2(canvas.size() * margin);
        let id = guide_code(name);
        match id {
            "safe" | "action" => {
                g.outline(inset(0.05), c);
                if id == "safe" {
                    g.outline(inset(0.1), tint(0x78e2d8, 158));
                    for delta in [Vec2::X * 8., Vec2::Y * 8.] {
                        g.marks
                            .push((canvas.center() - delta, canvas.center() + delta, c));
                    }
                }
            }
            "center" | "thirds" | "golden" | "grid" => {
                let n = match id {
                    "center" => 2,
                    "grid" => 8,
                    _ => 3,
                };
                for i in 1..n {
                    let q = if id == "golden" {
                        if i == 1 { 0.381966 } else { 0.618034 }
                    } else {
                        i as f32 / n as f32
                    };
                    let pt = canvas.min + canvas.size() * q;
                    g.x.push(pt.x);
                    g.y.push(pt.y);
                    g.marks
                        .push((pos2(pt.x, canvas.top()), pos2(pt.x, canvas.bottom()), c));
                    g.marks
                        .push((pos2(canvas.left(), pt.y), pos2(canvas.right(), pt.y), c));
                }
            }
            "square" | "portrait" | "vertical" | "cinema" => {
                let aspect = match id {
                    "square" => 1.,
                    "portrait" => 0.8,
                    "vertical" => 9. / 16.,
                    _ => 2.39,
                };
                let f = fit_inside(canvas, aspect);
                g.mask(canvas, f, tint(0x191b20, 160));
                g.outline(f, c);
            }
            "tiktok" | "reels" | "shorts" | "combined" => g.social(canvas, id, c),
            _ => {}
        }
        g
    }
    fn social(&mut self, canvas: Rect, id: &str, c: Color) {
        // Estimates use a 1080 by 1920 reference. In a landscape video
        // show the actual portrait framing instead of stretching the mask.
        let f = fit_inside(canvas, 9. / 16.);
        let [left, top, w, h, rail_x, rail_y] = match id {
            "tiktok" => [60., 150., 960., 1330., 900., 800.],
            "reels" => [65., 180., 950., 1320., 910., 900.],
            "shorts" => [48., 144., 984., 1456., 930., 1160.],
            _ => [120., 288., 660., 960., 1080., 1920.],
        };
        let unit = f.width() / 1080.;
        let safe = Rect::from_min_size(f.min + vec2(left, top) * unit, vec2(w, h) * unit);
        let rail = f.min + vec2(rail_x, rail_y) * unit;
        self.mask(canvas, f, tint(0x191b20, 161));
        self.outline(f, tint(0xffffff, 214));
        self.mask(f, safe, tint(0x191b20, 120));
        self.stops(safe, false);
        self.marks.extend([
            (safe.left_top(), safe.right_top(), c),
            (safe.left_top(), safe.left_bottom(), c),
            (
                safe.left_bottom(),
                pos2(rail.x.min(safe.right()), safe.bottom()),
                c,
            ),
            (safe.right_top(), pos2(safe.right(), rail.y.min(safe.bottom())), c),
        ]);
        if rail.y >= safe.bottom() {
            return;
        }
        self.x.push(rail.x);
        self.y.push(rail.y);
        self.blocks
            .push((Rect::from_min_max(rail, safe.max), tint(0x191b20, 120)));
        self.marks.push((rail, pos2(safe.right(), rail.y), c));
        self.marks.push((rail, pos2(rail.x, safe.bottom()), c));
        if unit < 0.09 {
            return;
        }
        let step = (168. * unit).min((f.bottom() - rail.y) / 5.);
        for (i, icon) in [Icon::Circle, Icon::Note, Icon::Music, Icon::More]
            .into_iter()
            .enumerate()
        {
            let pt = pos2((rail.x + f.right()) * 0.5, rail.y + (i as f32 + 0.6) * step);
            self.icons.push((pt, (step * 0.43).round().max(9.), icon));
        }
        let row = (f.bottom() - safe.bottom()) * 0.17;
        for (i, portion) in [0.32, 0.66, 0.49].into_iter().enumerate() {
            let y = safe.bottom() + row * (1.1 + i as f32);
            self.blocks.push((
                rect(
                    safe.left(),
                    y,
                    f.width() * portion,
                    row * if i == 0 { 0.39 } else { 0.24 },
                ),
                tint(0xffffff, 107),
            ));
        }
    }
    fn draw(&self, p: &Painter, kit: &Kit) {
        for &(r, c) in &self.blocks {
            fill(p, r, c);
        }
        for &(a, b, c) in &self.marks {
            let base = Rect::from_two_pos(a, b);
            let normal = if a.x == b.x { Vec2::X } else { Vec2::Y };
            fill(p, base.expand2(normal * 1.5), tint(0x191b20, 186));
            fill(p, base.expand2(normal * 0.5), c);
        }
        for &(center, sz, icon) in &self.icons {
            if p.clip_rect()
                .contains_rect(Rect::from_center_size(center, Vec2::splat(sz)))
            {
                kit.icon(p, center, icon, sz, tint(0xffffff, 173));
            }
        }
    }
}
pub(super) fn show(p: &Painter, kit: &Kit, canvas: Rect, name: &str) {
    if !name.is_empty() {
        Geometry::make(canvas, name).draw(p, kit);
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
    fn portrait_rules_are_fitted_and_follow_the_action_column() {
        let screen = rect(0., 0., 1920., 1080.);
        let g = Geometry::make(screen, "TikTok");
        let left = 960. - 1080. * 9. / 32.;
        for x in [left, left + 60. * 0.5625, left + 900. * 0.5625] {
            assert!(g.x.iter().any(|&stop| (stop - x).abs() < 0.001));
        }
        assert!(g.y.contains(&450.));
        assert_eq!(g.icons.len(), 4);
        assert!(Geometry::make(screen, "All platforms").icons.is_empty());
        assert!(g.blocks.iter().all(|(q, _)| screen.contains_rect(*q)));
        for (_, label) in GUIDE_NAMES {
            let geometry = Geometry::make(screen, label);
            assert!(!geometry.marks.is_empty(), "{label}");
        }
    }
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
