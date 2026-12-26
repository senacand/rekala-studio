// SPDX-License-Identifier: MPL-2.0
use super::*;
impl App {
    pub(in crate::desktop) fn volume_strip(&mut self, ui: &Ui, r: Rect) {
        let (p, c, w) = (ui.painter(), self.kit.colors, r.width());
        if self
            .kit
            .button(
                ui,
                area(r, w - 304., 1., 26., 22.),
                Button::icon_only(
                    "volume",
                    if self.e.volume > 0. {
                        Icon::Volume
                    } else {
                        Icon::Muted
                    },
                    "Mute preview",
                ),
            )
            .clicked()
        {
            self.e.set_volume(if self.e.volume > 0. {
                0.
            } else {
                self.e.restore_volume
            });
        }
        let mut volume = self.e.volume;
        let hit = self
            .kit
            .slider(
                ui,
                area(r, w - 273., 1., 78., 22.),
                &mut volume,
                Slider::new("preview vol", "Preview volume").compact(),
            )
            .on_hover_text("Preview volume · Esc to cancel");
        if hit.changed() {
            self.e.set_volume(volume);
        }
        let active = hit.hovered() || hit.dragged() || hit.has_focus();
        let number = area(r, w - 189., 1., 39., 22.);
        let res =
            click(ui, number, "preview volume number").on_hover_text("Set preview volume for all projects");
        if res.hovered() {
            fill(p, number, c.raised)
        }
        center(
            p,
            number,
            &format!("{:.0}%", self.e.volume * 100.),
            12.,
            if active { c.teal } else { c.secondary },
        );
        if res.clicked() {
            self.dialogs.push(Dialog::Name(
                Naming::Volume,
                format!("{:.0}", self.e.volume * 100.),
            ));
        }
    }
    pub(super) fn view_footer(&mut self, ui: &mut Ui, r: Rect) {
        let pp = ui.painter().clone();
        let p = &pp;
        let c = self.kit.colors;
        fill(p, r, c.panel);
        let w = r.width();
        let hint = self.viewer_hint();
        let perf = format!(
            "{}    ·    {:.2} ms    ·    {} triangles    ·    {} frames ahead",
            self.preview.name,
            self.preview.elapsed,
            self.preview.frame().map_or(0, |f| f.triangles),
            self.preview.ahead
        );
        let tips = area(r, 9., 0., (w - 325.).max(0.), 25.);
        // Preserve entire shortcuts as the viewer shrinks.
        let mut visible = hint;
        while !visible.is_empty() && measure(p, visible, 12.) > tips.width() {
            visible = visible
                .rsplit_once("    ")
                .map_or("", |(before, _)| before.trim_end());
        }
        if visible.is_empty()
            && hint.starts_with("Alt + drag edge")
            && measure(p, "Alt + drag to crop", 12.) <= tips.width()
        {
            visible = "Alt + drag to crop"
        }
        label(p, tips, visible, 12., c.secondary);
        region(ui, tips, "graphics info", Sense::hover()).on_hover_text(if visible == hint {
            perf
        } else {
            format!("{hint}\n{perf}")
        });
        self.volume_strip(ui, r);
        vline(p, r.shrink(6.), r.right() - 145., c.line);
        let q = area(r, w - 140., 0., 103., 24.);
        let caption = self.e.quality.label();
        let res = click(ui, q, "quality").on_hover_text("Preview quality");
        if res.hovered() {
            fill(p, q, c.raised)
        }
        self.kit
            .icon(p, q.min + vec2(13., 12.), Icon::Sliders, 14., c.secondary);
        label(
            p,
            area(q, 25., 0., 56., 24.),
            &ellipsis(p, caption, 12., 56.),
            12.,
            c.secondary,
        );
        self.kit
            .icon(p, q.min + vec2(88., 12.), Icon::Down, 14., c.secondary);
        if res.clicked() {
            self.action(Action::Quality);
            if let Some(m) = &mut self.menu {
                m.origin = q.left_bottom();
            }
        }
        vline(p, r.shrink(6.), r.right() - 40., c.line);
        if self
            .kit
            .button(
                ui,
                area(r, w - 36., 0., 30., 24.),
                Button::icon_only(
                    "maximize",
                    if self.panels.maximized {
                        Icon::Restore
                    } else {
                        Icon::Expand
                    },
                    keyboard::tip(&Action::Maximize),
                ),
            )
            .clicked()
        {
            self.action(Action::Maximize)
        }
    }
    fn viewer_hint(&self) -> &'static str {
        let world = self.e.focus.workspace == Workspace::World;
        if self.e.focus.workspace.previewing() {
            "Preview     M   Pin frame     Shift + click   Pin a point"
        } else if world && !self.canvas.pin_layer.is_empty() {
            "3D plane     Click to add a pin     Drag to pose     Enter   Finish"
        } else if !self.canvas.pin_layer.is_empty() {
            "Click to add a pin     Drag to pose     Shift   Lock axis     Enter   Finish"
        } else if !self.canvas.cropping.is_empty() {
            "Drag edges to crop     Shift   Fine adjustment     Enter   Finish"
        } else if !world && !self.canvas.reframe.is_empty() {
            "Drag to pan the image     Wheel to zoom it"
        } else if world && self.preview.frame().is_some_and(|v| v.sheet.is_some()) {
            "Double-click a layer to edit on the 2D canvas"
        } else if world && self.e.current().is_some_and(|l| l.kind == "camera") {
            "F   Frame camera     W   Move     E   Aim     R   Lens"
        } else if world
            && self
                .e
                .current()
                .is_some_and(|l| l.kind == "model" && l.prop("j0rx").is_some() && !l.locked)
            && self.e.focus.selected.len() == 1
        {
            if self.pose_index().is_some() {
                "W   Move     E   Rotate     B   Exit bones"
            } else {
                "B   Pose bones     F   Frame selection"
            }
        } else if world && let Some(l) = self.e.current().filter(|l| l.light()) {
            if l.point_light(self.e.focus.time) {
                "W   Move     E   Aim as spot     R   Light settings"
            } else if l.kind == "directional" {
                "W   Move icon     E   Aim     R   Intensity"
            } else {
                "W   Move     E   Aim     R   Beam and range"
            }
        } else if world && rekala_studio::viewport::layout(&self.e).len() == 4 {
            "W   Move     E   Rotate     R   Scale     T   Object controls"
        } else if world {
            "RMB + WASD   Fly     Alt + drag   Orbit     F   Frame selection"
        } else if self.e.current().is_some_and(|l| {
            l.canvas() && !l.locked && !l.effect() && (l.prop("clipLeft").is_some() || l.camera_rect())
        }) && self.e.focus.selected.len() == 1
        {
            "Alt + drag edge   Crop     Middle drag   Pan     Right-click   Actions"
        } else {
            "Wheel   Zoom     Middle drag   Pan     Right-click   Actions"
        }
    }
}
