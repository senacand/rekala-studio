// SPDX-License-Identifier: MPL-2.0
//! Color roles and egui styling for one window. Use explicit theme state,
//! never the brightness of a background swatch, to resolve a theme pair.
use super::*;
pub type Color = egui::Color32;
pub fn rgb(hex: u32) -> Color {
    Color::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}
#[derive(Clone, Copy)]
pub struct Palette {
    light: bool,
    pub focus: Color,
    pub accent_hover: Color,
    pub base: Color,
    pub panel: Color,
    pub bar: Color,
    pub raised: Color,
    pub field: Color,
    pub line: Color,
    pub weak: Color,
    pub ink: Color,
    pub secondary: Color,
    pub control: Color,
    pub hover: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub hot: Color,
    pub active: Color,
    pub toggle_hover: Color,
    pub toggle_rim: Color,
    pub choice: Color,
    pub choice_rim: Color,
    pub teal: Color,
    pub edge: Color,
    pub playhead: Color,
    pub audio_bed: Color,
    pub audio_wave: Color,
    pub amber: Color,
    pub violet: Color,
    pub blue: Color,
    pub green: Color,
    pub red: Color,
}
impl Palette {
    pub fn new(light: bool) -> Self {
        let c = |l, d| rgb(if light { l } else { d });
        Self {
            light,
            focus: c(0x144dff, 0xb2ccec),
            accent_hover: c(0xa32f13, 0xff9276),
            base: c(0xe9eaed, 0x121316),
            panel: c(0xfafafb, 0x1b1d21),
            bar: c(0xf2f3f5, 0x222429),
            raised: c(0xffffff, 0x2a2d33),
            field: c(0xffffff, 0x141619),
            line: c(0xd5d7dd, 0x383c44),
            weak: c(0x686f7a, 0x8e959f),
            ink: c(0x191b20, 0xf4f4f5),
            secondary: c(0x484f5c, 0xc1c6d0),
            control: c(0xe4e6eb, 0x30333a),
            hover: c(0xdadde4, 0x3a3e47),
            accent: c(0xb93314, 0xff7857),
            on_accent: c(0xffffff, 0x191919),
            hot: c(0x95290e, 0xff9b80),
            active: c(0xd5efec, 0x153b3b),
            toggle_hover: c(0xc0e6e2, 0x1c4d4c),
            toggle_rim: c(0x28837b, 0x47a79d),
            choice: c(0xffffff, 0x39444c),
            choice_rim: c(0x707a87, 0x8c99a6),
            teal: c(0x00574f, 0x8ee9dc),
            edge: c(0x006a60, 0x5ed9cb),
            playhead: c(0xad2d0f, 0xff805f),
            audio_bed: c(0xe0f3ee, 0x132e2b),
            audio_wave: c(0x006453, 0x68d8bb),
            amber: c(0x8c5301, 0xffcf73),
            violet: c(0x6934b3, 0xb99dfd),
            blue: c(0x1755a2, 0x99cfff),
            green: c(0x155d39, 0x80dca2),
            red: c(0xb62d3f, 0xff8d95),
        }
    }
    pub fn theme(self, light: u32, dark: u32) -> Color {
        rgb(if self.light { light } else { dark })
    }
}

impl Kit {
    pub fn is_light(&self) -> bool {
        self.colors.light
    }

    pub fn theme(&mut self, ctx: &egui::Context, light: bool) {
        let c = Palette::new(light);
        self.colors = c;
        ctx.set_theme(if light {
            egui::Theme::Light
        } else {
            egui::Theme::Dark
        });
        ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(if light {
            egui::SystemTheme::Light
        } else {
            egui::SystemTheme::Dark
        }));
        ctx.global_style_mut(|style| {
            // A desktop click between dense controls should never activate its
            // nearest neighbour. Small handles get explicit hit areas in their owner.
            style.interaction.interact_radius = 0.;
            style.visuals.panel_fill = c.panel;
            style.visuals.window_fill = c.raised;
            style.visuals.override_text_color = Some(c.ink);
            style.visuals.extreme_bg_color = c.field;
            style.visuals.selection.bg_fill = c.active;
            style.visuals.selection.stroke = Stroke::new(1., c.ink);
            style.visuals.widgets.inactive.bg_fill = c.control;
            style.visuals.widgets.hovered.bg_fill = c.hover;
            style.visuals.widgets.active.bg_fill = c.active;
            style.spacing.item_spacing = Vec2::splat(metrics::GAP);
            style.spacing.button_padding = vec2(9., 6.);
            style
                .text_styles
                .insert(egui::TextStyle::Body, font(metrics::BODY));
            style
                .text_styles
                .insert(egui::TextStyle::Button, font(metrics::BODY));
        });
    }
}
