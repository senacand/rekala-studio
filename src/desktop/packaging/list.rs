// SPDX-License-Identifier: MPL-2.0
//! Search and selection state for the package sheet. Rebuild indices only
//! when the inventory or filter changes. The dependency worker separately
//! updates the status of each visible row.
use super::*;

const CATEGORIES: [(&str, &str); 3] = [
    ("Scenes", "No scenes here"),
    ("Sets", "No Sets here"),
    ("Assets", "No assets here"),
];

#[derive(Default)]
pub(super) struct List {
    search: String,
    tab: usize,
    cursor: usize,
    shown: Vec<usize>,
    counts: [usize; CATEGORIES.len()],
    first: bool,
}

impl List {
    pub(super) fn new() -> Self {
        Self {
            first: true,
            ..Default::default()
        }
    }

    pub(super) fn load(&mut self, items: &[Item], chosen: &BTreeSet<String>) {
        self.counts = [0; CATEGORIES.len()];
        for item in items {
            self.counts[item.page()] += 1;
        }
        self.tab = items
            .iter()
            .find(|v| chosen.contains(&v.id))
            .map_or(0, Item::page);
        self.filter(items);
        self.cursor = self
            .shown
            .iter()
            .position(|&idx| chosen.contains(&items[idx].id))
            .unwrap_or(0);
    }

    fn filter(&mut self, items: &[Item]) {
        let query = self.search.to_lowercase();
        self.cursor = 0;
        self.shown = items
            .iter()
            .enumerate()
            .filter(|(_, item)| {
                item.page() == self.tab
                    && (query.is_empty()
                        || item.name.to_lowercase().contains(&query)
                        || item.kind.to_lowercase().contains(&query))
            })
            .map(|(idx, _)| idx)
            .collect();
    }

    fn controls(&mut self, ui: &mut Ui, form: &sheet::Form<'_>, items: &[Item]) -> bool {
        let search = form.at(0., 96., 668., 32.);

        let old = self.search.clone();
        form.kit.input(
            ui,
            search,
            &mut self.search,
            TextField::search("package query", "Search by name", SearchLayout::Form)
                .focus(std::mem::take(&mut self.first)),
        );

        let mut refresh = self.search != old;
        for (tab, (name, _)) in CATEGORIES.into_iter().enumerate() {
            if form
                .kit
                .button(
                    ui,
                    form.at(tab as f32 * 134., 139., 131., 31.),
                    Button::new(("category", tab), &format!("{name}  {}", self.counts[tab]))
                        .tab(self.tab == tab),
                )
                .clicked()
            {
                self.tab = tab;
                refresh = true;
            }
        }

        if refresh {
            self.filter(items)
        }
        refresh
    }

    fn bulk(&self, ui: &Ui, form: &sheet::Form<'_>, items: &[Item], chosen: &mut BTreeSet<String>) -> bool {
        let shown = &self.shown;
        let contains_all = !shown.is_empty() && shown.iter().all(|&i| chosen.contains(&items[i].id));

        if form
            .kit
            .button(
                ui,
                form.at(558., 139., 110., 31.),
                Button::new(
                    "select-all",
                    if contains_all { "Clear tab" } else { "Select all" },
                )
                .hint("Apply to the visible results")
                .enabled(!shown.is_empty()),
            )
            .clicked()
        {
            for &i in shown {
                let id = &items[i].id;
                if contains_all {
                    chosen.remove(id);
                } else {
                    chosen.insert(id.clone());
                }
            }
            true
        } else {
            false
        }
    }

    fn keys(&mut self, ui: &Ui, opening: bool, reveal: &mut bool) -> Option<(usize, bool)> {
        if opening || self.shown.is_empty() {
            return None;
        }
        let (forward, back, enter, shift) = ui.input(|i| {
            (
                i.key_pressed(egui::Key::ArrowDown),
                i.key_pressed(egui::Key::ArrowUp),
                i.key_pressed(egui::Key::Enter),
                i.modifiers.shift,
            )
        });
        self.cursor = self
            .cursor
            .saturating_add(usize::from(forward))
            .saturating_sub(usize::from(back))
            .min(self.shown.len() - 1);
        *reveal |= back || forward;

        enter.then_some((self.cursor, shift))
    }
}

impl Sheet {
    pub(super) fn picker(&mut self, ui: &mut Ui, form: &sheet::Form<'_>) -> (bool, Option<String>) {
        // Enter and arrow events from the menu that opened the sheet still
        // exist for this frame. Ignore them until the next input sample.
        let opening = self.list.first;
        let mut reveal = self.list.controls(ui, form, &self.items);
        let mut changed = self.list.bulk(ui, form, &self.items, &mut self.chosen);
        let mut toggle = self.list.keys(ui, opening, &mut reveal);
        let mut dependency = None;
        let list = form.at(0., 179., 668., form.r.height() - 324.);
        fill(&form.p, list, form.c.field);
        if self.list.shown.is_empty() {
            let title = if self.pending.is_some() {
                "Checking dependencies…"
            } else if self.list.search.is_empty() {
                CATEGORIES[self.list.tab].1
            } else {
                "No matches"
            };
            center(&form.p, list, title, 14., form.c.secondary);
        } else {
            let mut rows = ui.new_child(egui::UiBuilder::new().max_rect(list));
            rows.set_clip_rect(list);
            rows.spacing_mut().item_spacing.y = 1.;
            let mut area_rows = mv_studio_ui::scroll_body(("package items", self.list.tab));
            if reveal {
                let y = (self.list.cursor as f32 * 34. - list.height() * 0.5).max(0.);
                area_rows = area_rows.vertical_scroll_offset(y);
            }
            area_rows.show_rows(&mut rows, 33., self.list.shown.len(), |ui, range| {
                ui.set_width(661.);
                for k in range {
                    let item = &self.items[self.list.shown[k]];
                    if let Some(only) = self.row(ui, form.kit, item, k, &mut dependency) {
                        toggle = Some((k, only));
                    }
                }
            });
        }

        if let Some((k, only)) = toggle {
            self.list.cursor = k;
            self.toggle(self.items[self.list.shown[k]].id.clone(), only);
            changed = true;
        }
        (changed, dependency)
    }

    fn row(
        &self,
        ui: &mut Ui,
        kit: &Kit,
        item: &Item,
        k: usize,
        dependency: &mut Option<String>,
    ) -> Option<bool> {
        let c = kit.colors;
        let active = self.chosen.contains(&item.id);
        let used = self.details.parents.get(&item.id);
        let required = used.is_some() && !active;
        let line = ui.allocate_exact_size(vec2(661., 33.), Sense::hover()).0;
        let hover = ui.rect_contains_pointer(line);
        let only =
            (hover || k == self.list.cursor) && !self.chosen.is_empty() && (!active || self.chosen.len() > 1);
        let tail = if only { 94. } else { 0. };
        if hover {
            fill(ui.painter(), line, c.hover);
        }
        if k == self.list.cursor {
            fill(ui.painter(), area(line, 0., 4., 2., 25.), c.teal);
        }
        let check = area(line, 13., 8., 16., 16.);
        border(ui.painter(), check, if active { c.teal } else { c.weak });
        if active || required {
            kit.icon(
                ui.painter(),
                check.center(),
                if required { Icon::Link } else { Icon::Check },
                16.,
                if required { c.secondary } else { c.teal },
            );
        }
        kit.icon(
            ui.painter(),
            pos2(line.left() + 49., line.center().y),
            item.icon(),
            16.,
            if active || required { c.teal } else { c.secondary },
        );
        label(
            ui.painter(),
            area(line, 66., 0., 381. - tail, 33.),
            &ellipsis(ui.painter(), &item.name, 14., 381. - tail),
            14.,
            c.ink,
        );
        let detail = if required {
            format!("Required  ·  {}", item.detail)
        } else {
            item.detail.clone()
        };
        right(
            ui.painter(),
            area(line, 460. - tail, 0., 190., 33.),
            &ellipsis(ui.painter(), &detail, 12., 190.),
            12.,
            if required { c.teal } else { c.secondary },
        );

        if required
            && hover
            && let Some(names) = used.filter(|v| !v.is_empty())
        {
            *dependency = Some(format!(
                "Used by {}",
                names
                    .iter()
                    .map(|&i| self.items[i].name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        let select = click(
            ui,
            area(line, 0., 0., 661. - tail, 33.),
            ("package row", &item.id),
        )
        .on_hover_cursor(CursorIcon::PointingHand);
        if select
            .on_hover_text(dependency.as_deref().unwrap_or(&item.name))
            .clicked()
        {
            return Some(false);
        }
        if only
            && kit
                .button(
                    ui,
                    area(line, 567., 3., 86., 27.),
                    Button::new(("only", &item.id), "Only this")
                        .hint("Include required items  ·  Shift + Enter")
                        .compact(),
                )
                .clicked()
        {
            return Some(true);
        }
        None
    }
}
