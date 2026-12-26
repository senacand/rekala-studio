// SPDX-License-Identifier: MPL-2.0
//! One coverage mask per distinct glyph in a title. The outline uses the
//! same variation coordinates as the shaped advances, including on CFF2.
use super::faces::{FaceData, weight_location};
use anyhow::{Context, Result, ensure};
use skrifa::{
    GlyphId, MetadataProvider,
    instance::Size,
    outline::{DrawSettings, OutlinePen},
};
use vello_cpu::{
    Pixmap, RenderContext, Resources, color,
    kurbo::{Affine, BezPath},
};

#[derive(Default)]
struct Outline(BezPath);
impl OutlinePen for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to((f64::from(x), -f64::from(y)));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to((f64::from(x), -f64::from(y)));
    }
    fn quad_to(&mut self, u: f32, v: f32, x: f32, y: f32) {
        self.0
            .quad_to((f64::from(u), -f64::from(v)), (f64::from(x), -f64::from(y)));
    }
    fn curve_to(&mut self, u: f32, v: f32, a: f32, b: f32, x: f32, y: f32) {
        self.0.curve_to(
            (f64::from(u), -f64::from(v)),
            (f64::from(a), -f64::from(b)),
            (f64::from(x), -f64::from(y)),
        );
    }
    fn close(&mut self) {
        self.0.close_path();
    }
}
#[derive(Default)]
pub(super) struct Coverage {
    pub left: i32,
    pub top: i32,
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
}
impl Coverage {
    pub(super) fn new(face: &FaceData, id: u16, em: f32, weight: u16) -> Result<Self> {
        let font = face.font()?;
        let location = weight_location(&font, weight);
        let Some(outline) = font.outline_glyphs().get(GlyphId::new(u32::from(id))) else {
            return Ok(Self::default());
        };
        let mut path = Outline::default();
        outline
            .draw(DrawSettings::unhinted(Size::new(em), &location), &mut path)
            .context("Invalid glyph outline")?;
        let bounds = path.0.control_box().expand();
        ensure!(
            bounds.is_finite()
                && bounds.x0.abs() < 32768.
                && bounds.y0.abs() < 32768.
                && bounds.width() <= 4096.
                && bounds.height() <= 4096.,
            "Glyph is too large"
        );
        let (width, height) = (bounds.width() as u16, bounds.height() as u16);
        if width == 0 || height == 0 {
            return Ok(Self::default());
        }
        let mut target = RenderContext::new(width, height);
        target.set_paint(color::OpaqueColor::<color::Srgb>::WHITE);
        target.set_transform(Affine::translate((-bounds.x0, -bounds.y0)));
        target.fill_path(&path.0);
        let mut bitmap = Pixmap::new(width, height);
        target.render(&mut bitmap, &mut Resources::new());
        let pixels = bitmap
            .data_as_u8_slice()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|rgba| rgba[3])
            .collect();
        Ok(Self {
            left: bounds.x0 as i32,
            top: bounds.y0 as i32,
            width: usize::from(width),
            height: usize::from(height),
            pixels,
        })
    }
}
