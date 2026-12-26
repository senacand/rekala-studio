// SPDX-License-Identifier: MPL-2.0
//! One measured list for paint, keyboard paging, hover hit testing and scrolling.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct List {
    r: Rect,
    base: f32,
    height: f32,
    finder: bool,
    pub(super) slots: usize,
    pub(super) overflow: bool,
}
impl List {
    pub(super) fn new(r: Rect, finder: bool, cap: usize, count: usize) -> Self {
        let slots = if finder { cap } else { count.clamp(1, cap) };
        Self {
            r,
            base: if finder { 104. } else { FIRST_ROW },
            height: if finder { 42. } else { ROW },
            finder,
            slots,
            overflow: count > slots,
        }
    }
    fn row(self, index: usize, first: usize) -> Rect {
        let Self {
            r,
            base,
            height,
            finder,
            overflow,
            ..
        } = self;
        let width = r.width();
        let y = base + (index - first) as f32 * height;
        if finder {
            area(r, 12., y, width - 24., 40.)
        } else {
            area(r, 5., y, width - if overflow { 22. } else { 10. }, 28.)
        }
    }
}

impl Menu {
    pub(super) fn scroll(&mut self, ui: &mut Ui, kit: &Kit, list: List) {
        let List {
            r,
            base,
            height,
            slots,
            finder,
            ..
        } = list;
        let n = self.visible.len();
        let c = kit.colors;
        let p = ui.painter().clone();
        let width = r.width();
        let max = n - slots;
        let wheel = ui.input(|i| {
            if i.pointer.hover_pos().is_some_and(|pt| r.contains(pt)) {
                i.events
                    .iter()
                    .filter_map(|e| match e {
                        egui::Event::MouseWheel { delta, unit, .. } => {
                            Some(if matches!(unit, egui::MouseWheelUnit::Line) {
                                delta.y * 40.
                            } else {
                                delta.y
                            })
                        }
                        _ => None,
                    })
                    .sum::<f32>()
            } else {
                0.
            }
        });
        let shift = if wheel == 0. {
            0
        } else {
            -(wheel.signum() as isize) * ((wheel.abs() / 15.).ceil() as isize).clamp(1, 5)
        };
        self.first = self.first.saturating_add_signed(shift).min(max);
        let rail = area(r, width - 16., base, 13., slots as f32 * height);
        let thumb = (rail.height() * slots as f32 / n as f32)
            .max(22.)
            .min(rail.height());
        let scroll = region(ui, rail, "menu scroll", Sense::click_and_drag());
        if (scroll.dragged() || scroll.clicked())
            && let Some(pt) = scroll.interact_pointer_pos()
        {
            self.first = (((pt.y - rail.top() - thumb / 2.) / (rail.height() - thumb).max(1.)).clamp(0., 1.)
                * max as f32)
                .round() as usize;
        }
        let top = (rail.height() - thumb) * self.first as f32 / max as f32;
        fill(
            &p,
            area(
                rail,
                if finder { 8. } else { 5. },
                0.,
                if finder { 2. } else { 3. },
                rail.height(),
            ),
            c.line,
        );
        fill(
            &p,
            area(
                rail,
                if finder { 8. } else { 4. },
                top,
                if finder { 2. } else { 5. },
                thumb,
            ),
            if scroll.hovered() || scroll.dragged() {
                c.teal
            } else {
                c.weak
            },
        );
        if !finder {
            for (left, icon, delta) in [
                (63., Icon::Up, -(slots as isize)),
                (34., Icon::Down, slots as isize),
            ] {
                let next = self.first.saturating_add_signed(delta).min(max);
                if kit
                    .button(
                        ui,
                        area(r, width - left, r.height() - 30., 28., 28.),
                        Button::icon_only(
                            ("page", delta.is_positive()),
                            icon,
                            if delta > 0 { "Next page" } else { "Previous page" },
                        )
                        .enabled(next != self.first),
                    )
                    .clicked()
                {
                    self.first = next;
                }
            }
            right(
                &p,
                area(r, width - 157., r.height() - 29., 88., 26.),
                &format!("{}–{} / {n}", self.first + 1, (self.first + slots).min(n)),
                11.,
                c.secondary,
            );
        }
        self.selected = self.selected.clamp(self.first, self.first + slots - 1);
    }
    pub(super) fn point(&mut self, ui: &mut Ui, list: List, panel: Panel, skip: bool, result: &mut Choice) {
        let List {
            r,
            base,
            height,
            slots,
            finder,
            ..
        } = list;
        let found = &self.visible;
        let active = panel.active;
        let pointer = ui.input(|i| {
            if skip
                || i.pointer.any_down()
                || i.pointer.any_released()
                || i.events
                    .iter()
                    .any(|event| matches!(event, egui::Event::Key { pressed: true, .. }))
            {
                return None;
            }
            i.pointer
                .hover_pos()
                .map(|p| (p, i.pointer.delta().length_sq() > 0.))
        });
        if let Some((point, moved)) = pointer {
            let offset = (point.y - r.top() - base) / height;
            let row = (0.0..slots as f32)
                .contains(&offset)
                .then(|| self.first + offset as usize)
                .filter(|&i| {
                    let line = list.row(i, self.first);
                    let slot = Rect::from_min_size(line.min, vec2(line.width(), height));
                    found.get(i).is_some_and(|index| self.rows[*index].enabled)
                        && ui.rect_contains_pointer(slot)
                });
            let child = panel.child.map(|rect| (self.selected, rect));
            match self.hover.update(point, moved, row, child, Instant::now()) {
                cascade::Intent::Idle => {}
                cascade::Intent::Crossing(delay) => ui.ctx().request_repaint_after(delay),
                cascade::Intent::Select { row, elapsed } => {
                    self.selected = row;
                    if !active {
                        result.focus = true;
                    }
                    let item = &self.rows[found[row]];
                    if !finder && item.action.is_branch() {
                        let wait = self.hover_delay.saturating_sub(elapsed);
                        if wait.is_zero() {
                            result.action = Some(item.action.clone());
                        } else {
                            ui.ctx().request_repaint_after(wait);
                        }
                    }
                }
            }
        } else {
            self.hover = Default::default();
        }
    }
    pub(super) fn paint_rows(
        &mut self,
        ui: &mut Ui,
        kit: &Kit,
        list: List,
        accept_enter: bool,
        result: &mut Choice,
    ) {
        let List {
            r,
            base,
            slots,
            finder,
            ..
        } = list;
        let found = &self.visible;
        let c = kit.colors;
        let p = ui.painter().clone();
        let width = r.width();
        if found.is_empty() {
            label(
                &p,
                area(r, if finder { 24. } else { 14. }, base + 1., width - 48., 26.),
                if finder {
                    "No results. Try a shorter name."
                } else {
                    "No matching actions"
                },
                13.,
                c.secondary,
            );
        }
        for (i, &index) in found.iter().enumerate().skip(self.first).take(slots) {
            let item = &self.rows[index];

            let line = list.row(i, self.first);
            let y = line.top() - r.top();
            let response = region(
                ui,
                line,
                ("choice", index),
                if item.enabled {
                    Sense::click()
                } else {
                    Sense::hover()
                },
            );
            let branch = item.action.is_branch();
            if item.enabled {
                let hit = response.clicked();
                let enter = accept_enter && self.selected == i && ui.input(|e| e.key_pressed(Key::Enter));
                if hit || enter {
                    self.selected = i;
                    result.action = Some(item.action.clone());
                }
            }
            let selected = i == self.selected && item.enabled;
            if !finder
                && i > self.first
                && self.query.is_empty()
                && self.heading.is_some()
                && self.rows[found[i - 1]].group != item.group
            {
                fill(&p, area(line, 6., -1., line.width() - 12., 1.), c.line);
            }
            if selected {
                fill(&p, line, c.active);
            }
            let ink = if item.enabled { c.ink } else { c.weak };
            let tone = if !item.enabled {
                c.weak
            } else if selected || finder || item.icon == Icon::Check {
                c.teal
            } else {
                c.ink
            };
            let sub = if item.enabled { c.secondary } else { c.weak };
            if finder {
                let info = if width > 600. {
                    (width * 0.56).round()
                } else {
                    292.
                };
                kit.icon(&p, pos2(r.left() + 33., line.center().y), item.icon, 18., tone);
                label(
                    &p,
                    area(r, 50., y + 6., 56., 26.),
                    &ellipsis(&p, item.group, 12., 56.),
                    12.,
                    tone,
                );
                label(
                    &p,
                    area(r, 108., y + 6., info - 115., 26.),
                    &ellipsis(&p, &item.name, 14., info - 119.),
                    14.,
                    ink,
                );
                let detail = if item.detail.is_empty() {
                    item.badge
                } else {
                    &item.detail
                };
                label(
                    &p,
                    area(r, info, y + 6., width - info - 29., 26.),
                    &ellipsis(&p, detail, 13., width - info - 30.),
                    13.,
                    sub,
                );
            } else {
                let extra = if branch { 21. } else { 0. };
                let name = if branch {
                    item.name.trim_end_matches('…')
                } else {
                    &item.name
                };
                let key_width = if item.badge.is_empty() {
                    0.
                } else {
                    (measure(&p, item.badge, 12.) + 8.).min(127.)
                };
                let space = line.width() - 44. - key_width - extra;
                kit.icon(&p, pos2(r.left() + 21., line.center().y), item.icon, 16., tone);
                label(
                    &p,
                    area(r, 39., y + 1., space, 26.),
                    &ellipsis(&p, name, 13., space),
                    13.,
                    if selected { tone } else { ink },
                );
                if branch {
                    kit.icon(
                        &p,
                        pos2(line.right() - 17., line.center().y),
                        Icon::Right,
                        14.,
                        sub,
                    );
                }
                if key_width > 0. {
                    right(
                        &p,
                        area(line, line.width() - 10. - key_width - extra, 0., key_width, 28.),
                        item.badge,
                        12.,
                        sub,
                    );
                }
            }
        }
    }
    pub(super) fn paint_footer(&self, ui: &Ui, kit: &Kit, list: List) {
        let List {
            r, overflow, finder, ..
        } = list;
        let c = kit.colors;
        let p = ui.painter().clone();
        let width = r.width();
        if finder {
            label(
                &p,
                area(r, 24., r.height() - 43., width - 50., 26.),
                "Up / down to choose     Enter to select     Esc to cancel",
                12.,
                c.secondary,
            );
        } else {
            let w = width - 26. - if overflow { 152. } else { 0. };
            fill(&p, area(r, 7., r.height() - 32., width - 14., 1.), c.line);
            if let Some(row) = self.visible.get(self.selected) {
                label(
                    &p,
                    area(r, 13., r.height() - 29., w, 26.),
                    &ellipsis(&p, self.rows[*row].hint(), 12., w),
                    12.,
                    c.secondary,
                );
            }
        }
    }
}
