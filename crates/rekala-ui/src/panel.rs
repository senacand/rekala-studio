// SPDX-License-Identifier: MPL-2.0
//! Layout for a fixed header with an independently scrolling body.
//! The screen chooses the bounds. The component owns the clip, scroll
//! identity, optional outside gutter and row spacing.
use super::*;

pub fn full_row(ui: &mut Ui, height: f32) -> Rect {
    allocate(ui, ui.available_width(), height.max(0.))
}

/// A scrolling body that fills an existing layout. Use `ScrollPanel` for a
/// measured rectangle. The returned builder supports virtualized rows,
/// explicit offsets and horizontal scrolling for source code.
pub fn scroll_body(key: impl egui::AsIdSalt) -> egui::ScrollArea {
    egui::ScrollArea::vertical()
        .id_salt(key)
        .auto_shrink([false, false])
}

#[derive(Clone, Copy)]
#[must_use = "call show to paint a panel"]
pub struct ScrollPanel {
    key: egui::IdSalt,
    bounds: Rect,
    width: Option<f32>,
    gap: Option<f32>,
    snap_to_header: bool,
}
impl ScrollPanel {
    /// Use a key that changes when switching to a different object or page.
    /// The panel reserves no additional space in the parent layout.
    pub fn new(key: impl egui::AsIdSalt, bounds: Rect) -> Self {
        Self {
            key: egui::IdSalt::new(key),
            bounds,
            width: None,
            gap: None,
            snap_to_header: false,
        }
    }
    /// Keep controls at a fixed width and use the space on the right for
    /// a floating scroll thumb. Reserve at least the width of the thumb.
    pub fn gutter(mut self, content_width: f32) -> Self {
        let max = (self.bounds.width() - THUMB).max(0.);
        self.width = Some(content_width.clamp(0., max));
        self
    }
    /// Match the left and right edges of a header or footer. The caller
    /// provides room for the thumb in the panel's right margin.
    pub fn outside_gutter(mut self, gap: f32) -> Self {
        self.width = Some(self.bounds.width());
        self.bounds.max.x += THUMB + gap.max(0.);
        self
    }
    pub fn gap(mut self, row_gap: f32) -> Self {
        self.gap = Some(row_gap.max(0.));
        self
    }
    /// Match a header drawn at a fractional inset on a scaled display.
    pub fn align_header(mut self) -> Self {
        self.snap_to_header = true;
        self
    }
    fn body(&self, ui: &mut Ui) -> Ui {
        let mut panel = ui.new_child(egui::UiBuilder::new().id_salt(self.key).max_rect(self.bounds));
        panel.set_clip_rect(self.bounds.intersect(ui.clip_rect()));
        if self.width.is_some() {
            floating_thumb(&mut panel);
        }
        if let Some(gap) = self.gap {
            panel.spacing_mut().item_spacing.y = gap;
        }
        panel
    }
    fn content(&self, body: &mut Ui) {
        if self.snap_to_header {
            let scale = body.pixels_per_point();
            let top = self.bounds.top();
            body.add_space(top - (top * scale).round() / scale);
        }
        if let Some(width) = self.width {
            body.set_width(width);
        }
    }
    pub fn show<R>(self, ui: &mut Ui, draw: impl FnOnce(&mut Ui) -> R) -> R {
        scroll_body("panel body")
            .show(&mut self.body(ui), |body| {
                self.content(body);
                draw(body)
            })
            .inner
    }
    /// Lay out only the visible rows, with the same gutter and clipping as show.
    pub fn show_rows<R>(
        self,
        ui: &mut Ui,
        height: f32,
        count: usize,
        draw: impl FnOnce(&mut Ui, std::ops::Range<usize>) -> R,
    ) -> R {
        scroll_body("panel body")
            .show_rows(&mut self.body(ui), height, count, |body, range| {
                self.content(body);
                draw(body, range)
            })
            .inner
    }
}
const THUMB: f32 = 9.;
fn floating_thumb(ui: &mut Ui) {
    let scroll = &mut ui.style_mut().spacing.scroll;
    scroll.floating = true;
    scroll.floating_width = 4.;
    scroll.bar_width = THUMB;
    scroll.floating_allocated_width = 0.;
    scroll.foreground_color = true;
    scroll.dormant_handle_opacity = 0.59;
    scroll.dormant_background_opacity = 0.035;
}

/// Divide a row into a caption and a value, separated by the standard gap.
pub fn field_columns(r: Rect, fraction: f32) -> (Rect, Rect) {
    let at = (r.width() * fraction.clamp(0., 1.)).floor();
    (
        area(r, 0., 0., at - metrics::GAP, r.height()),
        area(r, at, 0., r.width() - at, r.height()),
    )
}
