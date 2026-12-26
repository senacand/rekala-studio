// SPDX-License-Identifier: MPL-2.0
//! Shared font and icon atlases, logos and texture uploads.
use super::*;
use anyhow::Result;
use std::{path::Path, sync::Arc};
pub fn load(ctx: &egui::Context, name: &str, img: &image::RgbaImage) -> egui::TextureHandle {
    let data =
        egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw());
    ctx.load_texture(name, data, egui::TextureOptions::LINEAR)
}
// Unity blends coverage in linear light. The desktop UI blends in sRGB.
// Bake the equivalent alpha for ink on a panel and the inverse. Deciding
// from the ink also handles the reversed icons on the primary action.
fn icon_coverage(dark_ink: bool) -> [Color; 256] {
    let (ink, panel): (f32, f32) = if dark_ink {
        (27. / 255., 243. / 255.)
    } else {
        (244. / 255., 36. / 255.)
    };
    let linear = |c: f32| ((c + 0.055) / 1.055).powf(2.4);
    let background = linear(panel);
    let difference = linear(ink) - background;
    std::array::from_fn(|a| {
        let v = background + (a as f32 / 255.) * difference;
        let srgb = 1.055 * v.powf(1. / 2.4) - 0.055;
        Color::from_white_alpha((((srgb - panel) / (ink - panel)).clamp(0., 1.) * 255.).round() as u8)
    })
}
impl Kit {
    pub fn new(ctx: &egui::Context, light: bool) -> Result<Self> {
        let mut defs = egui::FontDefinitions::default();
        defs.font_data.insert(
            "MV Studio".into(),
            Arc::new(egui::FontData::from_static(include_bytes!(
                "../../../assets/PlusJakartaSans.ttf"
            ))),
        );
        defs.families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, "MV Studio".into());
        for (family, name) in [
            ("Symbols", "seguisym.ttf"),
            ("Japanese", "meiryo.ttc"),
            ("CJK", "msyh.ttc"),
        ] {
            if let Ok(bytes) = std::fs::read(Path::new("C:/Windows/Fonts").join(name)) {
                defs.font_data
                    .insert(family.into(), Arc::new(egui::FontData::from_owned(bytes)));
                defs.families
                    .entry(egui::FontFamily::Proportional)
                    .or_default()
                    .push(family.into());
            }
        }
        let button_ink = ink::ButtonInk::new(ctx, defs.clone());
        ctx.set_fonts(defs);
        let icon_set = |name: &str, source: &[u8], stride: usize| {
            [false, true].map(|dark_ink| {
                let lut = icon_coverage(dark_ink);
                let pixels = source.iter().map(|&a| lut[usize::from(a)]).collect();
                let image = egui::ColorImage::new([stride, source.len() / stride], pixels);
                ctx.load_texture(format!("{name}/{dark_ink}"), image, egui::TextureOptions::LINEAR)
            })
        };
        let (alpha, stride) = icons::atlas_bytes(false);
        let atlas = icon_set("Studio icons", alpha, stride);
        let (alpha, stride) = icons::atlas_bytes(true);
        let native = icon_set("Native Studio icons", alpha, stride);
        let logo = |b: &[u8], name: &str| -> Result<_> {
            let raw = image::load_from_memory(b)?.thumbnail(720, 120);
            let on_dark = name.ends_with("dark");
            Ok([(144, 23), (160, 26), (570, 92)].map(|(w, h)| {
                let mut logo = raw
                    .resize_exact(w, h, image::imageops::FilterType::Triangle)
                    .into_rgba8();
                // The Unity canvas composites the wordmark in linear light.
                // Compensate for gamma-space coverage on the egui surface.
                for px in logo.pixels_mut() {
                    let alpha = f32::from(px.0[3]) / 255.;
                    if alpha <= 0. {
                        continue;
                    }
                    let white = on_dark && px.0[2] > 0 && px.0[2] as u32 * 2 > px.0[0] as u32;
                    if white && alpha < 0.99 {
                        px.0[0] = 249;
                        px.0[1] = 245;
                        px.0[2] = 235;
                    }
                    px.0[3] = (255.
                        * if on_dark {
                            alpha.powf(0.53)
                        } else {
                            1. - (1. - alpha).powf(0.75)
                        })
                    .round() as u8;
                }
                load(ctx, name, &logo)
            }))
        };
        let dark = logo(
            include_bytes!("../../../assets/MV-Studio-on-dark.png"),
            "MV Studio on dark",
        )?;
        let white = logo(
            include_bytes!("../../../assets/MV-Studio.png"),
            "MV Studio on light",
        )?;
        let mark = load(
            ctx,
            "MV Studio symbol",
            &image::load_from_memory(include_bytes!("../../../assets/MV-Studio-Symbol.png"))?
                .thumbnail(220, 220)
                .into_rgba8(),
        );
        let mut kit = Self {
            button_ink,
            colors: Palette::new(light),
            atlas,
            native,
            dark,
            light: white,
            mark,
        };
        kit.theme(ctx, light);
        Ok(kit)
    }
    pub fn logo(&self, p: &Painter, r: Rect) {
        let images = if self.is_light() { &self.light } else { &self.dark };
        let idx = if p.pixels_per_point() > 1.1 || r.width() > 162. {
            2
        } else if r.width() > 145. {
            1
        } else {
            0
        };
        let img = &images[idx];
        let box_ = fit_inside(r, img.aspect_ratio());
        picture(
            p,
            rect(
                box_.left().round_ties_even(),
                box_.top().round_ties_even(),
                box_.width().round(),
                box_.height().round(),
            ),
            img.id(),
        );
    }
}
