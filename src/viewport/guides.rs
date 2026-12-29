// SPDX-License-Identifier: MPL-2.0
//! Geometry shared by the canvas, snap targets and requested review overlays.
//! All coordinates are in the caller's frame, without any viewport state.
use super::guide_code;
use emath::{Pos2, Rect, Vec2, pos2, vec2};

pub type Color = [u8; 4];
#[derive(Clone, Copy, Debug)]
pub enum Glyph {
    Circle,
    Note,
    Music,
    More,
}

fn fit_inside(r: Rect, aspect: f32) -> Rect {
    let w = r.width().min(r.height() * aspect).max(0.);
    Rect::from_center_size(r.center(), vec2(w, w / aspect))
}

#[derive(Default)]
pub struct Geometry {
    pub x: Vec<f32>,
    pub y: Vec<f32>,
    marks: Vec<(Pos2, Pos2, Color)>,
    blocks: Vec<(Rect, Color)>,
    /// Clockwise inner boundary. For social previews it excludes the controls.
    pub(crate) region: Vec<Pos2>,
    pub icons: Vec<(Pos2, f32, Glyph)>,
}
fn tint(hex: u32, alpha: u8) -> Color {
    let [_, red, green, blue] = hex.to_be_bytes();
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
        return [
            channel(red),
            channel(green),
            channel(blue),
            (opacity * 255.).round() as u8,
        ];
    }
    let coverage = (f32::from(alpha) / 255.).powf(1. / 2.2);
    [red, green, blue, (coverage * 255.).round() as u8]
}
impl Geometry {
    pub fn stops(&mut self, r: Rect, center: bool) {
        if center {
            self.x.push(r.center().x);
            self.y.push(r.center().y);
        }
        self.x.extend([r.left(), r.right()]);
        self.y.extend([r.top(), r.bottom()]);
    }
    fn outline(&mut self, r: Rect, c: Color) {
        self.stops(r, false);
        self.region = vec![r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()];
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
    pub fn make(canvas: Rect, name: &str) -> Self {
        Self::scaled(canvas, name, 1.)
    }
    pub(crate) fn scaled(canvas: Rect, name: &str, scale: f32) -> Self {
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
                    for delta in [Vec2::X * 8. * scale, Vec2::Y * 8. * scale] {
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
        self.region = vec![safe.left_top(), safe.right_top()];
        if rail.y < safe.bottom() {
            self.region
                .extend([pos2(safe.right(), rail.y), rail, pos2(rail.x, safe.bottom())]);
        } else {
            self.region.push(safe.right_bottom());
        }
        self.region.push(safe.left_bottom());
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
        for (i, icon) in [Glyph::Circle, Glyph::Note, Glyph::Music, Glyph::More]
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
                Rect::from_min_size(
                    pos2(safe.left(), y),
                    vec2(f.width() * portion, row * if i == 0 { 0.39 } else { 0.24 }),
                ),
                tint(0xffffff, 107),
            ));
        }
    }

    pub fn ink(&self, scale: f32) -> impl Iterator<Item = (Rect, Color)> + '_ {
        let halo = tint(0x191b20, 186);
        self.blocks
            .iter()
            .copied()
            .chain(self.marks.iter().flat_map(move |&(a, b, c)| {
                let base = Rect::from_two_pos(a, b);
                let normal = if a.x == b.x { Vec2::X } else { Vec2::Y } * scale;
                [
                    (base.expand2(normal * 1.5), halo),
                    (base.expand2(normal * 0.5), c),
                ]
            }))
    }
    pub fn icon_ink(&self) -> Color {
        tint(0xffffff, 173)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::viewport::GUIDE_NAMES;
    #[test]
    fn portrait_rules_are_fitted_and_follow_the_action_column() {
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(1920., 1080.));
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
}
