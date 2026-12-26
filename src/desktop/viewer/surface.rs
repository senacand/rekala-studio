// SPDX-License-Identifier: MPL-2.0
//! Edit an artwork plane straight on while previewing its in-scene projection.
use super::super::preview::Monitor;
use super::*;
use rekala_studio::render::SurfaceTool;

fn shade_crop(p: &Painter, r: Rect, bounds: [f32; 4]) {
    let [l, t, x, b] = bounds;
    let a = r.lerp_inside(vec2(l, t));
    let z = r.lerp_inside(vec2(x, b));
    let color = egui::Color32::from_black_alpha(158);
    if a.x >= z.x || a.y >= z.y {
        fill(p, r, color);
        center(p, r, "Empty crop · Click Reset", 13., egui::Color32::WHITE);
        return;
    }
    for (lo, hi) in [
        (r.min, pos2(r.right(), a.y)),
        (pos2(r.left(), z.y), r.max),
        (pos2(r.left(), a.y), pos2(a.x, z.y)),
        (pos2(z.x, a.y), pos2(r.right(), z.y)),
    ] {
        fill(p, Rect::from_min_max(lo, hi), color);
    }
}

fn preview_size(ui: &Ui, bounds: Rect, draft: bool) -> [u32; 2] {
    let p = bounds.size() * ui.ctx().pixels_per_point();
    rekala_studio::media::fit(
        [p.x.round().max(2.) as u32, p.y.round().max(2.) as u32],
        if draft { 640 } else { 2048 },
    )
}
impl App {
    pub(super) fn surface_toolbar(&mut self, ui: &Ui, r: Rect, l: &Layer) {
        let p = ui.painter();
        let c = self.kit.colors;
        self.kit
            .icon(p, r.left_center() + vec2(19., 0.), Icon::Crop, 16., c.ink);
        if r.width() > 270. {
            let width = r.width() - 220.;
            let title = if width > 235. {
                format!("Crop source    /    {}", l.name)
            } else {
                "Crop source".into()
            };
            label(
                p,
                area(r, 34., 6., width, 30.),
                &ellipsis(p, &title, 13., width),
                13.,
                c.ink,
            );
        }
        if self
            .kit
            .button(
                ui,
                area(r, r.width() - 177., 6., 81., 30.),
                Button::new("reset-reframe", "Reset")
                    .icon(Icon::Reset)
                    .hint("Restore the entire source at this frame")
                    .flat(),
            )
            .clicked()
        {
            self.action(Action::Arrange("uncrop"));
        }
        if self
            .kit
            .button(
                ui,
                area(r, r.width() - 90., 6., 82., 30.),
                Button::new("apply-reframe", "Done")
                    .icon(Icon::Check)
                    .hint("Finish cropping · Enter")
                    .primary(),
            )
            .clicked()
        {
            self.action(Action::Crop);
        }
    }
    pub(super) fn surface_workspace(&mut self, ui: &Ui, view: Rect, sc: &Source, l: &Layer) {
        let split = if view.width() >= 565. {
            (view.width() * 0.58).round()
        } else {
            view.width()
        };
        let cropping = self.canvas.cropping == l.id;
        let tool = if cropping {
            SurfaceTool::Crop
        } else {
            SurfaceTool::Pose
        };
        let orbit = outputs::active_cameras(sc, self.e.focus.time).is_empty() || sc.is_set;
        let pane = area(view, 0., 0., split, view.height());
        let p = ui.painter().with_clip_rect(view);
        let narrow = view.width() < 540.;
        let margin = if narrow { 6. } else { 14. };
        let a = area(
            pane,
            19.,
            36.,
            (pane.width() - 38.).max(1.),
            (pane.height() - 55.).max(1.),
        );
        let t = self.e.focus.time;
        let w = l.f("width", t, l.f("sizeX", t, 1.)).abs().max(0.001);
        let h = l.f("height", t, l.f("sizeY", t, 1.)).abs().max(0.001);
        let bounds = area(pane, 0., 28., pane.width(), (pane.height() - 28.).max(2.));
        let right_area = area(
            view,
            split + margin,
            36.,
            (view.width() - split - margin * 2.).max(2.),
            (view.height() - 50.).max(1.),
        );
        let ratio = if orbit {
            view.aspect_ratio()
        } else {
            let [w, h] = sc.dimensions(&self.e.project);
            w as f32 / h.max(1) as f32
        };
        let right = fit_inside(right_area, ratio);
        let ink = rgb(0xf5f5f8);
        fill(&p, area(view, split, 0., 1., view.height()), rgb(0x32373f));
        label(
            &p,
            area(view, margin, 3., split - 2. * margin, 29.),
            "Source",
            12.,
            ink,
        );
        label(
            &p,
            area(view, split + margin, 3., right.width(), 29.),
            if orbit { "3D scene" } else { "Camera output" },
            12.,
            ink,
        );
        let draft = self.e.quality == MonitorQuality::Draft;
        self.preview.hardware = self.prefs.hw_decode && !self.launch.software_decode;
        let scale = if draft {
            640.
        } else {
            view.width().max(view.height()).clamp(768., 1920.) * ui.ctx().pixels_per_point()
        };
        let aspect = (w / h).clamp(1. / 64., 64.);
        let dims = [
            (scale * aspect.min(1.)).round().max(1.) as u32,
            (scale * aspect.recip().min(1.)).round().max(1.) as u32,
        ];
        if let Err(err) = self
            .preview
            .update(&self.e, dims, Monitor::Surface(&l.id, tool), None)
        {
            self.preview.fault = Some(err.to_string());
        }
        let aspect = self.preview.frame().map_or(aspect, |f| {
            f.texture.width() as f32 / f.texture.height().max(1) as f32
        });
        let dst = fit_inside(a, aspect);
        let paper = p.with_clip_rect(bounds);
        fill(&paper, dst, rgb(0x32373f));
        if let Some(tex) = self.preview.id() {
            picture(&paper, dst, tex);
            if cropping
                && let Some(item) = self
                    .preview
                    .frame()
                    .and_then(|f| f.items.iter().find(|i| i.id == l.id))
            {
                shade_crop(&paper, dst, item.crop);
            }
            if !self.e.focus.playing && (self.preview.valid(&self.e) || self.e.in_gesture()) {
                self.paint_handles(&paper, dst, bounds);
                self.viewer_input(ui, bounds, dst, sc, &world::Overlay::default());
            }
        } else {
            center(
                &paper,
                bounds,
                self.preview.fault.as_deref().unwrap_or("Preparing source…"),
                13.,
                ink,
            )
        }
        if split >= view.width() {
            self.shot = None;
            return;
        }
        if self.shot.is_none() {
            match self.preview.companion(ui.ctx()) {
                Ok(shot) => self.shot = Some(shot),
                Err(e) => self.notify(&e.to_string(), true),
            }
        }
        if let Some(shot) = self.shot.as_mut() {
            shot.hardware = self.preview.hardware;
            shot.canvas_plane = false;
            shot.edit_grid = self.preview.edit_grid;
            if let Err(err) = shot.update(
                &self.e,
                preview_size(ui, right, draft),
                if orbit { Monitor::Editor } else { Monitor::Shot },
                None,
            ) {
                shot.fault = Some(err.to_string());
            }
            if let Some(tex) = shot.id() {
                picture(&p, right, tex);
            } else {
                center(
                    &p,
                    right,
                    shot.fault.as_deref().unwrap_or("Preparing scene…"),
                    13.,
                    ink,
                )
            }
        }
    }
}
