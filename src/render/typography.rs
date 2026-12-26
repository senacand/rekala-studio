// SPDX-License-Identifier: MPL-2.0
//! Font shaping and reusable glyph coverage. A change to color, reveal or outline never reshapes text.
use crate::model::*;
use anyhow::{Context, Result, ensure};
use coverage::Coverage;
use std::{collections::HashMap, sync::Arc};
mod coverage;
mod faces;
mod layout;
pub use faces::Fonts;
pub(crate) use faces::verify_typeface;
use layout::Layout;

pub(super) mod atlas;
mod bitmap;
#[cfg(test)]
mod tests {
    use super::*;
    fn sample(family: &str, weight: u16, word: &str) -> Key {
        Key {
            path: String::new(),
            seed: 0,
            wander: 0,
            word: word.to_owned(),
            family: family.into(),
            weight,
            italic: false,
            tracking: 0,
            leading: 1000,
            align: 0,
            wrap: 0,
            unit: 0,
            underline: false,
            strike: false,
        }
    }
    fn mass(mask: &Mask) -> u64 {
        mask.data.pixels().map(|p| u64::from(p.0[0])).sum()
    }
    #[test]
    fn shaped_clusters_keep_their_coverage_and_reveal_order() -> Result<()> {
        let mut fonts = Fonts::new();
        let base = sample("Plus Jakarta Sans", 400, "Ao\nAo");
        let mask = fonts.render(&base, std::path::Path::new("."))?;
        assert!(mass(&mask) > 0);
        assert_eq!((mask.lines, mask.units), (2., 4.));
        for bucket in [32, 96, 159, 223] {
            assert!(mask.data.pixels().any(|p| p.0[0] == 255 && p.0[1] == bucket));
        }
        Ok(())
    }
    #[test]
    fn layout_counts_clusters_words_and_crlf_lines() -> Result<()> {
        let mut fonts = Fonts::new();
        let mut k = sample("Plus Jakarta Sans", 400, "a\u{301}b x\r\ny");
        let shape = fonts.layout(&k)?;
        assert_eq!(shape.widths.len(), 2);
        assert_eq!(shape.units, 4);
        for (mode, want) in [(1, 3), (2, 2)] {
            k.unit = mode;
            let shape = fonts.layout(&k)?;
            assert_eq!(shape.units, want);
            assert!(shape.glyphs.iter().all(|g| g.unit > 0 && g.unit <= want));
        }
        Ok(())
    }
    #[test]
    fn project_face_preserves_fallback_boundaries_and_unrecognized_text() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        std::fs::write(
            tmp.path().join("sample.ttf"),
            include_bytes!("../../assets/PlusJakartaSans.ttf"),
        )?;
        let font = crate::media::analyze(&tmp.path().join("sample.ttf"))?;
        assert_eq!(s(&font, "kind"), "font");
        let mut fonts = Fonts::new();
        let mut key = sample("Plus Jakarta Sans", 500, "A\u{10ffff}Z");
        key.path = "sample.ttf".into();
        let mask = fonts.render(&key, tmp.path())?;
        assert_eq!(mask.units, 3.);
        assert!(mass(&mask) > 0);
        Ok(())
    }
    #[test]
    fn device_variable_faces_have_all_the_letters_and_follow_weight() -> Result<()> {
        let names = crate::appearance::installed_fonts();
        let Some(family) = ["Allo Variable", "Bahnschrift", "Segoe UI Variable"]
            .into_iter()
            .find(|name| names.iter().any(|s| s == name))
        else {
            return Ok(());
        };
        let mut fonts = Fonts::new();
        let root = std::path::Path::new(".");
        let mut light = 0;
        let mut bold = 0;
        for letter in ["A", "a", "1", "2", "3", "S", "t", "u", "d", "i", "o"] {
            let l = mass(&fonts.render(&sample(family, 300, letter), root)?);
            let b = mass(&fonts.render(&sample(family, 700, letter), root)?);
            assert!(l > 0 && b > 0, "Missing {letter} in {family}");
            light += l;
            bold += b;
        }
        assert!(bold > light);
        Ok(())
    }
}
#[derive(Hash, PartialEq, Eq, Clone, Debug)]
pub struct Key {
    path: String,
    seed: i32,
    wander: i32,
    word: String,
    family: String,
    weight: u16,
    italic: bool,
    tracking: i32,
    leading: i32,
    align: i32,
    wrap: i32,
    unit: i32,
    underline: bool,
    strike: bool,
}
fn title_case(text: &str) -> String {
    let mut leading = true;
    let mut out = String::with_capacity(text.len());
    for c in text.to_lowercase().chars() {
        if c.is_alphabetic() {
            if leading {
                out.extend(c.to_uppercase());
            } else {
                out.push(c);
            }
            leading = false;
        } else {
            if !c.is_numeric() && !matches!(c, '\'' | '’' | '\u{0300}'..='\u{036f}') {
                leading = true;
            }
            out.push(c);
        }
    }
    out
}
#[test]
fn honors_title_case_and_keeps_caption_breaks() {
    assert_eq!(
        title_case("DON'T LET GO|one more\nİSTANBUL"),
        "Don't Let Go|One More\nİstanbul".replace('İ', "I\u{307}")
    );
}
impl Key {
    pub fn from(view: &super::View<'_>, row: &Layer, t: i32) -> Self {
        let text = row.caption();
        let word = match row.f("capital", t, 0.) as i32 {
            1 => text.to_uppercase(),
            2 => text.to_lowercase(),
            3 => title_case(text),
            _ => text.to_owned(),
        };
        let family = s(&row.meta, "fontFamily");
        let limit = if row.f("wrap", t, 0.) >= 0.5 {
            (row.f("width", t, 1.) * 540. / row.f("fontSize", t, 0.).max(24.) * 100.).round() as i32
        } else {
            0
        };
        let path = view
            .project
            .asset(s(&row.meta, "fontId"))
            .map_or("", |a| s(a, "path"))
            .to_owned();
        Self {
            path,
            seed: row.f("letterSeed", t, 0.).round() as i32,
            wander: (row.f("wander", t, 0.) * 1000.) as i32,
            word,
            family: if family.is_empty() {
                "Segoe UI".into()
            } else {
                family.to_string()
            },
            weight: row.f("weight", t, 550.) as u16,
            italic: row.f("italic", t, 0.) >= 0.5,
            tracking: (row.f("spacing", t, 0.) * 1000.).round() as i32,
            leading: (row.f("leading", t, 1.) * 1000.).round() as i32,
            align: row.f("align", t, 1.) as i32,
            wrap: limit,
            unit: row.f("readUnit", t, 0.) as i32,
            underline: row.f("underline", t, 0.) > 0.5,
            strike: row.f("strike", t, 0.) > 0.5,
        }
    }
}
pub struct Mask {
    pub bounds: Option<[f32; 2]>,
    pub data: image::RgbaImage,
    pub lines: f32,
    pub em: f32,
    pub units: f32,
}
impl Fonts {
    pub fn render(&mut self, key: &Key, root: &std::path::Path) -> Result<Mask> {
        self.render_at(key, root, 192.)
    }
    fn render_at(&mut self, key: &Key, root: &std::path::Path, max_em: f32) -> Result<Mask> {
        if key.path.to_ascii_lowercase().ends_with(".mvfont") {
            return self.bitmap(key, root)?.render(key);
        }
        self.load_project_font(&key.path, root)?;
        let Layout {
            mut glyphs,
            widths,
            units: unit,
            leading,
        } = self.layout(key)?;
        let lines = widths.len() as f32;
        if glyphs.is_empty() {
            return Ok(Mask {
                bounds: None,
                data: image::RgbaImage::new(1, 1),
                em: 1.,
                lines,
                units: 1.,
            });
        }
        let longest = widths.iter().fold(0f32, |a, b| a.max(*b));
        let em = (3500. / longest.max(lines * leading).max(1.)).clamp(2., max_em);
        let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        let mut masks = HashMap::new();
        let mut memory = 0usize;
        for g in &mut glyphs {
            let width = widths.get(g.line).copied().context("Missing line")?;
            g.x = (g.x + (longest - width) * (key.align.clamp(0, 2) as f32 * 0.5)) * em;
            g.y *= em;
            let m = match masks.entry((Arc::as_ptr(&g.face), g.id)) {
                std::collections::hash_map::Entry::Occupied(h) => h.into_mut(),
                std::collections::hash_map::Entry::Vacant(h) => {
                    let mask = Coverage::new(&g.face, g.id, em, key.weight)?;
                    memory += mask.pixels.len();
                    ensure!(
                        memory <= 64 * 1024 * 1024,
                        "Text layer contains too many large glyphs"
                    );
                    h.insert(mask)
                }
            };
            let left = g.x.round() as i32 + m.left;
            let top = g.y.round() as i32 + m.top;
            x0 = x0.min(left);
            y0 = y0.min(top);
            x1 = x1.max(left + m.width as i32);
            y1 = y1.max(top + m.height as i32);
            if key.underline {
                y1 = y1.max((g.y + em * 0.13).ceil() as i32);
            }
        }
        let w = (x1 - x0).max(1) as u32;
        let h = (y1 - y0).max(1) as u32;
        ensure!(
            w <= 8192 && h <= 8192 && (w as u64 * h as u64) <= 18_000_000,
            "Text is too large for a single texture"
        );
        let mut texture = image::RgbaImage::new(w, h);
        for g in &glyphs {
            let m = masks
                .get(&(Arc::as_ptr(&g.face), g.id))
                .context("Missing glyph mask")?;
            let x = g.x.round() as i32 + m.left - x0;
            let y = g.y.round() as i32 + m.top - y0;
            let along = ((g.unit as f32 - 0.5) / unit.max(1) as f32 * 255.).round() as u8;
            for (i, alpha) in m.pixels.iter().enumerate() {
                if *alpha == 0 || m.width == 0 {
                    continue;
                }
                let px = x + (i % m.width) as i32;
                let py = y + (i / m.width) as i32;
                if let Some(p) = texture.get_pixel_mut_checked(px as u32, py as u32)
                    && *alpha > p.0[0]
                {
                    *p = image::Rgba([
                        *alpha,
                        ((u16::from(*alpha) * u16::from(along) + 127) / 255) as u8,
                        0,
                        255,
                    ]);
                }
            }
        }
        for (index, width) in widths.iter().enumerate() {
            let off = (*width - longest) * (-0.5 * key.align as f32);
            for (enabled, rise) in [(key.underline, 0.09), (key.strike, -0.28)] {
                if !enabled {
                    continue;
                }
                let a = (off * em) as i32 - x0;
                let b = a + (*width * em) as i32;
                let y = ((index as f32 * leading + rise) * em) as i32 - y0;
                for sy in y..y + (em * 0.055).ceil() as i32 {
                    for sx in a..b {
                        if let Some(p) = texture.get_pixel_mut_checked(sx as u32, sy as u32) {
                            *p = image::Rgba([255, (sx as f32 / w as f32 * 255.) as u8, 0, 255]);
                        }
                    }
                }
            }
        }
        Ok(Mask {
            bounds: None,
            data: texture,
            em,
            lines,
            units: unit.max(1) as f32,
        })
    }
}

pub(super) fn verify_bitmap(path: &std::path::Path) -> anyhow::Result<()> {
    bitmap::Bitmap::read(path).map(|_| ())
}
/// A worker-local font database and bounded face cache shared by the
/// typeface chooser and asset previews. No glyph shaping on the UI thread.
#[derive(Default)]
pub struct FontSamples(Option<Fonts>);
impl FontSamples {
    pub fn sample(
        &mut self,
        root: &std::path::Path,
        path: String,
        family: String,
    ) -> Result<image::RgbaImage> {
        self.preview(root, path, family, "Aa 123 · Studio")
    }
    pub fn preview(
        &mut self,
        root: &std::path::Path,
        path: String,
        family: String,
        example: &str,
    ) -> Result<image::RgbaImage> {
        let key = Key {
            path,
            seed: 0,
            wander: 0,
            word: example.to_owned(),
            family,
            weight: 400,
            italic: false,
            tracking: 0,
            leading: 1000,
            align: 0,
            wrap: 0,
            unit: 0,
            underline: false,
            strike: false,
        };
        let mut data = self
            .0
            .get_or_insert_with(Fonts::new)
            .render_at(&key, root, 62.)?
            .data;
        let mut min = [u32::MAX; 2];
        let mut max = [0; 2];
        for (x, y, p) in data.enumerate_pixels_mut() {
            let alpha = p.0[0];
            *p = image::Rgba([255, 255, 255, alpha]);
            if alpha > 0 {
                min[0] = min[0].min(x);
                min[1] = min[1].min(y);
                max[0] = max[0].max(x);
                max[1] = max[1].max(y);
            }
        }
        ensure!(min[0] <= max[0] && min[1] <= max[1], "No letters in the preview");
        let area = image::imageops::crop_imm(&data, min[0], min[1], max[0] - min[0] + 1, max[1] - min[1] + 1);
        Ok(area.to_image())
    }
}
