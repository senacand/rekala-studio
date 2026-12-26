// SPDX-License-Identifier: MPL-2.0
use super::library::DropItem;
use super::*;
use glam::{Quat, Vec3};
use rekala_studio::render::CanvasItem;
mod crop;
mod footer;
mod handles;
mod input;
mod joints;
mod monitor;
mod outputs;
mod selection;
mod surface;
mod toolbar;
mod transform;
use selection::{Control, Outline, Turn};
mod world;
use world::Gizmo;

mod guides;
pub(super) use guides::menu as guide_menu;
enum Drag {
    Reframe(CanvasItem, Pos2),
    Pin(String, CanvasItem, Pos2),
    Body,
    Corner(usize, CanvasItem),
    Crop(crop::Gesture),
    Spin(Turn),
    Pan,
    World(Gizmo),
    Orbit,
    Look,
    Truck,
    Box(Pos2, Vec<String>),
}
pub(super) struct Canvas {
    pub reframe: String,
    pub cropping: String,
    pub pin_layer: String,
    pub mesh: bool,
    pub pin: String,
    pub mode: Transform,
    tools: &'static [viewport::Tool],
    pub zoom: f32,
    pub pan: Vec2,
    framing: Option<(Rect, Rect)>,
    last: Option<(Pos2, Instant, String)>,
    drag: Option<Drag>,
    drag_origin: Option<Pos2>,
    snap: Option<guides::Snap>,
    show_shot: bool,
}
impl Default for Canvas {
    fn default() -> Self {
        Self {
            reframe: String::new(),
            cropping: String::new(),
            pin_layer: String::new(),
            mesh: false,
            pin: String::new(),
            mode: Transform::Move,
            tools: &[],
            zoom: 1.,
            pan: Vec2::ZERO,
            framing: None,
            last: None,
            drag: None,
            drag_origin: None,
            snap: None,
            show_shot: true,
        }
    }
}
impl Canvas {
    /// W/E/R/T select a slot. Keeping that slot when switching between a
    /// model, a camera and a light also keeps the visible handle in sync.
    fn use_tools(&mut self, tools: &'static [viewport::Tool]) {
        if tools.is_empty() {
            return;
        }
        if let Some(slot) = self.tools.iter().position(|t| t.mode == self.mode) {
            self.mode = tools.get(slot).map_or(Transform::Move, |t| t.mode);
        } else if !tools.iter().any(|t| t.mode == self.mode) {
            self.mode = Transform::Move;
        }
        self.tools = tools;
    }

    // Pan is the content offset sampled at the viewport center in both
    // the UI and the editor protocol. Dragging the paper right decreases it.
    pub(super) fn set_view(&mut self, zoom: f32, pan: Vec2) {
        self.zoom = zoom.clamp(0.25, 12.);
        self.pan = pan.clamp(Vec2::splat(-0.5), Vec2::splat(0.5));
    }
    fn fit_rect(&mut self, view: Rect, fit: Rect) -> Rect {
        self.framing = Some((view, fit));
        let size = fit.size() * self.zoom;
        Rect::from_center_size(fit.center() - self.pan * size, size)
    }
    fn zoom_at(&mut self, r: Rect, pos: Pos2, factor: f32) {
        let zoom = (self.zoom * factor).clamp(0.25, 12.);
        let offset = (pos - r.center()) / r.size().max(Vec2::splat(1.)) - self.pan;
        self.set_view(zoom, self.pan + offset * (1. - self.zoom / zoom));
    }
    fn focus_rect(&mut self, bounds: Rect) {
        self.home();
        let Some((view, fit)) = self.framing else { return };
        let size = bounds.size() * fit.size();
        if size.x <= 0. || size.y <= 0. {
            return;
        }
        let zoom = (view.width() / size.x).min(view.height() / size.y) * 0.71;
        if zoom > 1. {
            self.set_view(zoom.min(8.), bounds.center() - pos2(0.5, 0.5));
        }
    }
    fn zoom_menu(&self) -> Vec<Entry> {
        let mut entries = vec![
            Entry::new(Icon::Fit, "Fit canvas", Action::Zoom(0.)),
            Entry::new(Icon::ZoomIn, "Zoom in", Action::Zoom(self.zoom * 1.25)).help("Wheel up"),
            Entry::new(Icon::ZoomOut, "Zoom out", Action::Zoom(self.zoom * 0.8)).help("Wheel down"),
        ];
        entries.extend([25, 50, 75, 100, 150, 200, 400, 800].into_iter().map(|n| {
            let icon = if (100. * self.zoom - n as f32).abs() < 0.5 {
                Icon::Check
            } else {
                Icon::Blank
            };
            Entry::new(icon, &format!("{n}%"), Action::Zoom(n as f32 / 100.)).help("Relative to fit")
        }));
        entries
    }
    pub fn forget_hit(&mut self) {
        self.last = None;
    }
    pub fn shot_visible(&self) -> bool {
        self.show_shot
    }
    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }
    pub fn cancel_drag(&mut self) {
        self.drag = None;
        self.snap = None;
        self.drag_origin = None;
    }
    pub fn home(&mut self) {
        self.reframe.clear();
        self.cropping.clear();
        self.zoom = 1.;
        self.pan = Vec2::ZERO;
        self.cancel_drag();
    }
}
pub(super) fn ratio_label(w: u32, h: u32) -> String {
    let (mut a, mut b) = (w, h);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    format!("{}:{}", w / a.max(1), h / a.max(1))
}
fn control_points(item: &CanvasItem, target: Rect) -> [Pos2; 8] {
    let [a, b, c, d] = item.corners().map(|x| to_screen(target, x));
    [
        a,
        a.lerp(b, 0.5),
        b,
        b.lerp(c, 0.5),
        c,
        c.lerp(d, 0.5),
        d,
        d.lerp(a, 0.5),
    ]
}
impl App {
    pub(super) fn viewer(&mut self, ui: &mut Ui, r: Rect) {
        let doc = self.e.project.clone();
        let Some(sc) = doc.source(&self.e.focus.source) else {
            return;
        };
        let p = ui.painter().clone();
        let c = self.kit.colors;
        fill(&p, r, rgb(0x101114));
        let top = 42.;
        let bot = 25.;
        let view = area(r, 0., top, r.width(), r.height() - top - bot);
        self.sync_canvas_tools();
        self.viewport_bar(ui, area(r, 0., 0., r.width(), top), sc);
        let clean = self.e.focus.workspace.previewing();
        let world = self.e.focus.workspace == Workspace::World;
        let cameras = if world {
            outputs::active_cameras(sc, self.e.focus.time)
        } else {
            vec![]
        };
        if !self.e.live {
            self.preview_notice(ui, view, None);
            self.view_footer(ui, area(r, 0., r.height() - bot, r.width(), bot));
            return;
        }
        if world
            && let Some(l) = sc
                .layer(self.e.focus.primary())
                .filter(|l| l.world() && (self.posing(l) || l.id == self.canvas.cropping))
        {
            self.surface_workspace(ui, view, sc, l);
            self.view_footer(ui, area(r, 0., r.height() - bot, r.width(), bot));
            return;
        }
        let (presented, display_tick) = if clean {
            let (parent, at) =
                rekala_studio::scope::outer_frame(&doc, &sc.id, self.e.focus.time, &self.e.focus.parents);
            (doc.source(parent).unwrap_or(sc), at)
        } else {
            (sc, self.e.focus.time)
        };
        let [w, h] = presented.dimensions(&doc);
        let fit = fit_inside(
            view.shrink(if clean { 0. } else { 20. }),
            w as f32 / h.max(1) as f32,
        );
        let target = if world {
            view
        } else if clean {
            fit
        } else {
            self.canvas.fit_rect(view, fit)
        };
        let dims = if world {
            let pixels = view.size() * ui.ctx().pixels_per_point();
            let size = [
                pixels.x.round().clamp(2., 7680.) as u32,
                pixels.y.round().clamp(2., 4320.) as u32,
            ];
            if self.e.quality == MonitorQuality::Draft {
                rekala_studio::media::fit(size, 640)
            } else {
                size
            }
        } else {
            self.preview.monitor(&self.e, [w, h])
        };
        self.preview.hardware = self.prefs.hw_decode && !self.launch.software_decode;
        let review = if !world && self.e.auto_review && !self.e.focus.playing && !self.e.in_gesture() {
            self.job
                .matching_frame(&doc, &self.e.root, &presented.id, display_tick)
        } else {
            None
        };
        let result = self
            .preview
            .update(&self.e, dims, preview::Monitor::Editor, review);
        if let Err(err) = result {
            self.notify(&err.to_string(), true)
        }
        if let Some(msg) = self.preview.fault.clone()
            && self.preview.id().is_none()
        {
            self.preview_notice(ui, view, Some(&msg));
            self.view_footer(ui, area(r, 0., r.height() - bot, r.width(), bot));
            return;
        }
        let painter = p.with_clip_rect(view);
        if let Some(tex) = self.preview.id() {
            let dst = if world && let Some(frame) = self.preview.frame() {
                let aspect = frame.texture.width() as f32 / frame.texture.height().max(1) as f32;
                Rect::from_center_size(target.center(), vec2(target.height() * aspect, target.height()))
            } else {
                target
            };
            picture(&painter, dst, tex);
            if !clean && !world {
                border(&painter, dst, rgb(0x191b20));
            }
        } else if self.preview.fault.is_none() {
            center(&painter, view, "Preparing preview…", 14., c.secondary)
        }
        if !clean {
            if !world {
                guides::show(
                    &painter.with_clip_rect(view.intersect(target)),
                    &self.kit,
                    target,
                    &self.e.guides,
                );
                if self.tracking_active() {
                    self.paint_track(&painter, target)
                } else {
                    if !self.e.focus.playing && (self.preview.valid(&self.e) || self.e.in_gesture()) {
                        self.paint_handles(&painter, target, view);
                    }
                }
            }
            let displayed = self.preview.shown_world.clone();
            let mut overlay = world::Overlay::default();
            if world {
                self.draw_world(&painter, view, displayed.as_deref().unwrap_or(sc), &mut overlay);
                if self.canvas.show_shot
                    && !self.preview.canvas_plane
                    && !sc.is_set
                    && sc.layers.iter().any(|l| l.kind == "camera")
                    && view.width() > 390.
                {
                    self.shot_monitor(ui, view, [w, h], &cameras, &mut overlay);
                }
            }
            self.viewer_input(ui, view, target, sc, &overlay);
            if world {
                self.camera_strip(ui, view, &cameras);
            }
        } else {
            self.preview_input(ui, target);
        }
        self.view_footer(ui, area(r, 0., r.height() - bot, r.width(), bot));
        self.preview_status(ui, view, &painter);
    }

    fn sync_canvas_tools(&mut self) {
        if !self.canvas.cropping.is_empty()
            && (self.canvas.cropping != self.e.focus.primary()
                || self.e.focus.selected.len() != 1
                || self.e.focus.workspace.previewing()
                || !self.canvas.reframe.is_empty()
                || !self.canvas.pin_layer.is_empty()
                || !self.e.current().is_some_and(|l| {
                    !l.locked
                        && (if self.e.focus.workspace == Workspace::World {
                            l.surface_crop()
                        } else {
                            l.canvas()
                        })
                }))
        {
            self.canvas.cropping.clear();
        }
        if !self.canvas.reframe.is_empty()
            && (self.canvas.reframe != self.e.focus.primary()
                || !self.e.current().is_some_and(|l| l.camera_rect() && !l.locked))
        {
            self.canvas.reframe.clear();
        }
        if !self.canvas.pin_layer.is_empty() && !self.e.current().is_some_and(|l| self.posing(l)) {
            self.canvas.pin_layer.clear();
            self.canvas.pin.clear();
        }
    }

    fn preview_status(&self, ui: &Ui, view: Rect, painter: &Painter) {
        let c = self.kit.colors;
        if self.shaders.busy() {
            let bar = area(view, 7., 7., 193., 27.);
            fill(painter, bar, c.raised);
            self.kit.icon(
                painter,
                bar.left_center() + vec2(17., 0.),
                Icon::Refresh,
                15.,
                c.teal,
            );
            label(
                painter,
                area(bar, 31., 0., 158., 27.),
                "Preparing Rekala Looks…",
                12.,
                c.ink,
            );
        } else if let Some(msg) = &self.preview.fault {
            let warn = area(
                view,
                6.,
                6.,
                (measure(painter, msg, 12.) + 42.).min(view.width() - 12.),
                26.,
            );
            fill(painter, warn, c.raised);
            self.kit.icon(
                painter,
                area(warn, 6., 0., 18., 26.).center(),
                Icon::Warn,
                16.,
                c.amber,
            );
            label(
                painter,
                area(warn, 27., 1., warn.width() - 30., 24.),
                msg,
                12.,
                c.ink,
            );
            region(ui, warn, "gpu error", Sense::hover()).on_hover_text(msg);
        }
    }
    fn preview_notice(&mut self, ui: &Ui, r: Rect, error: Option<&str>) {
        let c = self.kit.colors;
        let p = ui.painter();
        let cy = r.center().y;
        fill(p, r, c.base);
        let title = if error.is_some() {
            "Preview paused"
        } else {
            "Live preview off"
        };
        let reason = error.unwrap_or("Resume the preview here or from the View menu.");
        center(
            p,
            rect(r.left() + 20., cy - 54., r.width() - 40., 34.),
            title,
            20.,
            c.ink,
        );
        let w = (r.width() - 52.).max(12.);
        let full = rect(r.left() + 26., cy - 9., w, 22.);
        center(p, full, &ellipsis(p, reason, 14., w), 14., c.secondary);
        region(ui, full, "paused reason", Sense::hover()).on_hover_text(reason);
        let button = rect(r.center().x - 96., cy + 58., 192., 32.);
        if self
            .kit
            .button(
                ui,
                button,
                Button::new(
                    "retry",
                    if error.is_some() {
                        "Retry preview"
                    } else {
                        "Resume preview"
                    },
                )
                .icon(Icon::Refresh)
                .hint("Reload live rendering")
                .primary(),
            )
            .clicked()
        {
            self.action(if error.is_some() {
                Action::Reload
            } else {
                Action::ToggleLive
            });
        }
    }
    fn preview_input(&mut self, ui: &Ui, target: Rect) {
        let hit = region(ui, target, "clean preview", Sense::click());
        if let Some(pos) = hit.interact_pointer_pos() {
            if hit.secondary_clicked() {
                self.viewer_menu(pos);
            } else if hit.clicked() && ui.input(|i| i.modifiers.shift) {
                let uv = (pos - target.min) / target.size();
                self.e.focus.playing = false;
                match self.e.mark("add", "", "", Some([uv.x, uv.y])) {
                    Ok(_) => self.notify("Pinned this point", false),
                    Err(err) => self.notify(&format!("{err:#}"), true),
                }
            }
        }
        if let Some(m) = self.e.active_mark() {
            let x = n(m, "x", -1.) as f32;
            let y = n(m, "y", -1.) as f32;
            if (0.0..=1.).contains(&x) && (0.0..=1.).contains(&y) {
                let center = target.min + target.size() * vec2(x, y);
                let p = ui.painter().with_clip_rect(target);
                for (radius, color) in [
                    (12.7, rgb(0x101114)),
                    (9.9, self.kit.colors.amber),
                    (5.7, rgb(0x422c15)),
                ] {
                    draw_diamond(&p, center, radius, color, true);
                }
                if hit.hover_pos().is_some_and(|v| v.distance(center) < 14.) {
                    let note = s(m, "note");
                    hit.on_hover_text(if note.is_empty() { "Pin" } else { note });
                }
            }
        }
    }
}
#[cfg(test)]
mod canvas_tests {
    use super::*;
    #[test]
    fn camera_and_light_follow_the_model_tool_slot() {
        const MODEL: &[viewport::Tool] = &[
            viewport::Tool::new(Transform::Move, "Move"),
            viewport::Tool::new(Transform::Rotate, "Rotate"),
            viewport::Tool::new(Transform::Scale, "Scale"),
            viewport::Tool::new(Transform::Adjust, "Object controls"),
        ];
        const CAMERA: &[viewport::Tool] = &[
            viewport::Tool::new(Transform::Move, "Move"),
            viewport::Tool::new(Transform::Aim, "Aim"),
            viewport::Tool::new(Transform::Lens, "FOV"),
        ];
        const LAMP: &[viewport::Tool] = &[
            viewport::Tool::new(Transform::Move, "Move"),
            viewport::Tool::new(Transform::Direction, "Point"),
            viewport::Tool::new(Transform::Adjust, "Range"),
        ];
        let mut canvas = Canvas::default();
        canvas.use_tools(MODEL);
        canvas.mode = Transform::Rotate;
        canvas.use_tools(&[]);
        canvas.use_tools(CAMERA);
        assert!(canvas.mode == Transform::Aim);
        canvas.use_tools(LAMP);
        assert!(canvas.mode == Transform::Direction);
        canvas.mode = Transform::Adjust;
        canvas.use_tools(MODEL);
        assert!(canvas.mode == Transform::Scale);
        canvas.mode = Transform::Adjust;
        canvas.use_tools(CAMERA);
        assert!(canvas.mode == Transform::Move);
    }
    #[test]
    fn zoom_preserves_the_normalized_coordinate_under_the_pointer() {
        let mut canvas = Canvas::default();
        let view = rect(240., 100., 1000., 720.);
        let fit = rect(260., 190., 960., 540.);
        let position = pos2(876., 340.);
        canvas.set_view(1.65, vec2(0.16, -0.11));
        let before = canvas.fit_rect(view, fit);
        assert!(before.center().x < view.center().x && before.center().y > view.center().y);
        let a = (position - before.min) / before.size();
        canvas.zoom_at(before, position, 1.16);
        let after = canvas.fit_rect(view, fit);
        let b = (position - after.min) / after.size();
        assert!((b - a).length() < 0.00001);
        canvas.set_view(25., vec2(-1., 2.));
        assert_eq!((canvas.zoom, canvas.pan), (12., vec2(-0.5, 0.5)));
    }
    #[test]
    fn framing_brings_off_center_selection_to_view_center() {
        let mut canvas = Canvas::default();
        let view = rect(240., 100., 1000., 720.);
        let fit = rect(260., 190., 960., 540.);
        let bounds = rect(0.55, 0.08, 0.25, 0.1);
        canvas.fit_rect(view, fit);
        canvas.focus_rect(bounds);
        let paper = canvas.fit_rect(view, fit);
        let center = paper.min + paper.size() * bounds.center().to_vec2();
        assert!((center - view.center()).length() < 0.001);
        assert!((paper.width() * bounds.width() - view.width() * 0.71).abs() < 0.001);
        canvas.focus_rect(rect(0., 0., 1., 1.));
        assert_eq!(canvas.fit_rect(view, fit), fit);
    }
}
