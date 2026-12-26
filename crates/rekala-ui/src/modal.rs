// SPDX-License-Identifier: MPL-2.0
//! Dialog visuals shared by sheets, command pickers and recovery.
//! The caller owns stacking, sizing, keyboard policy and commit/cancel.
use super::*;

#[derive(Clone, Copy, Debug, Default)]
pub enum ModalStyle {
    #[default]
    Dialog,
    Borderless,
    Graph,
}

impl Kit {
    pub fn modal(&self, id: egui::Id, offset: f32, style: ModalStyle) -> egui::Modal {
        let c = self.colors;
        let stroke = if matches!(style, ModalStyle::Borderless) {
            0.
        } else {
            1.
        };
        let shade = if matches!(style, ModalStyle::Graph) {
            173
        } else {
            189
        };
        let frame = egui::Frame::new()
            .fill(c.raised)
            .stroke(Stroke::new(stroke, c.weak))
            .inner_margin(0);
        egui::Modal::new(id)
            .area(
                egui::Modal::default_area(id)
                    .anchor(Align2::CENTER_CENTER, vec2(0., offset))
                    .fade_in(false),
            )
            .backdrop_color(Color::from_rgba_unmultiplied(4, 6, 12, shade))
            .frame(frame)
    }
}
