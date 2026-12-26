// SPDX-License-Identifier: MPL-2.0
//! Capture the actual desktop after its preview and optional companion have settled.
use super::*;
impl App {
    pub(super) fn capture_ready(&self) -> bool {
        if !self.e.live {
            return true;
        }
        !self.shaders.busy()
            && (self.tiles.ready() || self.ui_start.elapsed().as_secs() >= 9)
            && self.preview.valid(&self.e)
            && (self.e.focus.workspace != Workspace::World
                || self.preview.canvas_plane
                || !self.canvas.shot_visible()
                || self.shot.as_ref().is_none_or(|v| v.valid(&self.e)))
    }
    pub(super) fn capture(&mut self, ctx: &egui::Context) {
        if let Some(done) = &self.capture {
            if done.load(Ordering::Acquire) {
                if self.launch.exit_after {
                    self.quit = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close)
                }
                self.capture = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(35));
            }
            return;
        }
        if self.launch.shot.is_none() {
            return;
        }
        if self.ui_start.elapsed().as_millis() < 750
            || self.incident.is_none()
                && self.e.is_open()
                && !self.capture_ready()
                && self.ui_start.elapsed().as_secs() < 20
        {
            ctx.request_repaint_after(Duration::from_millis(35));
            return;
        }
        let Some(file) = self.launch.shot.take() else {
            return;
        };
        let flag = Arc::new(AtomicBool::new(false));
        self.capture = Some(flag.clone());
        ctx.request_screenshot(move |img| {
            let bytes = img
                .pixels
                .iter()
                .flat_map(|c| c.to_srgba_unmultiplied())
                .collect::<Vec<_>>();
            if let Err(e) = image::save_buffer(
                file,
                &bytes,
                img.width() as u32,
                img.height() as u32,
                image::ColorType::Rgba8,
            ) {
                eprintln!("Screenshot failed: {e}")
            }
            flag.store(true, Ordering::Release);
        });
        ctx.request_repaint();
    }
}
