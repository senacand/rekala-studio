// SPDX-License-Identifier: MPL-2.0
//! Use the selected camera or, without a camera selection, the first active one.
//! Inspecting a view never changes the document. Aligning a camera is undoable.
use super::*;

impl Editor {
    fn view_camera(&self) -> Result<&Layer> {
        let scene = self.scene()?;
        let camera = || {
            scene
                .layers
                .iter()
                .map(Arc::as_ref)
                .filter(|l| l.kind == "camera")
        };
        self.current()
            .filter(|l| l.kind == "camera")
            .or_else(|| camera().find(|l| l.visible(self.focus.time)))
            .or_else(|| camera().next())
            .context("Add a camera first")
    }
    pub fn inspect_camera(&mut self) -> Result<()> {
        self.focus.inspect = crate::geometry::Lens::from_layer(self.view_camera()?, self.focus.time);
        self.focus.workspace = Workspace::World;
        Ok(())
    }

    pub fn align_camera(&mut self) -> Result<()> {
        let target = self.view_camera()?.id.clone();
        self.edit("Match camera to view", |p, f, _| {
            let sc = p.source_mut(&f.source)?;

            let cam = sc.layer_mut(&target)?;
            cam.editable()?;
            let v = f.inspect;
            for (k, val) in [
                ("x", v.eye.x),
                ("y", v.eye.y),
                ("z", v.eye.z),
                ("aimX", v.target.x),
                ("aimY", v.target.y),
                ("aimZ", v.target.z),
                ("fov", v.fov),
                ("bank", v.roll),
            ] {
                cam.set(k, f.time, val.into())?;
            }
            f.select(vec![target]);
            Ok(())
        })
    }
}
