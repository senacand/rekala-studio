// SPDX-License-Identifier: MPL-2.0
//! Before the first cut the viewer and timeline are both drop targets.
//! Keep the starter frame out of the library until it has authored content.
use super::*;
use library::DropItem;

fn over_timeline(ui: &Ui, layout: Layout) -> bool {
    ui.input(|i| {
        i.pointer
            .hover_pos()
            .or_else(|| i.pointer.latest_pos())
            .is_some_and(|pt| layout.viewer.contains(pt) || layout.bottom.contains(pt))
    })
}
impl App {
    pub(super) fn at_overview(&self) -> bool {
        rekala_studio::documents::pristine(&self.e.project)
            && self.e.focus.selected.is_empty()
            && self.e.focus.parents.is_empty()
            && !self.e.has_review_pins()
            && self
                .e
                .active()
                .is_some_and(|sc| sc.meta.get("beats").is_none() && sc.meta.get("beatGrid").is_none())
    }
    pub(super) fn drop_import(&mut self, ui: &Ui, layout: Layout, paths: Vec<PathBuf>) {
        let place = self.at_overview() && over_timeline(ui, layout);
        let old = self.connection.session.imports.ticket.clone();
        self.action(Action::ImportPath(paths));
        let import = &self.connection.session.imports;
        if place && import.active() && import.ticket != old {
            self.browser.first_drop = Some((import.ticket.clone(), self.e.focus.source.clone()));
        }
    }
    pub(super) fn overview(&mut self, ui: &mut Ui, layout: Layout) {
        let colors = self.kit.colors;
        let viewer = layout.viewer;
        let p = &ui.painter().with_clip_rect(viewer);
        let head = area(viewer, 0., 0., viewer.width(), 42.);
        fill(p, viewer, colors.base);
        fill(p, head, colors.bar);
        hline(p, head, head.bottom() - 1., colors.line);
        label(
            p,
            area(head, 17., 8., 176., 26.),
            "Project overview",
            14.,
            colors.secondary,
        );
        let doc = &self.e.project;
        let size = [doc.width, doc.height];
        let info = format!(
            "{} {}    /    {} fps",
            sheet::ratio(size),
            dialogs::format::name(size),
            display_rate(doc.rate)
        );
        if measure(p, &info, 13.) + 170. < viewer.width() {
            right(p, head.shrink2(vec2(16., 0.)), &info, 13., colors.secondary);
        }
        let foot = area(viewer, 0., viewer.height() - 24., viewer.width(), 24.);
        fill(p, foot, colors.bar);
        hline(p, foot, foot.top(), colors.line);
        self.volume_strip(ui, foot.translate(vec2(140., 0.)));
        let zone = Rect::from_min_max(head.left_bottom(), foot.right_top());
        let mid = zone.center() - vec2(0., 1.);
        let hovering = self.dialogs.is_empty() && self.menu.is_none() && over_timeline(ui, layout);
        let payload = egui::DragAndDrop::payload::<DropItem>(ui.ctx()).is_some();
        let highlight = hovering && (payload || ui.input(|i| !i.raw.hovered_files.is_empty()));
        if highlight {
            fill(p, zone, colors.active);
        }
        let compact = zone.height() < 222.;
        if !compact {
            picture(
                p,
                Rect::from_center_size(mid - vec2(0., 74.), Vec2::splat(64.)),
                self.kit.mark.id(),
            );
        }
        let caption = |y, txt: &str, sz, ink| {
            center(
                p,
                Rect::from_center_size(mid + vec2(0., y), vec2(viewer.width() - 20., 32.)),
                txt,
                sz,
                ink,
            )
        };
        caption(
            if compact { -40. } else { -10. },
            "Start your timeline",
            23.,
            colors.ink,
        );
        caption(
            if compact { -4. } else { 26. },
            "Create a scene or drag a video here to start cutting.",
            14.,
            colors.secondary,
        );
        let w = 161f32.min((viewer.width() - 30.) / 2.);
        let b = rect(mid.x - w - 5., mid.y + if compact { 26. } else { 60. }, w, 37.);
        if self
            .kit
            .button(
                ui,
                b,
                Button::new("new-scene", "New scene")
                    .icon(Icon::NewScene)
                    .hint("Create a blank scene")
                    .primary()
                    .large(),
            )
            .clicked()
        {
            self.action(Action::NewSource(false))
        }
        if self
            .kit
            .button(
                ui,
                b.translate(vec2(w + 10., 0.)),
                Button::new("import-media", "Import media")
                    .icon(Icon::Import)
                    .hint("Import media into this project")
                    .large(),
            )
            .clicked()
        {
            self.action(Action::Import)
        }
        let timeline = layout.bottom;
        if timeline.height() > 0. {
            let p = ui.painter();
            fill(p, timeline, if highlight { colors.active } else { colors.panel });
            fill(p, area(timeline, 0., 0., timeline.width(), 48.), colors.bar);
            hline(p, timeline, timeline.top(), colors.line);
            label(
                p,
                area(timeline, 16., 10., 156., 28.),
                "Timeline",
                15.,
                colors.ink,
            );
            center(
                p,
                timeline.translate(vec2(0., 24.)),
                "Drop a video, image or soundtrack here",
                14.,
                if highlight { colors.teal } else { colors.secondary },
            );
        }
        if hovering && payload && ui.input(|i| i.pointer.any_released()) {
            self.accept_drop(ui.ctx(), None, Some(0));
        }
    }
}
