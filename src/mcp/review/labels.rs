// SPDX-License-Identifier: MPL-2.0
//! Contact-sheet captions use the same shaping and fallback fonts as titles.
//! Keep all caption pixels in the margins outside the sampled frame rectangles.
use crate::{animation::timecode, render::FontSamples};
use anyhow::Result;
use image::{
    RgbImage,
    imageops::{FilterType, resize},
};
use std::path::Path;

#[derive(Default)]
pub(super) struct Labels(FontSamples);
pub(super) enum Version {
    Before,
    After,
    Single,
}

impl Labels {
    pub fn heading(&mut self, img: &mut RgbImage, name: &str, mode: &str) -> Result<()> {
        let name: String = name
            .chars()
            .take(40)
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect();
        let text = format!("{name}    ·    {mode}    ·    60 Hz");
        let w = img.width().saturating_sub(28);
        self.draw(img, [14, 15, w], &text, [235, 237, 240])
    }
    pub fn frame(&mut self, img: &mut RgbImage, [x, y, w]: [u32; 3], frame: i32, tag: Version) -> Result<()> {
        let (prefix, ink) = match tag {
            Version::Before => ("Before   ", [228, 228, 224]),
            Version::After => ("After   ", [140, 234, 218]),
            Version::Single => ("", [140, 234, 218]),
        };
        let text = if w < 110 {
            format!("{prefix}{frame}f")
        } else {
            format!("{prefix}{}   ·   {frame}f", timecode(frame))
        };
        self.draw(img, [x + 6, y + 7, w.saturating_sub(12)], &text, ink)
    }
    fn draw(&mut self, img: &mut RgbImage, [x, y, width]: [u32; 3], text: &str, ink: [u8; 3]) -> Result<()> {
        if width == 0 {
            return Ok(());
        }
        let sample = self
            .0
            .preview(Path::new(""), String::new(), "Plus Jakarta Sans".into(), text)?;
        let scale = (13. / 62.0_f32)
            .min(width as f32 / sample.width() as f32)
            .min(18. / sample.height() as f32);
        let size = |px: u32| ((px as f32 * scale).round() as u32).max(1);
        let glyphs = resize(
            &sample,
            size(sample.width()).min(width),
            size(sample.height()).min(18),
            FilterType::Triangle,
        );
        let top = y + (18 - glyphs.height()) / 2;
        for (col, row, px) in glyphs.enumerate_pixels() {
            let alpha = u32::from(px[3]);
            if alpha == 0 {
                continue;
            }
            if let Some(rgb) = img.get_pixel_mut_checked(x + col, top + row) {
                for (c, target) in rgb.0.iter_mut().zip(ink) {
                    *c = ((u32::from(*c) * (255 - alpha) + u32::from(target) * alpha + 127) / 255) as u8;
                }
            }
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn long_headings_and_frame_labels_stay_in_their_own_rows() -> Result<()> {
        let mut sheet = RgbImage::new(460, 115);
        let mut labels = Labels::default();
        labels.heading(
            &mut sheet,
            "声を頂戴\r\nとても長い名前のシーン".repeat(4).as_str(),
            "Before and after",
        )?;
        labels.frame(&mut sheet, [14, 80, 94], 9000, Version::Before)?;
        let mut count = [0; 2];
        for (x, y, pixel) in sheet.enumerate_pixels() {
            if pixel.0 == [0; 3] {
                continue;
            }
            if y < 50 {
                assert!((14..446).contains(&x) && (15..33).contains(&y));
                count[0] += 1;
            } else {
                assert!((20..102).contains(&x) && (87..105).contains(&y));
                count[1] += 1;
            }
        }
        assert!(count.into_iter().all(|n| n > 0));
        Ok(())
    }
}
