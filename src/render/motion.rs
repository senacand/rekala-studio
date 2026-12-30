// SPDX-License-Identifier: MPL-2.0
//! Integrate a bounded shutter at the requested time. The reference is
//! another evaluation of this snapshot, never the last frame on screen.
use super::*;
use crate::animation::Rate;
use fx::{Effect, Inputs};
use glam::{Mat4, Vec3};

mod clock;
mod estimation;

pub(super) const ID: &str = "motionBlur";
const FLOW: &str = "MotionField";
const FILTER: &str = "MotionFilter";
const SPREAD: &str = "MotionSpread";
const REGULARIZE: &str = "MotionRegularize";
const CUT: &str = "MotionContinuity";
const EXPOSE: &str = "MotionExposure";

// Binding numbers follow fx::Inputs. The unsigned display format would
// clamp negative vectors or lose small subpixel movement at high resolution.
pub(super) fn pass(name: &str) -> Option<(&'static str, u32, PassType<'static>)> {
    let basic = 0b1111; // parameters, image, sampler, other image
    let extra = basic | (1 << 5);
    Some(match name {
        FLOW => (include_str!("motion_flow.wgsl"), extra, PassType::Field),
        FILTER => (include_str!("motion/filter.wgsl"), 0b11, PassType::Field),
        SPREAD => (include_str!("motion/spread.wgsl"), 0b11, PassType::Field),
        REGULARIZE => (include_str!("motion/regularize.wgsl"), 0b11, PassType::Field),
        CUT => (include_str!("motion/continuity.wgsl"), extra, PassType::Canvas),
        EXPOSE => (
            include_str!("motion_expose.wgsl"),
            extra | (1 << 6) | (1 << 7),
            PassType::Canvas,
        ),
        _ => return None,
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    Both,
    Backward,
    Forward,
}

impl Direction {
    fn at(effect: &Layer, tick: i32) -> Self {
        // Projects without a direction used a trailing exposure.
        match effect.f("direction", tick, 1.).round() as i32 {
            0 => Self::Both,
            2 => Self::Forward,
            _ => Self::Backward,
        }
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
        let blend = effect.f("strength", v.tick, 1.).clamp(0., 1.);
        let angle = effect.f("shutter", v.tick, 180.).clamp(0., 360.);
        if blend == 0. || angle == 0. {
            return Ok(None);
        }
        let row = v
            .source
            .layer(v.source.effect_owner(effect, v.tick))
            .context("Motion blur needs a visible layer, camera or Scene Output")?;
        let direction = Direction::at(effect, v.tick);
        let Some(reference) = clock::reference(v, row, effect, direction == Direction::Forward) else {
            return Ok(None);
        };
        let other = View {
            tick: reference.tick,
            ..*v
        };
        let ticks = 60. / Rate::from_code(v.project.rate)?.fps() as f32;
        let exposure = ticks * angle / (360. * reference.elapsed);
        let samples = effect.f("samples", v.tick, 16.).round().clamp(2., 32.);
        let mut state = Effect::new(source, v.tick, 0);
        state.parameters[0] = [blend, exposure, samples, 0.];
        state.parameters[2][0] = if direction == Direction::Both { -0.5 } else { 0. };

        let mut inputs = Inputs::default();
        let estimate;
        let measured;
        if let Some(now) = quad.filter(|q| {
            q.pose.is_none()
                && !row.world()
                && matches!(row.kind.as_str(), "solid" | "ellipse" | "ring" | "image" | "text")
        }) {
            // A flat layer has known geometry. For a centered shutter use
            // both sides of the key, including a stop or change of direction.
            let current = Mat4::from_cols_array(&now.matrix);
            let previous = self.shutter_map(f, &other, row, current)?;
            let mut next = Mat4::IDENTITY;
            if direction == Direction::Both {
                if let Some(after) = clock::reference(v, row, effect, true) {
                    next = self.shutter_map(
                        f,
                        &View {
                            tick: after.tick,
                            ..*v
                        },
                        row,
                        current,
                    )?;
                }
                state.parameters[2][1] = 1.;
            }
            if previous == Mat4::IDENTITY && next == Mat4::IDENTITY {
                return Ok(None);
            }
            state.forward = previous.to_cols_array();
            state.inverse = next.to_cols_array();
        } else {
            let dims = [source.width(), source.height()];
            measured = self.motion_reference(f, &other, row, effect, dims)?;
            state.parameters[0][3] = 1.;
            estimate = self.estimate(f, source, &measured, state)?;
            inputs.other = Some(&estimate.field);
            inputs.moment = Some(&estimate.signed);
            inputs.subject = Some(&estimate.continuity);
            inputs.camera = Some(&measured);
        }
        self.pass(f, EXPOSE, &state, source, inputs).map(Some)
    }

    fn shutter_map(&mut self, f: &mut Frame, view: &View<'_>, row: &Layer, current: Mat4) -> Result<Mat4> {
        let (_, q) = self.content(f, view, row)?;
        let other = Mat4::from_cols_array(&q.matrix);
        if current == other || other.determinant().abs() < 1e-9 {
            return Ok(Mat4::IDENTITY);
        }
        let map = current * other.inverse();
        Ok(if map.is_finite() { map } else { Mat4::IDENTITY })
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
