// SPDX-License-Identifier: MPL-2.0
//! The same list handles attached menus, submenus and the command finder.
//! Filtering does not move the search field. Only visible rows are painted.
use super::cascade::{FIRST_ROW, ROW, adjacent};
use super::*;

#[derive(Clone, Copy)]
struct Panel {
    rect: Rect,
    cap: usize,
    level: usize,
    active: bool,
    compact: bool,
    child: Option<Rect>,
}
#[derive(Default)]
struct Choice {
    back: bool,
    close: bool,
    action: Option<Action>,
    focus: bool,
}

mod list;
mod search;
use list::List;
impl Menu {
    fn slots(&self, bounds: Rect) -> usize {
        if self.presentation.modal() {
            self.rows
                .len()
                .clamp(3, 11)
                .min(((bounds.height() - 188.) / 42.).max(4.) as usize)
        } else {
            let top = if self.heading.is_some() { 46. } else { 7. };
            ((bounds.height() - top - 7. - 76.) / 29.).max(1.) as usize
        }
    }
    fn footprint(&mut self, bounds: Rect, cap: usize, count: usize) -> Rect {
        if self.presentation.modal() {
            let width = self.presentation.width().min((bounds.width() - 16.).max(0.));
            let h = 163. + 42. * cap as f32;
            return rect(
                (bounds.center().x - width / 2.).round(),
                (bounds.top() + (bounds.height() - h) * 0.45).round(),
                width,
                h,
            );
        }
        let width = self.presentation.width();
        let h = 76. + 29. * count.clamp(1, cap) as f32;
        let top = bounds.top() + if self.heading.is_some() { 46. } else { 7. };
        if !self.origin_set {
            if self.origin.x + width + 7. > bounds.right() {
                self.origin.x -= width
            }
            if self.origin.y + h + 7. > bounds.bottom() && self.heading.is_none() && self.origin.y - h >= top
            {
                self.origin.y -= h
            }
            self.origin_set = true;
        }
        self.origin.x = self.origin.x.clamp(
            bounds.left() + 7.,
            (bounds.right() - width - 7.).max(bounds.left() + 7.),
        );
        self.origin.y = self.origin.y.clamp(top, (bounds.bottom() - h - 7.).max(top));
        Rect::from_min_size(self.origin, vec2(width, h))
    }

    fn paint(&mut self, ui: &mut Ui, r: Rect, kit: &Kit, panel: Panel, result: &mut Choice) {
        let first = self.init;
        let prev_top = self.first;
        let edit = self.search(ui, r, kit, panel, result);
        self.update_matches(first, edit.changed());
        let layout = List::new(r, self.presentation.modal(), panel.cap, self.visible.len());
        self.navigate(ui, panel.active, layout.slots);
        if layout.overflow {
            self.scroll(ui, kit, layout);
        }
        let changed = edit.changed() || self.first != prev_top;
        if changed && !panel.active {
            result.focus = true;
        }
        // Resolve the pointer before painting. Parent and child must not both
        // consume the same click when the pointer returns to an ancestor.
        self.point(ui, layout, panel, first || changed, result);
        if result.focus {
            edit.request_focus();
        }
        self.paint_rows(ui, kit, layout, panel.active && !first, result);
        self.paint_footer(ui, kit, layout);
    }
}

impl Menu {
    fn panels(path: &mut [Self], bounds: Rect, button: Option<Rect>) -> Vec<Panel> {
        let mut shown: Vec<Panel> = Vec::new();
        let mut rects = Vec::new();
        let last = path.len().saturating_sub(1);
        let mut row_top = 0.;
        for (level, menu) in path.iter_mut().enumerate() {
            let cap = menu.slots(bounds);
            let count = if menu.query.is_empty() {
                menu.rows.len()
            } else {
                menu.visible.len()
            };
            let mut r = menu.footprint(bounds, cap, count);
            if level == 0
                && !menu.presentation.modal()
                && let Some(button) = button
            {
                r = cascade::avoid_button(r, button, bounds);
            }
            if level > 0 {
                if !menu.presentation.modal()
                    && let Some(side) = adjacent(bounds, &rects, row_top, r.size())
                {
                    r = side;
                    if let Some(parent) = shown.last_mut() {
                        parent.child = Some(side);
                    }
                } else {
                    shown.clear();
                    rects.clear();
                }
            }
            menu.origin = r.min;
            row_top = menu.row_top(r);
            let compact = shown.is_empty() && level > 0;
            shown.push(Panel {
                rect: r,
                cap,
                level,
                active: level == last,
                child: None,
                compact,
            });
            rects.push(r);
            if menu.presentation.modal() {
                rects.clear();
            }
        }
        shown
    }

    fn panel(&mut self, ctx: &egui::Context, kit: &Kit, bounds: Rect, panel: Panel) -> Choice {
        let mut result = Choice::default();
        let r = panel.rect;
        let c = kit.colors;
        let id = egui::Id::unique(("action menu", panel.level, &self.title, self.presentation.modal()));
        if self.presentation.modal() {
            kit.modal(id, r.center().y - bounds.center().y, ModalStyle::Dialog)
                .show(ctx, |ui| {
                    let frame = ui.allocate_exact_size(r.size(), Sense::hover()).0;
                    self.paint(ui, frame, kit, panel, &mut result);
                });
        } else {
            egui::Area::new(id)
                .fade_in(false)
                .fixed_pos(r.min)
                .order(egui::Order::Foreground)
                .movable(false)
                .show(ctx, |ui| {
                    let frame = ui.allocate_exact_size(r.size(), Sense::hover()).0;
                    fill(
                        ui.painter(),
                        frame.translate(vec2(3., 5.)),
                        Color::from_black_alpha(106),
                    );
                    fill(ui.painter(), frame.expand(1.), c.line);
                    fill(ui.painter(), frame, c.raised);
                    self.paint(ui, frame, kit, panel, &mut result);
                });
        }

        result
    }

    fn restore(mut path: Vec<Self>, focus: bool) -> Option<Self> {
        let mut leaf = path.pop()?;
        if focus {
            leaf.init = true;
            leaf.hover = Default::default();
        }
        leaf.parents = path;
        Some(leaf)
    }
}

impl App {
    pub(in crate::desktop) fn popup(&mut self, ctx: &egui::Context, bounds: Rect) {
        let Some(mut leaf) = self.menu.take() else { return };
        let (escape, left, right) = ctx.input(|i| {
            (
                i.key_pressed(Key::Escape),
                i.key_pressed(Key::ArrowLeft),
                i.key_pressed(Key::ArrowRight),
            )
        });
        if escape || (left && leaf.query.is_empty() && !leaf.parents.is_empty()) {
            self.menu = Menu::restore(leaf.parents, true);
            ctx.request_repaint();
            return;
        }
        if let Some(heading) = leaf.heading
            && leaf.query.is_empty()
            && (left || right)
        {
            if let Some(next) = heading.neighbor(left, self.e.is_open(), self.at_overview()) {
                self.open_top(next, next.x(bounds), bounds.top() + 46.);
                ctx.request_repaint();
            }
            return;
        }
        if leaf.init
            && leaf.parents.is_empty()
            && leaf.opener.is_none()
            && ctx.input(|i| i.pointer.primary_clicked())
        {
            leaf.opener = ctx.interaction_snapshot(|i| i.clicked);
        }
        let mut path = std::mem::take(&mut leaf.parents);
        path.push(leaf);
        let button = path
            .first()
            .and_then(|m| m.opener)
            .and_then(|id| ctx.read_response(id))
            .map(|r| r.rect);
        let panels = Menu::panels(&mut path, bounds, button);
        let outside = ctx.input(|i| {
            i.pointer.any_pressed()
                && i.pointer
                    .interact_pos()
                    .is_some_and(|p| !panels.iter().any(|panel| panel.rect.contains(p)))
        });
        if outside && !path.first().is_some_and(|m| m.init) {
            ctx.request_repaint();
            return;
        }
        for panel in panels {
            let current = &mut path[panel.level];
            let result = current.panel(ctx, &self.kit, bounds, panel);
            if result.close {
                ctx.request_repaint();
                return;
            }
            if result.back || result.focus || result.action.is_some() {
                path.truncate(panel.level + usize::from(!result.back));
                ctx.request_repaint();
                if let Some(action) = result.action {
                    self.pick_entry(ctx, path, panel.rect.min, action);
                } else {
                    // A pointer return already focused the parent's search field.
                    // Keep its timer alive when the new row is also a branch.
                    self.menu = Menu::restore(path, result.back);
                }
                return;
            }
        }
        self.menu = Menu::restore(path, false);
    }

    fn pick_entry(&mut self, ctx: &egui::Context, mut path: Vec<Menu>, origin: Pos2, action: Action) {
        if action.is_branch() {
            if let Some(parent) = path.last_mut() {
                parent.hover = Default::default();
                if let Some(origin) = ctx.input(|i| {
                    (!i.key_pressed(Key::Enter))
                        .then(|| i.pointer.hover_pos())
                        .flatten()
                }) {
                    parent.hover.trigger(origin, Instant::now());
                }
            }
            let result = self.dispatch(action);
            self.finish(result);
            if let Some(child) = &mut self.menu {
                child.origin = origin;
                child.parents = path;
            } else {
                self.menu = Menu::restore(path, true);
            }
        } else if let Action::Property(super::super::properties::Item::CopyId) = action {
            if let Some(id) = self.active_property_id() {
                ctx.copy_text(id.clone());
                self.notify(&format!("Copied {id}"), false);
            }
        } else {
            // The key that chose this command belongs to the menu. A newly
            // opened dialog or picker must wait for a fresh confirmation.
            ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Enter));
            self.action(action)
        }
    }
}
