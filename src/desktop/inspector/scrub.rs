// SPDX-License-Identifier: MPL-2.0
//! One number drag spans many pointer samples. Modifier changes only affect
//! subsequent travel. Ignore the artificial delta from a cursor warp.
use super::*;

pub(super) struct Scrub {
    pub id: String,
    origin: Pos2,
    last: f32,
    distance: f64,
    landing: Option<f32>,
    warped: bool,
}
impl Scrub {
    pub fn begin(id: String, origin: Pos2) -> Self {
        Self {
            id,
            origin,
            last: origin.x,
            distance: 0.,
            landing: None,
            warped: false,
        }
    }
    fn sample(&mut self, x: f32, gain: f64) -> f64 {
        if let Some(dest) = self.landing {
            // The OS can deliver one more event at the old edge before moving the pointer.
            if (x - dest).abs() < (x - self.last).abs() {
                self.last = dest;
                self.landing = None;
            } else if (x - self.last).abs() < 5. {
                return self.distance;
            } else {
                self.landing = None;
            } // A backend without cursor warping still permits a reverse drag.
        }
        self.distance += f64::from(x - self.last) * gain;
        self.last = x;
        self.distance
    }
    pub fn update(&mut self, ui: &Ui, point: Pos2, wrap: bool) -> f64 {
        let (held, focused, mods) = ui.input(|i| (i.pointer.primary_down(), i.focused, i.modifiers));
        let amount = self.sample(
            point.x,
            if mods.shift {
                0.1
            } else if mods.alt {
                0.25
            } else {
                1.
            },
        );
        let area = ui.ctx().content_rect();
        if wrap
            && held
            && focused
            && self.landing.is_none()
            && area.width() > 80.
            && area.height() > 12.
            && (point.x <= area.left() + 3. || point.x >= area.right() - 3.)
        {
            let x = if point.x <= area.left() + 3. {
                area.right() - 12.
            } else {
                area.left() + 12.
            };
            let destination = pos2(x, point.y.clamp(area.top() + 3., area.bottom() - 3.));
            self.landing = Some(x);
            self.warped = true;
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::CursorPosition(destination));
        }
        amount
    }
}
impl Fields {
    pub(in crate::desktop) fn scrubbing(&self) -> bool {
        self.scrub.is_some()
    }
    pub(in crate::desktop) fn stop_scrub(&mut self, ctx: &egui::Context) {
        if let Some(s) = self.scrub.take()
            && s.warped
            && ctx.input(|i| i.focused)
            && ctx.content_rect().contains(s.origin)
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CursorPosition(s.origin));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transit_and_modifier_changes_do_not_jump() {
        let mut drag = Scrub::begin("x".into(), pos2(1820., 12.));
        assert_eq!(drag.sample(1918., 1.), 98.);
        drag.landing = Some(12.);
        assert_eq!(drag.sample(1919., 1.), 98.);
        assert_eq!(drag.sample(16., 1.), 102.);
        assert_eq!(drag.sample(20., 0.25), 103.);
        assert_eq!(drag.sample(12., 4.), 71.);
        drag.landing = Some(1908.);
        assert_eq!(drag.sample(1905., 1.), 68.);
    }
}
