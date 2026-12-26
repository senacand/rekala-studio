// SPDX-License-Identifier: MPL-2.0
//! Determinate progress for panels and asynchronous tasks. A task can be
//! stopped by its owner. The kit never starts a worker or holds a job handle.
use super::*;

impl Kit {
    pub fn progress(&self, ui: &mut Ui, fraction: f32) -> Response {
        let fraction = if fraction.is_finite() {
            fraction.clamp(0., 1.)
        } else {
            0.
        };
        ui.add(
            egui::ProgressBar::new(fraction)
                .fill(self.colors.edge)
                .corner_radius(egui::CornerRadius::ZERO)
                .show_percentage(),
        )
    }

    /// Show work in progress without blocking other editing. Returns true
    /// when the user asks to cancel. Keep the ID stable as the detail changes.
    #[must_use]
    pub fn task_status(
        &self,
        ctx: &egui::Context,
        id: egui::Id,
        title: &str,
        detail: &str,
        fraction: f32,
        cancel: Button<'_>,
    ) -> bool {
        let mut stop = false;
        egui::Window::new(title)
            .id(id)
            .resizable(false)
            .collapsible(false)
            .anchor(Align2::RIGHT_BOTTOM, [-18., -28.])
            .show(ctx, |ui| {
                ui.set_width(330.);
                ui.colored_label(self.colors.ink, detail);
                self.progress(ui, fraction);
                stop = self.add_button(ui, cancel).clicked();
            });
        stop
    }
}
