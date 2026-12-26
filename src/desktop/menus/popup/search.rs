// SPDX-License-Identifier: MPL-2.0
//! Search and keyboard navigation for the current level. Filter the frozen
//! command list only on input. The same indices drive layout, selection and click.
use super::*;

fn filtered(rows: &[Entry], query: &str) -> Vec<usize> {
    if query.is_empty() {
        return (0..rows.len()).collect();
    }
    let query = query.to_lowercase();
    let phrases = query.split_whitespace().collect::<Vec<_>>();
    rows.iter()
        .enumerate()
        .filter_map(|(i, item)| {
            if phrases.is_empty() {
                return Some(i);
            }
            let name = item.name.to_lowercase();
            let group = item.group.to_lowercase();
            phrases
                .iter()
                .all(|part| name.contains(part) || group.contains(part) || item.keywords.contains(part))
                .then_some(i)
        })
        .collect()
}
fn advance(rows: &[Entry], found: &[usize], current: usize, distance: isize) -> usize {
    let mut cursor = current.min(found.len().saturating_sub(1));
    for _ in 0..distance.unsigned_abs().min(found.len()) {
        let mut next = cursor;
        loop {
            let Some(candidate) = next
                .checked_add_signed(distance.signum())
                .filter(|v| *v < found.len())
            else {
                return cursor;
            };
            next = candidate;
            if rows[found[next]].enabled {
                cursor = next;
                break;
            }
        }
    }
    cursor
}

impl Menu {
    pub(super) fn update_matches(&mut self, first: bool, changed: bool) {
        if changed || (self.query.is_empty() && self.visible.len() != self.rows.len()) {
            self.visible = filtered(&self.rows, &self.query);
        }
        if changed {
            self.first = 0;
            self.selected = 0;
        }
        if (first || changed) && self.selected == 0 {
            self.selected = self
                .visible
                .iter()
                .position(|i| self.rows[*i].enabled)
                .unwrap_or(0);
        }
    }
    pub(super) fn navigate(&mut self, ui: &Ui, active: bool, slots: usize) {
        let n = self.visible.len();
        let mut shift = if !active {
            0
        } else {
            ui.input(|i| {
                i.num_presses(Key::ArrowDown) as isize - i.num_presses(Key::ArrowUp) as isize
                    + (i.num_presses(Key::PageDown) as isize - i.num_presses(Key::PageUp) as isize)
                        * slots as isize
            })
        };
        if active && self.query.is_empty() && ui.input(|i| i.key_pressed(Key::Home)) {
            shift = -(n as isize);
        }
        if active && self.query.is_empty() && ui.input(|i| i.key_pressed(Key::End)) {
            shift = n as isize;
        }
        self.selected = advance(&self.rows, &self.visible, self.selected, shift);
        self.first = self.first.min(n.saturating_sub(slots));
        if shift != 0 {
            self.first = self
                .first
                .min(self.selected)
                .max((self.selected + 1).saturating_sub(slots));
        }
    }

    pub(super) fn search(
        &mut self,
        ui: &mut Ui,
        r: Rect,
        kit: &Kit,
        panel: Panel,
        result: &mut Choice,
    ) -> Response {
        let Panel { active, compact, .. } = panel;
        let c = kit.colors;
        let p = ui.painter().clone();
        let width = r.width();
        let finder = self.presentation.modal();
        let search = if finder {
            label(&p, area(r, 24., 16., width - 88., 26.), &self.title, 19., c.ink);
            if kit
                .button(
                    ui,
                    area(r, width - 58., 15., 40., 28.),
                    Button::icon_only("close", Icon::Close, "Close · Esc"),
                )
                .clicked()
            {
                result.close = true;
            }
            area(r, 24., 56., width - 48., 36.)
        } else {
            area(r, 6., 6., width - 12., 28.)
        };
        let hint = self.presentation.hint(&self.title);
        let layout = if finder {
            SearchLayout::Finder
        } else {
            SearchLayout::Menu { back: compact }
        };
        let focus = active && std::mem::take(&mut self.init);
        let response = kit.input(
            ui,
            search,
            &mut self.query,
            TextField::search(("menu", panel.level), &hint, layout).focus(focus),
        );
        result.back |= response.back;
        if !active && response.editor.clicked() {
            result.focus = true;
        }
        response.editor
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn navigation_skips_unavailable_commands() {
        let mut rows = vec![Entry::new(Icon::Blank, "", Action::Save); 4];
        rows[1].enabled = false;
        rows[2].enabled = false;
        let found = filtered(&rows, "");
        assert_eq!(advance(&rows, &found, 0, 1), 3);
        assert_eq!(advance(&rows, &found, 3, -1), 0);
        assert_eq!(advance(&rows, &[], 0, 1), 0);
    }

    #[test]
    fn filtering_matches_words_across_name_group_and_keywords() {
        let rows = vec![
            Entry::new(Icon::Blank, "Light", Action::Save).info("3D", "Create a light"),
            Entry::new(Icon::Blank, "Light", Action::Save).info("Theme", "Switch the theme"),
        ];
        assert_eq!(filtered(&rows, "  LIGHT   3d "), vec![0]);
        assert!(filtered(&rows, "other").is_empty());
        assert_eq!(filtered(&rows, ""), vec![0, 1]);
        assert_eq!(advance(&rows, &[1], 20, 0), 0);
    }
}
