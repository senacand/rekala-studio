// SPDX-License-Identifier: MPL-2.0
//! One desktop frame. Preserve this order so input is handled once, edits
//! reach both previews, and overlays see the same document as the panels.
use super::*;

impl App {
    pub(super) fn view(&mut self, ui: &mut Ui, bounds: Rect) {
        let ctx = ui.ctx().clone();
        self.prepare_frame(&ctx);
        let toggle_menu = self.menu_button_clicked_again(&ctx);
        let dialog_depth = self.dialogs.len();
        if self.menu.is_none() && self.dialogs.is_empty() {
            self.shortcuts(&ctx);
        }
        self.poll_services(&ctx);

        let paths = if self.dialogs.is_empty() {
            ctx.input(|i| {
                i.raw
                    .dropped_files
                    .iter()
                    .map(|f| f.path().to_path_buf())
                    .collect()
            })
        } else {
            Vec::new()
        };
        fill(ui.painter(), bounds, self.kit.colors.base);
        let notice_region = if self.e.is_open() {
            self.workspace(ui, bounds, paths)
        } else {
            if let Some(path) = paths.into_iter().next() {
                self.action(Action::OpenPath(path));
            }
            let layout = self.panels.layout(ui, bounds, &mut self.prefs.sizes);
            self.paint_chrome(ui, layout);
            self.home(ui, layout);
            bounds
        };

        // Don't let the click that launched an overlay also activate its first row.
        if toggle_menu {
            self.menu = None;
        } else if self.menu.is_some() {
            self.popup(&ctx, bounds);
        }
        if !self.dialogs.is_empty() {
            self.dialog(&ctx, dialog_depth == self.dialogs.len());
        }
        self.checkpoint(&ctx);
        self.notice(&ctx, bounds, notice_region);
        // Process restart consent after all pointer, keyboard and modal input.
        #[cfg(windows)]
        self.poll_updates(&ctx);
        if self.quit {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        self.benchmark(&ctx);
        self.capture(&ctx);
    }

    fn prepare_frame(&mut self, ctx: &egui::Context) {
        if !self.quit && ctx.input(|i| i.viewport().close_requested()) && self.e.dirty() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            if !matches!(self.dialogs.last(), Some(Dialog::Confirm(_))) {
                self.dialogs.push(Dialog::Confirm(Pending::Quit));
            }
        }
        if self.kit.is_light() != self.e.theme_light {
            self.kit.theme(ctx, self.e.theme_light);
        }
    }

    fn poll_services(&mut self, ctx: &egui::Context) {
        self.package_updates(ctx);
        self.imports(ctx);
        self.check_looks(ctx);
        self.pump(ctx);
        if self.launch.test_session {
            let done = self
                .launch
                .finish
                .as_ref()
                .map_or_else(|| self.e.root.join(".test-done").is_file(), |file| file.is_file());
            if done || self.ui_start.elapsed().as_secs() >= 600 {
                self.quit = true;
            }
            ctx.request_repaint_after(Duration::from_millis(80));
        }
        if self.e.is_open() && self.e.project.assets.iter().any(|a| media::recoverable(a)) {
            ctx.request_repaint_after(Duration::from_millis(560));
        }
        if self.watcher.changed(&self.e) {
            self.refresh_media();
            if let Some(notice) = self.watcher.script_notice() {
                self.notify(&notice, true);
            } else {
                self.e.note = self.watcher.message().to_owned();
            }
        }
        if self.e.is_open()
            && self.dialogs.is_empty()
            && self.menu.is_none()
            && !self.connection.session.imports.active()
            && self.watcher.offer_review()
        {
            self.action(Action::RelinkMissing);
        }
        self.advance(ctx);
        self.tiles.collect(ctx);
        if let Some(err) = self.sound.update(&mut self.e) {
            self.notify(&err, true)
        }
        self.monitor_export(ctx);
    }

    /// On-disk changes and the Reload command must invalidate the same caches.
    pub(super) fn refresh_media(&mut self) {
        self.job.forget_frame();
        self.e.epoch = self.e.epoch.wrapping_add(1);
        self.preview.invalidate_media();
        if let Some(companion) = &mut self.shot {
            companion.invalidate_media();
        }
        self.tiles.invalidate_media();
        self.sound.clear_media();
    }

    fn workspace(&mut self, ui: &mut Ui, r: Rect, paths: Vec<PathBuf>) -> Rect {
        let layout = self.panels.layout(ui, r, &mut self.prefs.sizes);
        if !paths.is_empty() {
            self.drop_import(ui, layout, paths);
        }
        if self.dialogs.is_empty()
            && self.menu.is_none()
            && ui.input(|i| {
                i.pointer.primary_pressed()
                    && i.pointer
                        .interact_pos()
                        .is_some_and(|pt| layout.viewer.contains(pt) || layout.bottom.contains(pt))
            })
        {
            self.fields.asset = None;
            self.fields.project = None;
        }
        self.paint_chrome(ui, layout);
        if layout.right.width() > 0. {
            self.inspector(ui, layout.right);
        }
        if self.at_overview() {
            self.overview(ui, layout);
        } else {
            self.draw_editors(ui, layout);
        }
        // Paint shared seams once at the panel boundary. Separate stroked
        // edges round onto different pixels at fractional Windows scaling.
        if layout.top.height() > 0. {
            fill(
                ui.painter(),
                rect(layout.top.left(), layout.top.bottom(), layout.top.width(), 1.),
                self.kit.colors.line,
            );
        }
        self.finish_pointer_input(ui);
        layout.viewer.shrink2(vec2(8., 33.))
    }

    fn paint_chrome(&mut self, ui: &mut Ui, layout: Layout) {
        if layout.top.height() > 0. {
            self.top(ui, layout.top);
        }
        if layout.left.width() > 0. {
            self.library(ui, layout.left);
        }
    }

    fn draw_editors(&mut self, ui: &mut Ui, layout: Layout) {
        let before_input = self.e.epoch;
        self.viewer(ui, layout.viewer);
        if layout.bottom.height() > 0. {
            self.timeline(ui, layout.bottom);
        }
        if self.e.epoch != before_input && self.e.in_gesture() && ui.input(|i| i.pointer.primary_down()) {
            let result = self.preview.after_drag(&self.e);
            self.finish(result);
            if self.e.focus.workspace == Workspace::World
                && self.canvas.shot_visible()
                && let Some(shot) = &mut self.shot
            {
                let result = shot.after_drag(&self.e);
                self.finish(result);
            }
        }
    }

    fn finish_pointer_input(&mut self, ui: &Ui) {
        let ctx = ui.ctx();
        if self.fields.scrubbing() && ui.input(|i| !i.focused || !i.pointer.primary_down()) {
            self.fields.stop_scrub(ctx);
            if !ui.input(|i| i.focused) {
                self.e.cancel_gesture();
            }
        }
        if self.e.in_gesture() && !ui.input(|i| i.pointer.primary_down()) {
            let result = self.e.finish_gesture();
            self.finish(result);
            ctx.request_repaint();
        }
    }

    fn checkpoint(&mut self, ctx: &egui::Context) {
        if !self.quit {
            match self.recovery.poll(&self.e) {
                Ok(Some(next)) => ctx.request_repaint_after(next),
                Ok(None) => {}
                Err(err) => {
                    self.notify(&format!("Recovery paused · {err:#}"), true);
                    ctx.request_repaint_after(Duration::from_secs(30));
                }
            }
        }
    }

    fn notice(&mut self, ctx: &egui::Context, r: Rect, notice_region: Rect) {
        if !self.e.note.is_empty() {
            let n = std::mem::take(&mut self.e.note);
            self.notify(&n, false);
        }
        if let Some((msg, err, when)) = &self.alert {
            let duration = Duration::from_secs(if *err { 8 } else { 3 });
            if when.elapsed() < duration && (*err || self.menu.is_none() && self.dialogs.is_empty()) {
                let p = ctx.layer_painter(egui::LayerId::new(
                    egui::Order::Tooltip,
                    egui::Id::unique("notice"),
                ));
                let safe = if notice_region.width() < 160.
                    || notice_region.height() < 80.
                    || !self.dialogs.is_empty()
                {
                    r
                } else {
                    notice_region
                };
                let limit = (safe.width() - 66.).clamp(120., 700.);
                let words = p.layout(msg.to_string(), font(13.), Color::WHITE, limit);
                let size = words.size() + vec2(50., 20.);
                let y = if self.dialogs.is_empty() {
                    (safe.bottom() - size.y - 10.).max(safe.top())
                } else {
                    safe.top() + 14.
                };
                let at = rect(safe.center().x - size.x * 0.5, y, size.x, size.y);
                let ink = if *err { rgb(0x48262c) } else { rgb(0x163731) };
                p.rect_filled(at, 5., ink);
                self.kit.icon(
                    &p,
                    area(at, 8., 0., 20., at.height()).center(),
                    if *err { Icon::Warn } else { Icon::Check },
                    17.,
                    Color::WHITE,
                );
                p.galley(at.min + vec2(34., 10.), words, Color::WHITE);
                ctx.request_repaint_after(duration.saturating_sub(when.elapsed()));
            } else {
                self.alert = None;
            }
        }
    }
}
