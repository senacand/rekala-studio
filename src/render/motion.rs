// SPDX-License-Identifier: MPL-2.0
//! Screen-space shutter. The only history is a second evaluation of this
//! snapshot. Scrubs, parallel exports and MCP reviews can visit any tick first.
use super::*;
use crate::animation::Rate;
use fx::{Effect, Inputs};
use glam::{Mat4, Vec3};

pub(super) const ID: &str = "motionBlur";
pub(super) const FLOW: &str = "MotionField";
pub(super) const EXPOSE: &str = "MotionExposure";

/// A 24/30 fps clip may give us the same picture on adjacent 60 Hz ticks.
/// Measure across one source frame, then divide by that interval for exposure.
fn interval(v: &View<'_>, row: &Layer) -> i32 {
    if row.kind != "video" || row.f("holdFrame", v.tick, -1.) >= 0. {
        return 1;
    }
    let fps = v
        .project
        .asset(&row.asset)
        .map_or(60., |a| n(a, "sourceFps", 60.));
    let speed = row.retimed(f64::from(v.tick)).1.abs();
    if fps * speed > 0. {
        (60. / (fps * speed)).round().clamp(1., 5.) as i32
    } else {
        1
    }
}

fn cut(scene: &Source, a: i32, b: i32) -> bool {
    scene.layers.iter().any(|r| {
        matches!(r.kind.as_str(), "video" | "scene" | "camera" | "feed") && r.visible(a) != r.visible(b)
    })
}

fn reference_tick(v: &View<'_>, row: &Layer, effect: &Layer) -> Option<i32> {
    let t = v.tick;
    let gap = if row.kind == "output" {
        v.source
            .layers
            .iter()
            .filter(|l| l.kind == "video" && l.visible(t))
            .map(|l| interval(v, l))
            .max()
            .unwrap_or(1)
    } else {
        interval(v, row)
    };
    let before = t - gap;
    if before < 0
        || !effect.visible(before)
        || !row.visible(before)
        || v.source.effect_owner(effect, before) != row.id
    {
        return None;
    }
    match row.kind.as_str() {
        "output" if cut(v.source, before, t) => None,
        "scene" => {
            let inner = v.project.source(&row.source)?;
            let a = row.time(before, inner.ticks);
            let b = row.time(t, inner.ticks);
            (!cut(inner, a, b)).then_some(before)
        }
        _ => Some(before),
    }
}

impl Renderer {
    pub(super) fn motion_blur(
        &mut self,
        f: &mut Frame,
        v: &View<'_>,
        effect: &Layer,
        source: &Texture,
        quad: Option<&art::Quad>,
    ) -> Result<Option<Texture>> {
        let mix = effect.f("strength", v.tick, 1.).clamp(0., 1.);
        let angle = effect.f("shutter", v.tick, 180.).clamp(0., 360.);
        if mix == 0. || angle == 0. || v.tick == 0 {
            return Ok(None);
        }
        let row = v
            .source
            .layer(v.source.effect_owner(effect, v.tick))
            .context("Motion blur needs a visible layer, camera or Scene Output")?;
        let Some(tick) = reference_tick(v, row, effect) else {
            return Ok(None);
        };
        let prior = View { tick, ..*v };
        let ticks = 60. / Rate::from_code(v.project.rate)?.fps() as f32;
        let exposure = ticks * angle / (360. * (v.tick - tick) as f32);
        let samples = effect.f("samples", v.tick, 16.).round().clamp(2., 32.);
        let mut state = Effect::new(source, v.tick, 0);
        state.parameters[0] = [mix, exposure, samples, 0.];

        // The actual quad includes type layout, nonuniform size and perspective.
        // Map each old pixel to the new texture, preserving alpha at the edges.
        let mut inputs = Inputs::default();
        let field;
        if let Some(now) = quad.filter(|q| {
            q.pose.is_none()
                && !row.world()
                && matches!(row.kind.as_str(), "solid" | "ellipse" | "ring" | "image" | "text")
        }) {
            let (_, old) = self.content(f, &prior, row)?;
            if now.matrix == old.matrix {
                return Ok(None);
            }
            let from = Mat4::from_cols_array(&old.matrix);
            if from.determinant().abs() < 1e-9 {
                return Ok(None);
            }
            let map = Mat4::from_cols_array(&now.matrix) * from.inverse();
            if !map.is_finite() {
                return Ok(None);
            }
            state.forward = map.to_cols_array();
        } else {
            let dims = [source.width(), source.height()];
            let previous = self.motion_reference(f, &prior, row, effect, dims)?;
            let cell = dims[0].max(dims[1]).div_ceil(192).max(4);
            let grid = dims.map(|d| d.div_ceil(cell));
            // Signed velocities are stored around byte 128 so stationary
            // pixels survive quantization exactly.
            state.parameters[0][3] = cell as f32;
            state.parameters[1] = [grid[0] as f32, grid[1] as f32, 0., 0.];
            field = self.pass(
                f,
                FLOW,
                &state,
                source,
                Inputs {
                    size: Some(grid),
                    other: Some(&previous),
                    ..Default::default()
                },
            )?;
            inputs.other = Some(&field);
        }
        self.pass(f, EXPOSE, &state, source, inputs).map(Some)
    }

    /// Reference geometry never enters the interactive hit list. Nested time
    /// samples are disabled while resolving the unblurred stack prefix.
    fn motion_reference(
        &mut self,
        f: &mut Frame,
        prior: &View<'_>,
        row: &Layer,
        effect: &Layer,
        dims: [u32; 2],
    ) -> Result<Texture> {
        let items = f.items.len();
        let picks = f.picks.len();
        let subject = f.subject.take();
        f.reference = Some(effect.id.clone());
        // Export usually decodes forwards only. Give alternating video samples
        // the same bounded cache as the editor instead of reopening the file.
        self.decoders.seekable();
        let sample = match row.kind.as_str() {
            "output" => self.compose_inner(f, prior),
            "camera" => self.content(f, prior, row).map(|(tex, _)| tex),
            _ if row.world() => self.plane_picture(f, prior, row, dims),
            _ => self.isolated(f, prior, Some(row)),
        };
        f.reference = None;
        f.subject = subject;
        f.items.truncate(items);
        f.picks.truncate(picks);
        sample
    }

    /// The gallery shows a passing ball over stationary scenery. Use the
    /// production exposure pass so the thumbnail also exercises transparency.
    pub(super) fn motion_card(&mut self, f: &mut Frame, day: Texture, hover: Option<u32>) -> Result<Texture> {
        let phase = hover.map_or(0.55, |frame| (frame % 36) as f32 / 36.);
        let x = phase * 2.8 - 1.4;
        let overlay = self.gpu.target(day.width(), day.height());
        for (i, (dx, dy, d, color)) in [
            (0., 0., 0.89, [1., 0.17, 0.03, 1.]),
            (-0.06, 0.07, 0.60, [1., 0.64, 0.04, 1.]),
            (-0.10, 0.10, 0.30, [1., 0.96, 0.80, 1.]),
        ]
        .into_iter()
        .enumerate()
        {
            let mut q = art::Quad::disc();
            q.color = color;
            q.matrix = (Mat4::from_translation(Vec3::new(x + dx, 0.07 + dy, 0.))
                * Mat4::from_scale(Vec3::new(d * 9. / 16., d, 1.)))
            .to_cols_array();
            self.draw(
                f,
                &overlay,
                &self.white,
                &q,
                0,
                (i == 0).then_some(Color::TRANSPARENT),
            )?;
        }
        let mut state = Effect::new(&overlay, 0, 0);
        state.parameters[0] = [0.91, 1., 26., 0.];
        state.forward = Mat4::from_translation(Vec3::new(0.43, 0., 0.)).to_cols_array();
        let blurred = self.pass(f, EXPOSE, &state, &overlay, Inputs::default())?;
        self.draw(f, &day, &blurred, &art::Quad::full(), 0, None)?;
        Ok(day)
    }
}
