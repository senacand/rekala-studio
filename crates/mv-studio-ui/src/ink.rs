// SPDX-License-Identifier: MPL-2.0
//! Primary buttons have the opposite polarity to the surrounding UI.
//! egui applies its coverage curve when rasterizing a glyph, before the
//! destination color is known. Keep a small second atlas for these labels.
//! Layout, glyphs and hinting still come from the same font definitions.
use super::*;
use egui::epaint::{FontColorTransferFunction, Fonts, Mesh, Tessellator, TextShape, text::ViewportKey};
use std::cell::RefCell;

pub(super) struct ButtonInk(RefCell<Atlas>);

struct Atlas {
    fonts: Fonts,
    pass: Option<u64>,
    texture: egui::TextureHandle,
}
impl ButtonInk {
    pub fn new(ctx: &egui::Context, defs: egui::FontDefinitions) -> Self {
        let texture = ctx.load_texture(
            "Action labels",
            egui::ColorImage::filled([1, 1], Color::TRANSPARENT),
            Default::default(),
        );
        Self(RefCell::new(Atlas {
            fonts: Fonts::new(Default::default(), defs),
            pass: None,
            texture,
        }))
    }
    pub fn paint(&self, p: &Painter, bounds: Rect, align: Align2, title: &str, sz: f32, ink: Color) {
        if title.is_empty() || !bounds.is_positive() {
            return;
        }
        let Ok(mut atlas) = self.0.try_borrow_mut() else {
            offset_text(p, bounds, align, title, sz, ink);
            return;
        };
        let ctx = p.ctx();
        let pass = ctx.cumulative_pass_nr();
        if atlas.pass != Some(pass) {
            let mut options = ctx.global_style().visuals.text_options;
            options.color_transfer_function = if ink.r() < 128 {
                // The orange primary surface is much brighter than the dark ink.
                FontColorTransferFunction::Gamma(1.75)
            } else {
                FontColorTransferFunction::DARK_MODE_DEFAULT
            };
            atlas.fonts.begin_pass(options, ViewportKey::new(0));
            atlas.pass = Some(pass);
        }
        let scale = p.pixels_per_point();
        let font = label_font(p, sz);
        let at = label_anchor(p, bounds, align, &font);
        let galley = atlas
            .fonts
            .with_pixels_per_point(scale)
            .layout_no_wrap(title.to_owned(), font, ink);
        let start = align.anchor_size(at, galley.size()).min;
        if let Some(delta) = atlas.fonts.font_image_delta() {
            match delta.pos {
                Some(pos) => atlas.texture.set_partial(pos, delta.image, delta.options),
                None => atlas.texture.set(delta.image, delta.options),
            }
        }
        let mut mesh = Mesh::default();
        let mut tess = Tessellator::new(
            scale,
            ctx.tessellation_options(|t| *t),
            atlas.fonts.font_image_size(),
            vec![],
        );
        tess.tessellate_text(&TextShape::new(start, galley, ink), &mut mesh);
        mesh.texture_id = atlas.texture.id();
        p.with_clip_rect(bounds).add(mesh);
    }
}
