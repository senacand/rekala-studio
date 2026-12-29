// SPDX-License-Identifier: MPL-2.0
//! Common input, focus and accessibility policy for small controls.
use super::*;
pub(crate) fn control(ui: &Ui, r: Rect, key: impl egui::AsIdSalt, enabled: bool) -> Response {
    if enabled && ui.is_enabled() && r.is_positive() {
        click(ui, r, key)
    } else {
        region(ui, r, key, Sense::hover())
    }
}
pub(crate) fn describe(hit: &Response, role: egui::Role, label: &str, enabled: bool, selected: Option<bool>) {
    hit.widget_info(|| {
        let enabled = enabled && hit.enabled();
        if let Some(value) = selected {
            egui::WidgetInfo::selected(role, enabled, value, label)
        } else {
            egui::WidgetInfo::labeled(role, enabled, label)
        }
    });
    // egui maps every selected WidgetInfo to a toggle by default.
    // Panel and list navigation use the distinct AccessKit selected state.
    if matches!(role, egui::Role::Tab | egui::Role::ListBoxOption)
        && let Some(current) = selected
    {
        hit.ctx.accesskit_node_builder(hit.id, |node| {
            node.clear_toggled();
            node.set_selected(current);
        });
    }
}
pub(crate) fn allocate(ui: &mut Ui, width: f32, height: f32) -> Rect {
    let available = ui.available_width().max(0.);
    ui.allocate_exact_size(vec2(width.clamp(0., available), height), Sense::hover())
        .0
}
pub(crate) fn underline(p: &Painter, r: Rect, color: Color) {
    let h = metrics::UNDERLINE;
    let inset = (r.width() * 0.10).min(6.);
    fill(
        p,
        area(r, inset, r.height() - h, r.width() - inset * 2., h),
        color,
    );
}
pub(crate) fn focus_control(hit: &Response, p: &Painter, c: Palette) {
    if hit.has_focus() && hit.sense.is_focusable() && !hit.is_pointer_button_down_on() {
        border(p, hit.rect.shrink(1.), c.focus);
    }
}
pub fn focus_ring(p: &Painter, r: Rect, c: Palette, padding: f32) {
    p.rect_stroke(
        r.expand(padding),
        0,
        Stroke::new(2., c.focus),
        StrokeKind::Outside,
    );
}
