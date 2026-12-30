// SPDX-License-Identifier: MPL-2.0
//! A bounded pyramid searches for large movements at low resolution, then
//! refines each patch using progressively smaller texture details. No optical
//! flow or cut decision is read back by the CPU.
use super::*;

pub(super) struct Estimate {
    pub(super) field: Texture,
    pub(super) signed: Texture,
    pub(super) continuity: Texture,
}

struct Pair {
    image: Texture,
    reference: Texture,
}

impl Pair {
    fn width(&self) -> u32 {
        self.image.width().max(self.image.height())
    }
    fn smaller(&self, r: &Renderer, f: &mut Frame) -> Self {
        Self {
            image: r.half_image(f, &self.image),
            reference: r.half_image(f, &self.reference),
        }
    }
}

impl Renderer {
    pub(super) fn estimate(
        &mut self,
        f: &mut Frame,
        source: &Texture,
        other: &Texture,
        mut state: Effect,
    ) -> Result<Estimate> {
        ensure!(
            source.size() == other.size(),
            "Motion reference changed resolution"
        );
        let mut pair = Pair {
            image: source.clone(),
            reference: other.clone(),
        };
        // Cap the search work, not the resolution of the output image.
        while pair.width() > 1280 {
            pair = pair.smaller(self, f);
        }
        let mut levels = Vec::with_capacity(5);
        while pair.width() > 144 && pair.image.width().min(pair.image.height()) > 8 {
            let smaller = pair.smaller(self, f);
            levels.push(pair);
            pair = smaller;
        }
        levels.push(pair);
        let mut field = None;
        let mut continuity = None;
        for level in levels.into_iter().rev() {
            let size = [level.image.width(), level.image.height()];
            let grid = size.map(|d| d.div_ceil(3));
            let coarse = field.is_none();
            state.parameters[1] = [grid[0] as f32, grid[1] as f32, if coarse { 1. } else { 0. }, 0.];
            let vectors = self.pass(
                f,
                FLOW,
                &state,
                &level.image,
                Inputs {
                    size: Some(grid),
                    other: Some(&level.reference),
                    subject: field.as_ref(),
                    ..Default::default()
                },
            )?;
            if coarse {
                continuity = Some(self.pass(
                    f,
                    CUT,
                    &state,
                    &level.image,
                    Inputs {
                        size: Some([1, 1]),
                        other: Some(&level.reference),
                        subject: Some(&vectors),
                        ..Default::default()
                    },
                )?);
            }
            field = Some(self.pass(f, FILTER, &state, &vectors, Inputs::default())?);
        }
        let filtered = field.context("Missing motion field")?;
        let spread = self.pass(f, SPREAD, &state, &filtered, Inputs::default())?;
        let field = self.pass(f, REGULARIZE, &state, &spread, Inputs::default())?;
        Ok(Estimate {
            field,
            signed: spread,
            continuity: continuity.context("Missing shot confidence")?,
        })
    }
}
