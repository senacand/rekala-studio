// SPDX-License-Identifier: MPL-2.0
//! Stamp only the requested CPU copy. The renderer, playback cache and
//! video encoder always see the clean composition.
use super::{
    GUIDE_NAMES, guide_code, guide_label,
    guides::{Geometry, Glyph},
};
use anyhow::{Result, bail};
use emath::{Pos2, Rect, Vec2, vec2};
use image::{
    GrayImage, ImageBuffer, Luma, Pixel, Rgba,
    imageops::{FilterType, resize},
};

#[path = "../../assets/icon_grid.rs"]
mod atlas;

/// A frozen guide selection. Resolve "current" before leaving the editor thread.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize)]
#[serde(transparent)]
pub struct Guide(&'static str);

impl Guide {
    pub const OFF: Self = Self("off");
    pub fn resolve(input: &str, last: &str) -> Result<Self> {
        let name = if input == "current" {
            guide_code(guide_label(last))
        } else {
            input
        };
        if name == "off" {
            return Ok(Self::OFF);
        }
        if let Some(&(id, _)) = GUIDE_NAMES.iter().find(|(id, _)| *id == name) {
            return Ok(Self(id));
        }
        bail!("Unknown guide. Use current, off or a guide ID from get_context.reviewGuides")
    }
    pub fn label(self) -> Option<&'static str> {
        (self != Self::OFF).then(|| guide_label(self.0))
    }
    pub fn estimated(self) -> bool {
        matches!(self.0, "tiktok" | "reels" | "shorts" | "combined")
    }
    pub(crate) fn layout(self, w: u32, h: u32) -> Option<Overlay> {
        if self == Self::OFF || w == 0 || h == 0 {
            return None;
        }
        let frame = Rect::from_min_size(Pos2::ZERO, vec2(w as f32, h as f32));
        let scale = (frame.width().max(frame.height()) / 1200.).max(1.);
        Some(Overlay {
            layout: Geometry::scaled(frame, self.0, scale),
            frame,
            scale,
        })
    }
}

pub(crate) struct Overlay {
    frame: Rect,
    layout: Geometry,
    scale: f32,
}

impl Overlay {
    /// Fractions of the tile, clockwise from its top-left inner corner.
    /// Line grids have no enclosed region.
    #[cfg(any(feature = "mcp", test))]
    pub(crate) fn polygon(&self) -> Vec<[f64; 2]> {
        let fraction = |v: f32| (f64::from(v.clamp(0., 1.)) * 1_000_000.).round() / 1_000_000.;
        self.layout
            .region
            .iter()
            .map(|pt| {
                [
                    fraction(pt.x / self.frame.width()),
                    fraction(pt.y / self.frame.height()),
                ]
            })
            .collect()
    }

    /// Contact sheets use RGB. PNG previews can have transparent backgrounds.
    pub(crate) fn stamp<P: Pixel<Subpixel = u8>>(&self, image: &mut ImageBuffer<P, Vec<u8>>) {
        let mut put = |x, y, ink| {
            if let Some(pixel) = image.get_pixel_mut_checked(x, y) {
                let mut rgb = pixel.to_rgba();
                rgb.blend(&Rgba(ink));
                for (out, ch) in pixel.channels_mut().iter_mut().zip(rgb.0) {
                    *out = ch;
                }
            }
        };
        for (area, ink) in self.layout.ink(self.scale) {
            let bounds = area.intersect(self.frame);
            if !bounds.is_positive() {
                continue;
            }
            // Round opposing edges consistently so adjacent masks meet exactly.
            for y in bounds.top().round() as u32..bounds.bottom().round() as u32 {
                for x in bounds.left().round() as u32..bounds.right().round() as u32 {
                    put(x, y, ink);
                }
            }
        }
        for &(center, size, glyph) in &self.layout.icons {
            let bounds = Rect::from_center_size(center, Vec2::splat(size));
            if !self.frame.contains_rect(bounds) {
                continue;
            }
            let Some(tile) = tile(glyph) else { continue };
            let [r, g, b, a] = self.layout.icon_ink();
            let ink = resize(&tile, size as u32, size as u32, FilterType::Triangle);
            for (x, y, &Luma([coverage])) in ink.enumerate_pixels() {
                let alpha = ((coverage as u16 * a as u16 + 127) / 255) as u8;
                if alpha > 0 {
                    put(
                        bounds.left().round() as u32 + x,
                        bounds.top().round() as u32 + y,
                        [r, g, b, alpha],
                    );
                }
            }
        }
    }
}

/// Use the four original social glyphs even without a desktop or window.
fn tile(glyph: Glyph) -> Option<GrayImage> {
    let name = match glyph {
        Glyph::Circle => "Circle",
        Glyph::Music => "Music",
        Glyph::Note => "Note",
        Glyph::More => "More",
    };
    let index = include_str!("../../assets/icons.txt")
        .split(',')
        .position(|id| id.trim() == name)?;
    let alpha = include_bytes!("../../assets/icons.alpha");
    let origin = (index % atlas::COLS) * atlas::LARGE;
    let mut bytes = Vec::with_capacity(atlas::LARGE * atlas::LARGE);
    for row in 0..atlas::LARGE {
        let offset = (index / atlas::COLS * atlas::LARGE + row) * atlas::COLS * atlas::LARGE + origin;
        bytes.extend_from_slice(alpha.get(offset..offset + atlas::LARGE)?);
    }
    GrayImage::from_raw(atlas::LARGE as u32, atlas::LARGE as u32, bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::RgbaImage;

    #[test]
    fn choice_is_explicit_even_with_an_active_canvas_guide() -> Result<()> {
        assert!(Guide::OFF.layout(640, 360).is_none());
        assert_eq!(Guide::resolve("current", "Instagram Reels")?, Guide("reels"));
        assert_eq!(Guide::resolve("off", "Instagram Reels")?, Guide::OFF);
        assert!(Guide::resolve("typo", "Safe margins").is_err());
        for &(name, _) in &GUIDE_NAMES {
            let guide = Guide::resolve(name, "")?;
            for (w, h) in [(480, 270), (270, 480), (301, 301)] {
                let mut image = RgbaImage::new(w, h);
                let overlay = guide
                    .layout(w, h)
                    .ok_or_else(|| anyhow::anyhow!("{name} missing"))?;
                overlay.stamp(&mut image);
                assert!(image.pixels().any(|p| p[3] > 0), "{name}, {w}x{h}");
                assert!(
                    image.pixels().any(|p| p[3] == 0),
                    "{name} masked the entire frame"
                );
            }
        }
        Ok(())
    }
    #[test]
    fn vertical_social_bounds_match_the_viewer_including_the_action_column() -> Result<()> {
        let mask = Guide::resolve("shorts", "")?
            .layout(1080, 1920)
            .ok_or_else(|| anyhow::anyhow!("missing overlay"))?;
        let polygon = mask.polygon();
        assert_eq!(polygon.len(), 6);
        for [x, y] in [
            [48., 144.],
            [1032., 1160.],
            [930., 1160.],
            [930., 1600.],
            [48., 1600.],
        ] {
            assert!(
                polygon
                    .iter()
                    .any(|p| (p[0] - x / 1080.).abs() < 1e-6 && (p[1] - y / 1920.).abs() < 1e-6)
            );
        }
        assert_eq!(mask.layout.icons.len(), 4);
        for &(_, _, glyph) in &mask.layout.icons {
            assert!(tile(glyph).is_some_and(|img| img.as_raw().iter().any(|&v| v > 0)));
        }
        Ok(())
    }
    #[test]
    fn png_marks_are_opaque_enough_without_changing_the_rest_of_the_frame() -> Result<()> {
        let mut image = RgbaImage::new(900, 600);
        let mask = Guide::resolve("thirds", "")?
            .layout(900, 600)
            .ok_or_else(|| anyhow::anyhow!("missing overlay"))?;
        mask.stamp(&mut image);
        assert!(image.get_pixel(300, 60)[3] > 220);
        assert_eq!(*image.get_pixel(20, 20), Rgba([0; 4]));
        assert!(mask.polygon().is_empty());
        Ok(())
    }
}
