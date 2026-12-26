// SPDX-License-Identifier: MPL-2.0
//! Viewport tools. A tool may own this strip (pose and surface editing), or
//! extend the common workspace controls using the remaining measured width.
use super::*;
use crate::desktop::timeline::timeline_origin;

fn transform_icon(mode: Transform, directional: bool) -> Icon {
    match mode {
        Transform::Move => Icon::Move,
        Transform::Rotate => Icon::Rotate,
        Transform::Scale => Icon::Scale,
        Transform::Aim | Transform::Direction => Icon::Aim,
        Transform::Lens => Icon::Lens,
        Transform::Adjust if directional => Icon::Sun,
        Transform::Adjust => Icon::Sliders,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Density {
    Icons,
    Compact,
    Full,
}
impl Density {
    fn at(width: f32) -> Self {
        if width < 450. {
            Self::Icons
        } else if width < 744. {
            Self::Compact
        } else {
            Self::Full
        }
    }
}

impl App {
    pub(in crate::desktop) fn light_menu(&mut self, at: Pos2) -> Result<()> {
        let t = self.e.focus.time;
        let lamp = self.e.current().filter(|l| l.light()).context("Select a light")?;
        lamp.editable()?;
        let entries: Vec<_> = self
            .e
            .scene()?
            .layers
            .iter()
            .filter(|target| target.aim_target_for(&lamp.id, t))
            .map(|target| {
                Entry::new(
                    Icon::Aim,
                    &target.name,
                    Action::AimAt(lamp.id.clone(), target.id.clone()),
                )
                .help(&format!("{}   ·   Set direction at this frame", target.kind))
            })
            .collect();
        ensure!(!entries.is_empty(), "Add a 3D object to aim at first");
        self.show_menu(
            if lamp.point_light(t) {
                "Switch to Spot and aim at…"
            } else {
                "Aim light at…"
            },
            at,
            entries,
        );
        Ok(())
    }
    pub(super) fn viewport_bar(&mut self, ui: &Ui, r: Rect, sc: &Source) {
        let c = self.kit.colors;
        let p = ui.painter();
        fill(p, r, c.bar);
        fill(p, area(r, 0., r.height() - 1., r.width(), 1.), c.base);
        let world = self.e.focus.workspace == Workspace::World;
        if let Some(l) = sc.layer(self.e.focus.primary()).filter(|l| self.posing(l)) {
            self.pose_toolbar(ui, r, l);
            return;
        }
        if world && let Some(l) = sc.layer(&self.canvas.cropping).filter(|l| l.surface_crop()) {
            self.surface_toolbar(ui, r, l);
            return;
        }

        let density = Density::at(r.width());
        let mut row = ToolRow::new(r.shrink2(vec2(8., 6.)));
        self.workspace_tabs(ui, &mut row, sc, density);
        row.divider(ui, c.line, 9.);
        let clean = self.e.focus.workspace.previewing();
        if clean {
            let now = self.e.focus.time.saturating_add(timeline_origin(&self.e));
            let room = (row.remaining() - 96.).clamp(0., 205.);
            let mut clock = row;
            label(
                p,
                clock.take(room, 0.),
                &format!("Preview     {}", timecode(now)),
                13.,
                c.secondary,
            );
        } else {
            if world {
                self.world_tools(ui, &mut row, sc, density);
            } else {
                self.canvas_tools(ui, &mut row, sc, density);
            }
            self.layer_tools(ui, &mut row, world);
        }
        self.preview_button(ui, &mut row, sc, clean);
    }

    fn workspace_tabs(&mut self, ui: &Ui, row: &mut ToolRow, sc: &Source, density: Density) {
        for (tab, icon, title, short, width, action) in [
            (
                Workspace::World,
                Icon::World,
                "3D scene",
                "3D",
                98.,
                Action::World,
            ),
            (
                Workspace::Canvas,
                Icon::Canvas,
                "2D canvas",
                "2D",
                104.,
                Action::Canvas,
            ),
        ] {
            if sc.is_set && tab == Workspace::Canvas {
                continue;
            }
            let (text, w) = match density {
                Density::Icons => ("", 34.),
                Density::Compact => (short, width - 40.),
                Density::Full => (title, width),
            };
            if self
                .kit
                .button(
                    ui,
                    row.take(w, 2.),
                    Button::new(("workspace", tab), text)
                        .icon(icon)
                        .hint(title)
                        .flat()
                        .tab(self.e.focus.workspace == tab),
                )
                .clicked()
            {
                self.action(action)
            }
        }
    }

    fn world_tools(&mut self, ui: &Ui, row: &mut ToolRow, sc: &Source, density: Density) {
        let compact = density != Density::Full;
        let controls = viewport::layout(&self.e);
        self.canvas.use_tools(controls);
        self.sync_pose_tool();
        let directional = self.e.current().is_some_and(|l| l.kind == "directional");
        for (hotkey, &viewport::Tool { mode: tool, hint }) in viewport::TOOL_KEYS.iter().zip(controls) {
            let icon = transform_icon(tool, directional);
            let tip = &format!("{hint} · {hotkey}");
            if self
                .kit
                .button(
                    ui,
                    row.take(33., 2.),
                    Button::icon_only(("transform", tool.id()), icon, tip).selected(self.canvas.mode == tool),
                )
                .clicked()
            {
                self.select_transform(tool);
            }
        }

        if density != Density::Icons {
            row.divider(ui, self.kit.colors.line, 8.);
        }
        if row.remaining() >= 69.
            && self
                .kit
                .button(
                    ui,
                    row.take(33., 2.),
                    Button::icon_only("home", Icon::Home, keyboard::tip(&Action::Home)),
                )
                .clicked()
        {
            self.action(Action::Home)
        }
        if row.remaining() >= 76.
            && !sc.is_set
            && self
                .kit
                .button(
                    ui,
                    row.take(33., 2.),
                    Button::icon_only("plane", Icon::Plane, "Show the 2D canvas in the scene")
                        .selected(self.preview.canvas_plane),
                )
                .clicked()
        {
            self.action(Action::CanvasPlane)
        }
        let lamp = self.e.current().filter(|l| l.light());
        if (lamp.is_some() || !sc.is_set) && row.remaining() >= 69. {
            let (icon, title, hint) = match lamp {
                Some(row) if row.point_light(self.e.focus.time) => {
                    (Icon::Aim, "Spot at…", "Switch to Spot and aim at an object")
                }
                Some(_) => (Icon::Aim, "Aim at…", "Aim at an object"),
                None => (
                    Icon::Match,
                    "Align camera",
                    "Align camera to view. Updates the shot transform",
                ),
            };
            let ww = if compact || row.remaining() < 225. {
                33.
            } else {
                125.
            };
            let button = row.take(ww, 2.);
            if self
                .kit
                .button(
                    ui,
                    button,
                    Button::new(("view-action", lamp.is_some()), if ww > 50. { title } else { "" })
                        .icon(icon)
                        .hint(hint)
                        .flat(),
                )
                .clicked()
            {
                if lamp.is_some() {
                    if let Err(err) = self.light_menu(button.left_bottom()) {
                        self.notify(&err.to_string(), true);
                    }
                } else {
                    self.action(Action::Align)
                }
            }
        }
    }

    fn canvas_tools(&mut self, ui: &Ui, row: &mut ToolRow, sc: &Source, density: Density) {
        let compact = density != Density::Full;
        let p = ui.painter();
        let c = self.kit.colors;
        if self
            .kit
            .button(
                ui,
                row.take(32., 2.),
                Button::icon_only("fit", Icon::Fit, "Fit canvas"),
            )
            .clicked()
        {
            self.action(Action::Zoom(0.))
        }
        let zoom = row.take(69., 2.);
        let zoom_button = click(ui, zoom, "canvas zoom").on_hover_text("Zoom");
        if zoom_button.hovered() {
            fill(p, zoom, c.hover)
        }
        label(
            p,
            area(zoom, 5., 2., 47., 26.),
            &format!("{:.0}%", self.canvas.zoom * 100.),
            13.,
            c.ink,
        );
        if zoom_button.clicked() {
            self.show_menu("Canvas zoom", zoom.left_bottom(), self.canvas.zoom_menu());
        }
        self.kit.icon(
            p,
            pos2(zoom.right() - 11., zoom.center().y),
            Icon::Down,
            14.,
            c.secondary,
        );

        let dw = if compact { 31. } else { 75. };
        if self
            .kit
            .button(
                ui,
                row.take(dw, 1.),
                Button::new("guides", if compact { "" } else { "Guides" })
                    .icon(Icon::Guides)
                    .hint("Show guides")
                    .flat()
                    .selected(!self.e.guides.is_empty())
                    .compact(),
            )
            .clicked()
        {
            self.action(Action::ToggleGuides)
        }

        let arrow = row.take(24., if compact { 8. } else { 9. });
        if self
            .kit
            .button(
                ui,
                arrow,
                Button::icon_only("guide-menu", Icon::Down, "Choose guide"),
            )
            .clicked()
        {
            self.action(Action::GuideMenu);
            if let Some(m) = &mut self.menu {
                m.origin = arrow.left_bottom();
            }
        }

        if let Some(l) = sc
            .layer(self.e.focus.primary())
            .filter(|l| l.camera_rect() && !l.locked)
        {
            self.output_toolbar(ui, row, &l.id, !compact);
        }
    }

    fn layer_tools(&mut self, ui: &Ui, row: &mut ToolRow, world: bool) {
        if world && self.e.current().is_some_and(|l| l.surface_crop() && !l.locked) && row.remaining() >= 108.
        {
            let wide = row.remaining() > 304.;
            let rect = row.take(if wide { 80. } else { 32. }, 2.);
            if self
                .kit
                .button(
                    ui,
                    rect,
                    Button::new("crop-tool", if wide { "Crop" } else { "" })
                        .icon(Icon::Crop)
                        .hint("Crop source")
                        .flat(),
                )
                .clicked()
            {
                self.action(Action::Crop)
            }
        }
        if let Some(l) = self
            .e
            .current()
            .filter(|l| l.pin_target() && l.world() == world && !l.locked)
            && row.remaining() >= 86.
        {
            let enabled = l.id == self.canvas.pin_layer;
            row.divider(ui, self.kit.colors.line, 0.);
            row.take(8., 0.);
            let wide = row.remaining() > 195.;
            let rect = row.take(if wide { 94. } else { 32. }, 4.);
            if self
                .kit
                .button(
                    ui,
                    rect,
                    Button::new("puppet", if wide { "Puppet" } else { "" })
                        .icon(Icon::Puppet)
                        .hint("Edit puppet pins")
                        .flat()
                        .selected(enabled),
                )
                .clicked()
            {
                self.action(Action::Puppet("toggle"))
            }
        }
    }

    fn preview_button(&mut self, ui: &Ui, row: &mut ToolRow, sc: &Source, clean: bool) {
        if row.remaining() < 32. || (sc.is_set && self.e.focus.parents.is_empty()) {
            return;
        }
        let (icon, title, tip, action) = if sc.is_set {
            (Icon::Back, "Back", "Return to parent timeline", Action::Back)
        } else {
            (
                Icon::Shot,
                if clean { "Back" } else { "Preview" },
                keyboard::tip(&Action::Clean),
                Action::Clean,
            )
        };
        let wide = row.remaining() >= 94.;
        let rect = row.tail(if wide { 94. } else { 32. }, 0.);
        if self
            .kit
            .button(
                ui,
                rect,
                Button::new("preview", if wide { title } else { "" })
                    .icon(icon)
                    .hint(tip)
                    .flat()
                    .selected(clean && !sc.is_set),
            )
            .clicked()
        {
            self.action(action)
        }
    }
}
