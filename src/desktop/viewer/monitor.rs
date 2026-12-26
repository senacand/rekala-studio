// SPDX-License-Identifier: MPL-2.0
//! Picture-in-picture monitor. This owns its geometry and sampling policy.
//! The renderer for the main viewport remains independent of this camera.
use super::*;
impl App {
    pub(super) fn shot_monitor(
        &mut self,
        ui: &Ui,
        view: Rect,
        [w, h]: [u32; 2],
        cameras: &[&Layer],
        overlay: &mut world::Overlay<'_>,
    ) {
        let painter = ui.painter().with_clip_rect(view);
        let handles = &overlay.handles;
        if self.shot.is_none() {
            match self.preview.companion(ui.ctx()) {
                Ok(shot) => self.shot = Some(shot),
                Err(e) => self.notify(&e.to_string(), true),
            }
        }
        if let Some(shot) = self.shot.as_mut() {
            let ratio = w as f32 / h as f32;
            let size = vec2(
                (view.width() * 0.265)
                    .clamp(190., 365.)
                    .min((view.width() * 0.29).max(132.)),
                view.height() * 0.51,
            );
            let mut dst = fit_inside(Rect::from_min_size(view.min, size), ratio);
            dst = dst.translate(view.right_bottom() - dst.right_bottom() - vec2(14., 13.));
            if handles.iter().any(|h| h.overlaps_preview(dst)) {
                // Keep the preferred corner unless it would cover the selected gizmo.
                let left = dst.translate(vec2(view.left() + 13. - dst.left(), 0.));
                let top = dst.translate(vec2(0., view.top() + 38. - dst.top()));
                if let Some(clear) = [left, top, top.translate(vec2(left.left() - top.left(), 0.))]
                    .into_iter()
                    .find(|candidate| handles.iter().all(|h| !h.overlaps_preview(*candidate)))
                {
                    dst = clear;
                }
            }
            shot.hardware = self.preview.hardware;
            let px = ui.ctx().pixels_per_point();
            dst = Rect::from_min_max((dst.min * px).round() / px, (dst.max * px).round() / px);
            // Render the small monitor at a 2x sampling grid when
            // idle. Keep Draft and real-time previews inexpensive.
            let density =
                if self.e.quality == MonitorQuality::Draft || self.e.focus.playing || self.e.in_gesture() {
                    px
                } else {
                    2. * px
                };
            let dims = rekala_studio::media::fit(
                [
                    (dst.width() * density).round().max(2.) as u32,
                    (dst.height() * density).round().max(2.) as u32,
                ],
                1152,
            );
            if let Err(err) = shot.update(&self.e, dims, preview::Monitor::Shot, None) {
                shot.fault = Some(err.to_string());
            }
            let name = rect(dst.left(), dst.top() - 29., dst.width(), 29.);
            overlay.monitor = Some(name.union(dst));
            fill(&painter, name.union(dst).expand(2.), rgb(0x101114));
            fill(&painter, name, rgb(0x191b20));
            label(&painter, name.shrink2(vec2(9., 0.)), "SHOT", 12., rgb(0xf5f5f8));
            if let Some(cam) = cameras.first() {
                let title = if cameras.len() > 1 {
                    format!("{} views  /  {}", cameras.len(), ratio_label(w, h))
                } else {
                    format!(
                        "{:.1}°  /  {}",
                        cam.f("fov", self.e.focus.time, 45.),
                        ratio_label(w, h)
                    )
                };
                right(&painter, name.shrink2(vec2(7., 0.)), &title, 12., rgb(0x72dfcf));
            }
            if let Some(id) = shot.id() {
                picture(&painter, dst, id)
            }
        }
    }
}
