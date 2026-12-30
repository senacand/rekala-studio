// SPDX-License-Identifier: MPL-2.0
//! Inspector workflow for the same measured paths exposed by track_video.
use super::*;
use rekala_studio::{
    render::source_uv,
    scope::Scope,
    tracking::{Binding, Method},
};
pub(super) struct Tracking {
    pub(super) source: String,
    token: String,
    size: f32,
    span: i32,
    path: Vec<glam::Vec2>,
    offset: i32,
    method: Method,
    target: String,
    confirm: bool,
    error: Option<String>,
}
impl Default for Tracking {
    fn default() -> Self {
        Self {
            source: String::new(),
            token: String::new(),
            size: 0.09,
            span: 240,
            path: Vec::new(),
            offset: 0,
            method: Method::Follow,
            target: String::new(),
            confirm: false,
            error: None,
        }
    }
}
impl App {
    pub(super) fn begin_tracking(&mut self) -> Result<()> {
        let l = self
            .e
            .current()
            .filter(|l| l.kind == "video" && l.canvas() && !l.world())
            .context("Choose a video on the canvas")?;
        let id = l.id.clone();
        let time = self.e.focus.time.clamp(l.start, (l.end() - 1).max(l.start));
        self.canvas.pin.clear();
        self.canvas.pin_layer.clear();
        self.e.focus.workspace = Workspace::Canvas;
        self.e.focus.playing = false;
        self.panels.show_inspector();
        self.e.seek(time);
        self.tracking = Tracking {
            source: id.clone(),
            ..Default::default()
        };
        self.fields.tab = InspectorPage::Tracking;
        if let Some(scan) = self.connection.session.tracker.scan.as_ref()
            && scan.group == id
            && scan.revision == self.e.revision
        {
            self.tracking.token = scan.id.clone();
        }
        Ok(())
    }
    pub(super) fn stop_tracking(&mut self) {
        if !self.tracking.token.is_empty()
            && self
                .connection
                .session
                .tracker
                .scan
                .as_ref()
                .is_some_and(|v| v.id == self.tracking.token)
        {
            self.connection.session.tracker.scan = None;
        }
        self.tracking = Tracking::default();
        if self.fields.tab == InspectorPage::Tracking {
            self.fields.tab = InspectorPage::Layer;
        }
    }
    pub(super) fn tracking_active(&self) -> bool {
        !self.tracking.source.is_empty()
            && self.e.focus.primary() == self.tracking.source
            && self.fields.tab == InspectorPage::Tracking
            && self.e.focus.workspace == Workspace::Canvas
    }
    pub(super) fn pick_marker(&mut self, ui: &Ui, hit: &Response, r: Rect, pos: Pos2) -> bool {
        if !self.tracking_active() {
            return false;
        }
        if hit.secondary_clicked() {
            self.stop_tracking();
            return true;
        }
        if hit.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
        }
        let Some(item) = self
            .preview
            .frame()
            .and_then(|f| f.items.iter().rev().find(|it| it.id == self.tracking.source))
        else {
            return true;
        };
        let unit = to_unit(r, pos);
        let Some(layer) = self.e.current() else {
            return true;
        };
        if hit.hovered()
            && item.contains(unit)
            && let Some(uv) = item.uv(unit)
        {
            let Some(asset) = self.e.project.asset(&layer.asset) else {
                return true;
            };
            let wh = glam::Vec2::new(int(asset, "width", 1) as f32, int(asset, "height", 1) as f32)
                .max(glam::Vec2::ONE);
            let half = self.tracking.size * wh.min_element() * 0.5 / wh;
            let p = ui.painter().with_clip_rect(r);
            let corners = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
                .map(|(x, y)| to_screen(r, item.project(uv + half * glam::Vec2::new(x, y))));
            let tint = if corners.iter().all(|&q| item.contains(to_unit(r, q))) {
                self.kit.colors.teal
            } else {
                self.kit.colors.amber
            };
            for i in 0..4 {
                p.line_segment([corners[i], corners[(i + 1) % 4]], Stroke::new(1.5, tint));
            }
            p.circle_stroke(pos, 5., Stroke::new(1.5, tint));
            if hit.clicked() {
                let start = || -> Result<String> {
                    ensure!(self.preview.valid(&self.e), "Wait until the frame is ready");
                    let t = self.e.focus.time;
                    let scope = Scope::current(&self.e)?;
                    let a = t + scope.origin;
                    let b = (a + self.tracking.span - 1)
                        .min(layer.end() - 1 + scope.origin)
                        .min(scope.last);
                    let source = source_uv(layer, t, uv)?;
                    self.connection.session.tracker.start(
                        &self.e,
                        &layer.id,
                        [a, b],
                        source,
                        self.tracking.size,
                    )
                };
                let mut start = start;
                let result = start();
                self.e.focus.playing = false;
                self.tracking.confirm = false;
                self.tracking.path.clear();
                match result {
                    Ok(token) => {
                        self.tracking.token = token;
                        self.tracking.error = None;
                    }
                    Err(err) => self.tracking.error = Some(err.to_string()),
                }
            }
        }
        true
    }
    pub(super) fn paint_track(&self, p: &Painter, r: Rect) {
        let path = &self.tracking.path;
        if path.is_empty() {
            return;
        }
        let p = p.with_clip_rect(r.intersect(p.clip_rect()));
        let c = self.kit.colors;
        let at = |pos: glam::Vec2| {
            to_screen(
                r,
                glam::Vec2::new(
                    0.5 + 0.5 * pos.x * r.height() / r.width().max(1.),
                    0.5 - 0.5 * pos.y,
                ),
            )
        };
        for pair in path.windows(2) {
            p.line_segment([at(pair[0]), at(pair[1])], Stroke::new(1.5, c.teal));
        }
        let i = self.e.focus.time - self.tracking.offset;
        if let Some(&pt) = path.get(i as usize) {
            let point = at(pt);
            p.circle_stroke(point, 7., Stroke::new(4., rgb(0x0f1012)));
            p.circle_stroke(point, 7., Stroke::new(2., c.teal));
            p.circle_filled(point, 2., c.teal);
        }
    }
    pub(super) fn tracker_panel(&mut self, ui: &mut Ui, sc: &Source, layer: &Layer) {
        use egui::RichText;
        let c = self.kit.colors;
        ui.spacing_mut().item_spacing.y = 8.;
        if (self.tracking.source != layer.id || !self.tracking_active())
            && let Err(e) = self.begin_tracking()
        {
            ui.colored_label(c.red, e.to_string());
            return;
        }
        let v = &mut self.tracking;
        ui.add_space(4.);
        ui.label(RichText::new("Track motion").size(15.).strong());
        ui.label("Click a clear detail on the video. Tracking starts at the playhead.");
        let mut percent = (v.size * 100.).round() as i32;
        if self.kit.adjustment(
            ui,
            "Box size",
            &mut percent,
            NumberField::new(("track box", &layer.id), 3..=32).suffix("%"),
        ) {
            v.size = percent as f32 * 0.01;
        }
        let mut span = v.span as f32 / 60.;
        let duration = full_row(ui, rekala_ui::metrics::CONTROL_HEIGHT);
        let (caption, cell) = field_columns(duration, 0.42);
        label(
            ui.painter(),
            caption,
            "Duration",
            rekala_ui::metrics::BODY,
            c.secondary,
        );
        if self
            .kit
            .number(
                ui,
                cell,
                &mut span,
                NumberField::new(("track duration", &layer.id), 0.1..=30.)
                    .speed(1. / 60.)
                    .decimals(3)
                    .suffix(" s"),
            )
            .changed()
        {
            v.span = (span * 60.).round() as i32;
        }
        if let Some(err) = &v.error {
            ui.colored_label(c.red, err);
        }
        if v.token.is_empty() {
            return;
        }
        let scan = match self.connection.session.tracker.get(&self.e, &v.token) {
            Ok(s) => s,
            Err(e) => {
                v.token.clear();
                v.path.clear();
                v.error = Some(e.to_string());
                return;
            }
        };
        let Some(samples) = scan.samples() else {
            self.kit.progress(ui, scan.progress() as f32 / 100.);
            ui.ctx().request_repaint_after(Duration::from_millis(66));
            if self
                .kit
                .add_button(ui, Button::new("stop-scan", "Stop tracking"))
                .clicked()
            {
                self.stop_tracking();
            }
            return;
        };
        if v.path.is_empty() {
            match scan.canvas_path(layer) {
                Ok(path) => {
                    v.path = path;
                    v.offset = scan.scope.local(scan.first);
                }
                Err(e) => {
                    ui.colored_label(c.red, e.to_string());
                    return;
                }
            }
        }
        ui.separator();
        ui.label(
            RichText::new(format!(
                "{} frames   ·   {:.0}% min. match",
                samples.len(),
                100. * scan.min_score()
            ))
            .color(c.teal),
        );
        let last = scan.scope.local(scan.last());
        ui.horizontal(|ui| {
            if self
                .kit
                .add_button(
                    ui,
                    Button::new("goto-first", &timecode(v.offset)).hint("Go to first frame"),
                )
                .clicked()
            {
                self.e.seek(v.offset)
            }
            ui.label("to");
            if self
                .kit
                .add_button(
                    ui,
                    Button::new("goto-last", &timecode(last)).hint("Go to last reliable frame"),
                )
                .clicked()
            {
                self.e.seek(last)
            }
        });
        let mut options = vec![];
        for (l, _, _) in scan.centers(sc) {
            options.push((Method::Center, l.id.clone(), format!("Center · {}", l.name)));
        }
        for l in &sc.layers {
            if l.id != layer.id
                && l.canvas()
                && !l.world()
                && !l.locked
                && l.start <= v.offset
                && l.end() > last
                && l.prop("x").is_some()
                && l.prop("y").is_some()
            {
                options.push((Method::Follow, l.id.clone(), format!("Follow · {}", l.name)));
            }
        }
        options.push((Method::Smooth, layer.id.clone(), "Smooth camera shake".into()));
        options.push((Method::Lock, layer.id.clone(), "Lock point in place".into()));
        if v.target.is_empty()
            && let Some((method, id, _)) = options.first()
        {
            v.method = *method;
            v.target = id.clone();
        }
        let label = options
            .iter()
            .find(|(m, id, _)| v.method == *m && *id == v.target)
            .map_or("Choose target", |o| o.2.as_str());
        let current = (v.method, v.target.as_str());
        let targets = options
            .iter()
            .map(|(method, id, name)| ((*method, id.as_str()), name.as_str()));
        if let Some((method, target)) = self.kit.select(
            ui,
            Dropdown::new(("tracking method", &layer.id), label),
            current,
            targets,
        ) {
            v.target = target.to_owned();
            v.method = method;
            v.confirm = false;
        }
        let Some(dst) = sc.layer(&v.target) else { return };
        let existing = if let Some(center) = Binding::effect(dst) {
            center.animated(dst) || center.color(dst)
        } else {
            ["x", "y"]
                .iter()
                .any(|k| dst.prop(k).is_some_and(|p| !p.track.keys.is_empty()))
        };
        let locked = existing || scan.lost();
        if scan.lost() {
            ui.colored_label(
                c.amber,
                format!(
                    "Lost the point after {}. Only the reliable part will be used.",
                    timecode(last)
                ),
            );
        }
        if existing {
            ui.colored_label(
                c.amber,
                if v.method == Method::Center {
                    "Replace center keys in this interval and disable Follow color."
                } else {
                    "Combine with the existing position keys."
                },
            );
        }
        if locked {
            self.kit
                .add_checkbox(ui, "confirm", "Apply these changes", &mut v.confirm);
        }
        let commit = self
            .kit
            .wide_button(
                ui,
                Button::new("apply-track", "Apply as keyframes")
                    .primary()
                    .enabled(!locked || v.confirm),
            )
            .clicked();
        if commit {
            let target = v.target.clone();
            match scan.apply(&mut self.e, &target, v.method, v.confirm) {
                Ok(n) => {
                    self.stop_tracking();
                    self.tracks.expanded.insert(target);
                    self.notify(&format!("Motion applied  ·  {n} keys per axis"), false);
                }
                Err(e) => v.error = Some(e.to_string()),
            }
        } else if self
            .kit
            .add_button(ui, Button::new("clear-scan", "Clear path"))
            .clicked()
        {
            self.connection.session.tracker.scan = None;
            v.path.clear();
            v.token.clear();
            v.error = None;
        }
    }
}
