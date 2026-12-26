// SPDX-License-Identifier: MPL-2.0
//! The rectangle belongs to the canvas. Its source may be a 3D camera shared
//! by multiple feeds. Pan and zoom never change the physical camera's pose.
use super::*;

pub(super) fn active_cameras(scene: &Source, t: i32) -> Vec<&Layer> {
    let mut seen = HashSet::new();
    scene
        .layers
        .iter()
        .filter(|row| {
            row.camera_rect()
                && row.visible(t)
                && row.v(row.rect_key("outOpacity"), t, 1.) > 0.
                && row.v(row.rect_key("outWidth"), t, 1.) > 0.
                && row.v(row.rect_key("outHeight"), t, 1.) > 0.
        })
        .filter_map(|row| {
            if row.kind == "camera" {
                Some(row.as_ref())
            } else {
                scene.layer(scene.camera_for(row, t)?)
            }
        })
        .filter(|cam| seen.insert(&cam.id))
        .collect()
}
pub(super) fn strip_bounds(view: Rect, count: usize) -> Option<Rect> {
    if count < 2 || view.width() < 120. {
        return None;
    }
    Some(area(
        view,
        12.,
        12.,
        (view.width() - 24.).min(126. * count as f32),
        26.,
    ))
}
impl App {
    pub(super) fn camera_strip(&mut self, ui: &Ui, view: Rect, cameras: &[&Layer]) {
        let Some(strip) = strip_bounds(view, cameras.len()) else {
            return;
        };
        let step = strip.width() / cameras.len() as f32;
        let p = ui.painter();
        let c = rgb(0x72dfcf);
        let matte = rgb(0x0e1016);
        let plate = rgb(0x1b1e27);
        fill(p, strip.expand(2.), matte);
        for (i, lens) in cameras.iter().enumerate() {
            let r = area(strip, i as f32 * step, 0., (step - 2.).max(1.), strip.height());
            let hit = region(ui, r, ("view lens", &lens.id), Sense::click()).on_hover_text(if lens.locked {
                format!("{} · Locked", lens.name)
            } else {
                format!("{} · Double-click to frame", lens.name)
            });
            let name = if step < 120. {
                lens.name.split('·').next().unwrap_or(&lens.name).trim()
            } else {
                &lens.name
            };
            let selected = lens.id == self.e.focus.primary();
            fill(
                p,
                r,
                if selected {
                    c
                } else if hit.hovered() {
                    matte
                } else {
                    plate
                },
            );
            center(
                p,
                r,
                &ellipsis(p, name, 12., (step - 9.).max(0.)),
                12.,
                if selected { plate } else { rgb(0xf7f8fa) },
            );
            if selected || i == 0 {
                fill(
                    p,
                    area(r, 0., r.height() - 2., r.width(), 2.),
                    if selected { plate } else { c },
                );
            }
            if !hit.clicked() && !hit.secondary_clicked() {
                continue;
            }
            if lens.locked {
                self.notify("Unlock this camera in the timeline to select it", false);
                continue;
            }
            if self.e.focus.primary() != lens.id {
                self.e.focus.select(vec![lens.id.clone()]);
                self.e.focus.channel = "x".into();
                self.canvas.mode = Transform::Move;
                self.fields.tab = InspectorPage::Camera;
            }
            if hit.secondary_clicked() {
                self.object_menu(r.left_bottom());
            } else if hit.double_clicked() {
                self.frame_selection();
            }
        }
    }
    pub(super) fn output_toolbar(&mut self, ui: &Ui, row: &mut ToolRow, id: &str, named: bool) {
        let wide = named && row.remaining() >= 271.;
        if row.remaining() < 108. {
            return;
        }
        row.divider(ui, self.kit.colors.line, 0.);
        row.take(8., 0.);
        for (mode, icon, name, tip, width) in [
            (
                false,
                Icon::Layout,
                "Layout",
                "Move or resize the output. Alt + drag an edge to crop.",
                78.,
            ),
            (
                true,
                Icon::Crop,
                "Reframe",
                "Drag to pan the picture. Scroll inside the output to zoom.",
                86.,
            ),
        ] {
            let w = if wide { width } else { 34. };
            let rect = row.take(w, 4.);
            if self
                .kit
                .button(
                    ui,
                    rect,
                    Button::new(("framing", mode), if wide { name } else { "" })
                        .icon(icon)
                        .hint(tip)
                        .flat()
                        .selected(mode == (self.canvas.reframe == id)),
                )
                .clicked()
            {
                self.canvas.cropping.clear();
                self.canvas.reframe = if mode { id.into() } else { String::new() };
                self.canvas.pin_layer.clear();
                self.canvas.pin.clear();
                let key = if mode { "outSpan" } else { "outX" };
                if let Some(l) = self.e.current() {
                    let k = l.rect_key(key);
                    self.fields.reveal = Some((id.into(), k.into()));
                    self.e.focus.channel = k.into();
                }
            }
        }
    }
    pub(super) fn framing_item(&self, r: Rect, pos: Pos2) -> Option<&CanvasItem> {
        if self.canvas.reframe.is_empty() || self.canvas.reframe != self.e.focus.primary() || !r.contains(pos)
        {
            return None;
        }
        self.preview
            .frame()?
            .items
            .iter()
            .rev()
            .find(|i| i.id == self.canvas.reframe && !i.locked && i.contains(to_unit(r, pos)))
    }
    pub(super) fn zoom_source(&mut self, r: Rect, pos: Pos2, dy: f32) -> Result<()> {
        let item = self
            .framing_item(r, pos)
            .context("Select a camera output first")?;
        let uv = item
            .unproject(to_unit(r, pos))
            .context("Output is too small")?
            .as_dvec2();
        let ratio = 1.1_f64.powf((-f64::from(dy) / 40.).clamp(-4., 4.));
        self.e.edit("Zoom camera output", |p, f, _| {
            let row = p.source_mut(&f.source)?.layer_mut(f.primary())?;
            row.reframe(f.time, uv, uv, ratio)?;
            f.channel = row.rect_key("outSpan").into();
            Ok(())
        })
    }
}
