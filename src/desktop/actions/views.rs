// SPDX-License-Identifier: MPL-2.0
//! Viewport and workspace actions, independent of viewport painting.
use super::*;

impl App {
    pub(super) fn toggle_clean(&mut self) -> Result<()> {
        ensure!(!self.e.scene()?.is_set, "A Set has no output camera");
        let view = self.e.focus.workspace;
        self.e.focus.workspace = if view.previewing() {
            view.editing()
        } else {
            view.preview()
        };
        self.canvas.cropping.clear();
        self.canvas.reframe.clear();
        self.canvas.pin_layer.clear();
        self.canvas.cancel_drag();
        Ok(())
    }

    pub(super) fn toggle_live(&mut self) {
        self.e.live = !self.e.live;
        if !self.e.live {
            self.preview.reset();
            if let Some(shot) = &mut self.shot {
                shot.reset();
            }
        }
    }

    pub(super) fn reset_layout(&mut self) {
        self.panels = Default::default();
        self.prefs.sizes = Default::default();
        self.e.focus.workspace = self.e.focus.workspace.editing();
        self.browser.tab = Tab::Assets;
    }

    pub(super) fn toggle_guides(&mut self) {
        if self.e.guides.is_empty() {
            self.e.guides.clone_from(&self.e.last_guide)
        } else {
            self.e.guides.clear()
        }
        self.prefs.guide.clone_from(&self.e.last_guide);
        self.prefs.show_guides = !self.e.guides.is_empty();
    }

    pub(super) fn set_guide(&mut self, g: String) {
        self.prefs.guide.clone_from(&g);
        self.e.last_guide.clone_from(&g);
        self.e.guides = g;
        self.prefs.show_guides = true;
    }

    pub(super) fn show_canvas(&mut self) -> Result<()> {
        ensure!(!self.e.scene()?.is_set, "Sets use 3D space only");
        self.e.focus.workspace = Workspace::Canvas;
        Ok(())
    }

    pub(super) fn toggle_canvas_plane(&mut self) -> Result<()> {
        ensure!(!self.e.scene()?.is_set, "A Set has no 2D canvas");
        self.preview.canvas_plane = !self.preview.canvas_plane;
        self.e.focus.workspace = Workspace::World;
        Ok(())
    }

    pub(super) fn viewer_home(&mut self) -> Result<()> {
        let time = self.e.focus.time;
        self.canvas.home();
        self.e.focus.inspect = Lens::default();
        if self.e.focus.workspace == Workspace::World
            && self.preview.canvas_plane
            && let Some(plane) =
                rekala_studio::geometry::CanvasPlane::for_scene(&self.e.project, self.e.scene()?, time)
        {
            self.focus_plane(plane);
        }
        Ok(())
    }

    pub(super) fn viewer_zoom(&mut self, v: f32) {
        if v > 0. {
            self.canvas.set_view(v, self.canvas.pan)
        } else {
            self.canvas.home()
        }
    }

    pub(super) fn aim_light(&mut self, id: String, target: String) -> Result<()> {
        self.e.edit("Aim light", |p, f, _| {
            p.source_mut(&f.source)?.point_at(&id, &target, f.time)
        })?;
        self.select_transform(Transform::Direction);
        Ok(())
    }
}
