// SPDX-License-Identifier: MPL-2.0
//! Measured form layout shared by settings and delivery. The header and
//! footer stay aligned when the content changes or a submenu opens.
use super::*;

pub(super) const HEADER: f32 = 58.;
pub(super) const FOOTER: f32 = 69.;

pub struct Form<'a> {
    pub r: Rect,
    pub c: Palette,
    pub p: Painter,
    pub kit: &'a Kit,
}
impl<'a> Form<'a> {
    pub fn new(ui: &mut Ui, kit: &'a Kit, size: Vec2, title: &str, icon: Icon, close: &mut bool) -> Self {
        let r = ui.allocate_exact_size(size, Sense::hover()).0;
        let p = ui.painter().clone();
        let c = kit.colors;
        if !icon.is_empty() {
            kit.icon(&p, r.min + vec2(33., 30.), icon, 18., c.teal);
        }
        label(
            &p,
            area(
                r,
                if icon.is_empty() { metrics::FORM_INSET } else { 53. },
                16.,
                r.width() - 116.,
                26.,
            ),
            title,
            metrics::TITLE,
            c.ink,
        );
        if kit
            .button(
                ui,
                area(r, r.width() - 56., 13., 34., 32.),
                Button::icon_only("form-close", Icon::Close, "Close · Esc"),
            )
            .clicked()
        {
            *close = true
        }
        let form = Self { r, c, p, kit };
        form.rule(HEADER);
        form
    }
    pub fn at(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        area(self.r, x + metrics::FORM_INSET, y, w, h)
    }
    pub fn rule(&self, y: f32) {
        hline(
            &self.p,
            self.at(0., y, self.r.width() - 2. * metrics::FORM_INSET, 1.),
            self.r.top() + y,
            self.c.line,
        );
    }
    pub fn text(&self, x: f32, y: f32, w: f32, line: &str, size: f32, color: Color) {
        label(
            &self.p,
            self.at(x, y, w, 26.),
            &ellipsis(&self.p, line, size, w),
            size,
            color,
        );
    }
    pub fn tag(&self, y: f32, line: &str) {
        self.text(0., y, 120., line, 14., self.c.ink);
    }
    pub fn note(&self, ui: &Ui, r: Rect, txt: &str, col: Color) {
        label(&self.p, r, &ellipsis(&self.p, txt, 13., r.width()), 13., col);
        if measure(&self.p, txt, 13.) > r.width() {
            region(ui, r, ("show", txt), Sense::hover()).on_hover_text(txt);
        }
    }
    pub fn progress(&self, r: Rect, percent: i32) {
        fill(&self.p, r, self.c.field);
        fill(
            &self.p,
            area(
                r,
                0.,
                0.,
                r.width() * percent.clamp(0, 100) as f32 / 100.,
                r.height(),
            ),
            self.c.edge,
        );
    }
    pub fn footer(&self, ui: &Ui, note: &str, tone: Color, accept: &str, close: &mut bool) -> bool {
        self.finish(ui, note, tone, accept, true, close)
    }
    pub fn finish(
        &self,
        ui: &Ui,
        note: &str,
        tone: Color,
        accept: &str,
        enabled: bool,
        close: &mut bool,
    ) -> bool {
        let r = self.r;
        self.rule(r.height() - FOOTER);
        let text = self.at(0., r.height() - 59., r.width() - 308., 47.);
        label(
            &self.p,
            text,
            &ellipsis(&self.p, note, 12., text.width()),
            12.,
            tone,
        );
        if measure(&self.p, note, 12.) > text.width() {
            region(ui, text, "more info", Sense::hover()).on_hover_text(note);
        }
        if self
            .kit
            .button(
                ui,
                area(r, r.width() - 263., r.height() - 52., 93., 34.),
                Button::new("form-cancel", "Cancel").large(),
            )
            .clicked()
        {
            *close = true
        }
        self.kit
            .button(
                ui,
                area(r, r.width() - 162., r.height() - 52., 138., 34.),
                Button::new("form-submit", accept)
                    .primary()
                    .enabled(enabled)
                    .large(),
            )
            .clicked()
    }
}
