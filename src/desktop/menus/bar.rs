// SPDX-License-Identifier: MPL-2.0
//! Top-level menu identity, geometry and keyboard traversal. Every surface
//! uses this order, including the command finder and the shortcut sheet.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(in crate::desktop) enum Heading {
    File,
    Edit,
    Add,
    Timeline,
    View,
    Help,
}

impl Heading {
    pub(super) const ALL: &'static [Self] = &[
        Self::File,
        Self::Edit,
        Self::Add,
        Self::Timeline,
        Self::View,
        Self::Help,
    ];

    fn spec(self) -> (&'static str, f32) {
        match self {
            Self::File => ("File", 43.),
            Self::Edit => ("Edit", 50.),
            Self::Add => ("Add", 45.),
            Self::Timeline => ("Timeline", 78.),
            Self::View => ("View", 55.),
            Self::Help => ("Help", 51.),
        }
    }
    pub(super) fn title(self) -> &'static str {
        self.spec().0
    }

    fn available(self, open: bool, overview: bool) -> bool {
        match self {
            Self::File | Self::View | Self::Help => true,
            Self::Edit | Self::Add => open,
            Self::Timeline => open && !overview,
        }
    }

    pub(super) fn neighbor(self, left: bool, open: bool, overview: bool) -> Option<Self> {
        let count = Self::ALL.len();
        let index = Self::ALL.iter().position(|&v| v == self)?;
        let step = if left { count - 1 } else { 1 };
        (1..=count)
            .map(|offset| Self::ALL[(index + step * offset) % count])
            .find(|h| h.available(open, overview))
    }

    pub(super) fn x(self, bounds: Rect) -> f32 {
        heading_x(bounds, Some(self))
    }
}

fn heading_x(bounds: Rect, until: Option<Heading>) -> f32 {
    let widths: f32 = Heading::ALL
        .iter()
        .take_while(|&&h| Some(h) != until)
        .map(|h| h.spec().1 + 1.)
        .sum();
    bounds.left() + wordmark(bounds.width()) + 40. + widths
}

/// Right-align the actions as one group. Both buttons share a baseline and
/// a hit height in every connection state, including the compact icon.
#[derive(Clone, Copy)]
struct HeaderActions {
    export: Rect,
    mcp: Option<Rect>,
    divider: f32,
    search: Rect,
}
impl HeaderActions {
    const GAP: f32 = 10.;
    fn new(bounds: Rect, show_mcp: bool, label_width: f32) -> Self {
        let height = 34.;
        let edge = bounds.right() - 16.;
        let y = bounds.center().y - height * 0.5;
        let export = rect(edge - 130., y, 130., height);
        // Reserve the widest state even when connected so the search field
        // stays put. Rounded glyphs can require an extra pixel at small zoom.
        let width = if bounds.width() < 1070. {
            height
        } else {
            110f32.max(label_width.ceil() + 29.)
        };
        let mcp = show_mcp.then(|| rect(export.left() - Self::GAP - width, y, width, height));
        let divider = mcp.unwrap_or(export).left() - Self::GAP;
        let search = rect(divider - 41., y + 1., 34., height - 2.);
        Self {
            export,
            mcp,
            divider,
            search,
        }
    }
}
fn wordmark(w: f32) -> f32 {
    if w < 1360. { 105. } else { 119. }
}

impl App {
    pub(super) fn open_top(&mut self, heading: Heading, x: f32, y: f32) {
        if !heading.available(self.e.is_open(), self.at_overview()) {
            return;
        }
        let rows = if heading == Heading::Add {
            self.add_heading()
        } else {
            self.list(heading)
        };
        self.show_menu(heading.title(), pos2(x, y), rows);
        if let Some(m) = &mut self.menu {
            m.heading = Some(heading)
        }
    }

    fn project_menu(&mut self, button: &egui::Response) {
        let doc = &self.e.project;
        let format = format!(
            "{} × {}  ·  {} fps",
            doc.width,
            doc.height,
            dialogs::display_rate(doc.rate)
        );
        let mut rows = self.project_entries();
        if let Some(settings) = rows.iter_mut().find(|row| row.action == Action::Settings) {
            settings.detail = format;
        }
        let x = button.rect.center().x - Presentation::Popup.width() * 0.5;
        self.show_menu("Project", pos2(x, button.rect.bottom() + 3.), rows);
        if let Some(menu) = &mut self.menu {
            menu.opener = Some(button.id);
        }
    }

    pub(in crate::desktop) fn top(&mut self, ui: &mut Ui, r: Rect) {
        let p = ui.painter();
        let c = self.kit.colors;
        let actions = HeaderActions::new(r, self.e.mcp_visible, measure(p, "Connect MCP", 12.));
        fill(p, r, c.bar);
        let w = wordmark(r.width());
        self.kit.toolbar_logo(p, area(r, 16., 12., w, 28.));
        let y = r.top() + 10.;
        let divider = |x: f32, h: f32| {
            fill(
                p,
                rect(x, (r.center().y - h / 2.).round_ties_even(), 1., h),
                c.line,
            )
        };
        divider(r.left() + w + 32., 23.);
        let project_open = self.e.is_open();
        let overview = self.at_overview();
        for &heading in Heading::ALL {
            let (title, width) = heading.spec();
            let x = heading.x(r);
            let cell = rect(x, y, width, 32.);
            let open = self.menu.as_ref().and_then(|m| m.root().heading);
            let enabled = heading.available(project_open, overview);
            let response = self.kit.button(
                ui,
                cell,
                Button::new(heading, title)
                    .menu(open == Some(heading))
                    .enabled(enabled),
            );
            if !enabled {
                continue;
            }
            if response.clicked()
                || (response.hovered()
                    && open.is_some()
                    && open != Some(heading)
                    && ui.input(|v| !v.pointer.any_down() && v.pointer.delta().length_sq() > 0.))
            {
                self.open_top(heading, x, r.top() + 46.);
            }
            // A heading reached with the keyboard must also toggle by click.
            if let Some(menu) = &mut self.menu
                && menu.heading == Some(heading)
            {
                menu.opener = Some(response.id);
            }
        }
        let mut x = heading_x(r, None) + 9.;
        divider(x, 18.);
        x += 10.;
        for (icon, tip, act, ok) in [
            (
                Icon::Undo,
                keyboard::tip(&Action::Undo),
                Action::Undo,
                self.e.can_undo(),
            ),
            (
                Icon::Redo,
                keyboard::tip(&Action::Redo),
                Action::Redo,
                self.e.can_redo(),
            ),
        ] {
            if self
                .kit
                .button(
                    ui,
                    rect(x, y, 33., 32.),
                    Button::icon_only(("history", std::mem::discriminant(&act)), icon, tip).enabled(ok),
                )
                .clicked()
            {
                self.action(act)
            }
            x += 34.;
        }
        // Unity reserves an 89 px history group from the end of the menus
        // plus an 8 px separator. Snap its icons and title independently.
        x = heading_x(r, None) + 8. + 89.;
        let mut xp = actions.search.left() - 5.;
        let count = self.watcher.count();
        if count > 0 && self.e.is_open() && xp - x >= 74. {
            let title = format!("Media issues  {count}");
            let normal = measure(p, &title, 12.) + 42.;
            let label = if xp - x >= normal + 96. {
                title
            } else if xp - x > 117. {
                count.to_string()
            } else {
                String::new()
            };
            let width = if label.is_empty() {
                34.
            } else {
                measure(p, &label, 12.) + 42.
            };
            let hint = format!("Review {count} missing or changed media files");
            let button = Button::new("media-issues", &label)
                .compact()
                .warning()
                .icon(Icon::Warn)
                .hint(&hint);
            if self
                .kit
                .button(ui, rect(xp - width, y, width, 32.), button)
                .clicked()
            {
                self.action(Action::RelinkMissing);
            }
            xp -= width + 6.;
        }
        #[cfg(windows)]
        self.update_badge(ui, x, &mut xp, y);
        let project = self.e.is_open();
        if project {
            let width = (xp - x)
                .min(measure(p, &self.e.project.title, 14.) + 84.)
                .max(34.);
            let at = (r.center().x - width * 0.5).max(x).min((xp - width).max(x));
            let hit = rect(at, y - 1., width - 34., 34.);
            let dirty = self.e.dirty();
            if hit.width() >= 30. {
                let hint = format!(
                    "Project menu  ·  {}  ·  Revision {}  ·  {}",
                    self.e.project.title,
                    self.e.revision,
                    if dirty { "Unsaved changes" } else { "Saved" }
                );
                let response = self.kit.menu_trigger(
                    ui,
                    hit,
                    Button::new("project menu", &self.e.project.title)
                        .text_size(14.)
                        .hint(&hint),
                    self.menu.as_ref().and_then(|m| m.root().opener),
                );
                if dirty {
                    p.circle_filled(pos2(at + 6., y + 16.), 3., c.amber);
                }
                if response.clicked() {
                    self.project_menu(&response);
                }
            }
            if self
                .kit
                .button(
                    ui,
                    rect(hit.right(), y, 34., 32.),
                    Button::icon_only("save", Icon::Save, keyboard::tip(&Action::Save)),
                )
                .clicked()
            {
                self.action(Action::Save)
            }
        }
        if self
            .kit
            .button(
                ui,
                actions.search,
                Button::icon_only("find-command", Icon::Search, keyboard::tip(&Action::Commands)),
            )
            .clicked()
        {
            self.action(Action::Commands)
        }
        divider(actions.divider, 18.);
        if let Some(link) = actions.mcp {
            let waiting = self.e.proposal.is_some();
            let state = if link.width() <= 34. {
                ""
            } else if waiting {
                "Review"
            } else if self.connection.connected {
                "MCP live"
            } else if self.connection.link.is_some() {
                "MCP ready"
            } else {
                "Connect MCP"
            };
            if self
                .kit
                .button(
                    ui,
                    link,
                    Button::new("mcp", state)
                        .icon(Icon::Mcp)
                        .hint(if waiting {
                            "Review the proposed edit"
                        } else {
                            "MCP settings"
                        })
                        .flat()
                        .status(waiting || self.connection.link.is_some())
                        .enabled(project)
                        .compact(),
                )
                .clicked()
            {
                self.action(if waiting {
                    Action::ReviewProposal
                } else {
                    Action::Connect
                })
            }
        }
        let progress = self.job.status();
        let busy = progress.running;
        let caption = if busy {
            format!(
                "Rendering {:.0}%",
                100. * progress.done as f64 / progress.total.max(1) as f64
            )
        } else {
            "Export video".into()
        };
        let enabled =
            busy || (project && !self.at_overview() && self.e.project.sources.iter().any(|s| !s.is_set));
        if self
            .kit
            .button(
                ui,
                actions.export,
                Button::new("export", &caption)
                    .icon(if busy { Icon::Stop } else { Icon::Export })
                    .hint(if busy {
                        "Cancel export"
                    } else {
                        keyboard::tip(&Action::Export)
                    })
                    .primary()
                    .enabled(enabled)
                    .offset(if busy { Vec2::ZERO } else { Vec2::X }),
            )
            .clicked()
        {
            if busy {
                self.job.cancel()
            } else {
                self.action(Action::Export)
            }
        }
    }
}
#[cfg(test)]
mod alignment {
    use super::*;
    #[test]
    fn header_actions_use_one_gap_and_equal_height() {
        for width in [860., 1024., 1248., 1280., 1500., 1536., 1920., 2560.] {
            let r = rect(32., 16., width, 52.);
            let a = HeaderActions::new(r, true, 83.);
            let b = HeaderActions::new(r, false, 83.);
            assert_eq!(a.export, b.export);
            assert_eq!(a.export.left() - b.divider, 10.);
            assert!(a.mcp.is_some_and(|btn| {
                btn.y_range() == a.export.y_range()
                    && a.export.left() - btn.right() == 10.
                    && btn.left() - a.divider == 10.
                    && a.search.right() < a.divider
                    && btn.center().y == r.center().y
            }));
        }
    }

    #[test]
    fn navigation_skips_unavailable_headings_in_both_directions() {
        use Heading::*;
        assert_eq!(File.neighbor(false, false, false), Some(View));
        assert_eq!(View.neighbor(true, false, false), Some(File));
        assert_eq!(File.neighbor(true, true, false), Some(Help));
        assert_eq!(Help.neighbor(false, true, false), Some(File));
        assert_eq!(Add.neighbor(false, true, true), Some(View));
        assert_eq!(View.neighbor(true, true, false), Some(Timeline));
    }
}
