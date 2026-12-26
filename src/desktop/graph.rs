// SPDX-License-Identifier: MPL-2.0
//! Common chrome and plotting primitives for the animation and speed editors.
use super::*;
pub(super) struct Panel {
    pub r: Rect,
    pub edge: f32,
    pub bottom: f32,
    pub pen: Painter,
}
impl Panel {
    pub fn new(ui: &mut Ui, kit: &Kit, size: Vec2, title: &str, details: &str, close: &mut bool) -> Self {
        let r = ui.allocate_exact_size(size, Sense::hover()).0;
        let p = ui.painter().clone();
        let c = kit.colors;
        let edge = r.width() - 21.;
        let head = if size.x > 770. { 175. } else { 195. };
        label(&p, area(r, 21., 16., head, 26.), title, 19., c.ink);
        let desc = area(r, 21. + head, 16., edge - head - 57., 26.);
        right(
            &p,
            desc,
            &ellipsis(&p, details, 13., desc.width()),
            13.,
            c.secondary,
        );
        region(ui, desc, "timing detail", Sense::hover()).on_hover_text(details);
        if kit
            .button(
                ui,
                area(r, edge - 29., 16., 29., 26.),
                Button::icon_only("close", Icon::Close, "Close · Esc"),
            )
            .clicked()
        {
            *close = true;
        }
        Self {
            r,
            edge,
            bottom: r.height() - 16.,
            pen: p,
        }
    }
    pub fn buttons(&self, ui: &Ui, kit: &Kit, valid: bool, close: &mut bool) -> bool {
        if kit
            .button(
                ui,
                area(self.r, self.edge - 211., self.bottom - 31., 96., 31.),
                Button::new("cancel", "Cancel").large(),
            )
            .clicked()
        {
            *close = true;
        }
        kit.button(
            ui,
            area(self.r, self.edge - 107., self.bottom - 31., 107., 31.),
            Button::new("apply", "Apply").primary().enabled(valid).large(),
        )
        .clicked()
    }
}
pub(super) fn library(ui: &mut Ui, rect: Rect, rows: usize, line: f32, draw: impl FnOnce(&mut Ui)) {
    let mut sub = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    sub.spacing_mut().item_spacing = Vec2::ZERO;
    let scroll = &mut sub.spacing_mut().scroll;
    scroll.floating = false;
    scroll.bar_width = 3.;
    scroll.bar_inner_margin = 5.;
    scroll.bar_outer_margin = 0.;
    let visibility = if rows as f32 * line > rect.height() {
        egui::scroll_area::ScrollBarVisibility::AlwaysVisible
    } else {
        egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded
    };
    mv_studio_ui::scroll_body("graph presets")
        .scroll_bar_visibility(visibility)
        .show(&mut sub, draw);
}
pub(super) fn diamond(p: &Painter, at: Pos2, r: f32, tint: Color, bg: Color) {
    let shape = vec![
        at + vec2(0., -r),
        at + vec2(r, 0.),
        at + vec2(0., r),
        at + vec2(-r, 0.),
    ];
    p.add(egui::Shape::convex_polygon(shape, tint, Stroke::new(0.75, bg)));
}
/// egui rounds the centered anchor. The original curve dialogs floor the
/// fraction of the unused space so their canvases start on whole pixels.
pub(super) fn offset(screen: f32, height: f32) -> f32 {
    let free = (screen - height).max(0.);
    (free * 0.45).floor() - 0.5 * free
}
