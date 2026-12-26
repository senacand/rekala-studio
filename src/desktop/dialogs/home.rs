// SPDX-License-Identifier: MPL-2.0
//! Empty workspace and recent-project actions.
use super::*;
impl App {
    pub(in crate::desktop) fn home(&mut self, ui: &mut Ui, layout: Layout) {
        let c = self.kit.colors;
        let painter = ui.painter().clone();
        let p = &painter;
        if layout.right.width() > 0. {
            let panel = layout.right;
            fill(p, panel, c.panel);
            fill(p, area(panel, 0., 0., panel.width(), 42.), c.bar);
            vline(p, panel, panel.left() + 0.5, c.line);
            hline(p, panel, panel.top() + 41., c.line);
            label(p, area(panel, 16., 8., 160., 26.), "Project", 16., c.ink);
            label(
                p,
                area(panel, 16., 55., panel.width() - 32., 26.),
                "No project open",
                14.,
                c.secondary,
            );
        }
        if layout.bottom.height() > 0. {
            let timeline = layout.bottom;
            fill(p, timeline, c.panel);
            fill(p, area(timeline, 0., 0., timeline.width(), 48.), c.bar);
            hline(p, timeline, timeline.top(), c.line);
            label(p, area(timeline, 16., 10., 156., 28.), "Timeline", 15., c.ink);
            center(
                p,
                timeline.translate(vec2(0., 24.)),
                "No project open",
                14.,
                c.secondary,
            );
        }
        let viewer = layout.viewer;
        let bar = area(viewer, 0., 0., viewer.width(), 42.);
        fill(p, bar, c.bar);
        hline(p, bar, bar.bottom() - 1., c.line);
        label(p, area(bar, 17., 8., 240., 26.), "Start", 14., c.secondary);
        let strip = area(viewer, 0., viewer.height() - 24., viewer.width(), 24.);
        fill(p, strip, c.bar);
        label(
            p,
            area(strip, 9., 0., viewer.width() - 18., 24.),
            &format!("{}   Open a project", keyboard::key(&Action::Open)),
            12.,
            c.secondary,
        );
        if matches!(self.dialogs.last(), Some(Dialog::New(_) | Dialog::ChooseFile(_))) {
            return;
        }
        let ctr = viewer.center() + vec2(0., 9.);
        picture(
            p,
            Rect::from_center_size(ctr - vec2(0., 60.), Vec2::splat(64.)),
            self.kit.mark.id(),
        );
        center(
            p,
            Rect::from_center_size(ctr + vec2(0., 4.), vec2(viewer.width() - 18., 32.)),
            "Welcome to Rekala Studio",
            23.,
            c.ink,
        );
        let b = rect(ctr.x - 166., ctr.y + 38., 161., 37.);
        if self
            .kit
            .button(
                ui,
                b,
                Button::new("new", "New project")
                    .icon(Icon::NewFile)
                    .hint(keyboard::key(&Action::New))
                    .primary()
                    .large(),
            )
            .clicked()
        {
            self.action(Action::New)
        }
        if self
            .kit
            .button(
                ui,
                b.translate(vec2(171., 0.)),
                Button::new("open", "Open project")
                    .icon(Icon::Open)
                    .hint(keyboard::key(&Action::Open))
                    .large(),
            )
            .clicked()
        {
            self.action(Action::Open)
        }
        if let Some(file) = self.prefs.recent.iter().find(|path| path.is_file()) {
            let row = rect(ctr.x - 201., b.top() + 46., 402., 32.);
            let response = click(ui, row, "recent project").on_hover_text(pretty_path(file));
            if response.hovered() {
                fill(p, row, c.bar)
            }
            let name = file
                .parent()
                .and_then(|p| p.file_name())
                .and_then(|s| s.to_str())
                .unwrap_or("Project");
            center(
                p,
                row,
                &ellipsis(p, &format!("Recent    ·    {name}"), 13., 395.),
                13.,
                c.teal,
            );
            if response.clicked() {
                self.action(Action::OpenPath(file.clone()))
            }
        }
    }
}
