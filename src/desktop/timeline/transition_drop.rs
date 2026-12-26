// SPDX-License-Identifier: MPL-2.0
//! A transition has an edge or a pair of edges. Resolve the destination
//! once so the hover preview and the committed edit cannot disagree.
use super::*;
use crate::desktop::library::DropItem;

struct Effect {
    code: String,
    duration: i32,
}
impl Effect {
    fn from_item(item: &DropItem, lib: &Catalog, ticks: i32) -> Option<Self> {
        match &item.action {
            Action::AddTransition(code) => Some(Self {
                code: code.clone(),
                duration: ticks,
            }),
            Action::Pack(code) => {
                let p = lib.entry("packs", code)?;
                if s(p, "kind") != "transition" {
                    return None;
                }
                Some(Self {
                    code: s(lib.entry("recipes", code)?, "transition").to_owned(),
                    duration: int(p, "duration", 30),
                })
            }
            _ => None,
        }
    }
}
fn existing<'a>(cuts: &'a [Cut], id: &str, t: i32) -> Option<&'a Cut> {
    cuts.iter()
        .find(|c| c.includes(id) && t >= c.first && t <= c.last)
}
fn target(
    sc: &Source,
    cuts: &[Cut],
    l: &Layer,
    at: i32,
    selection: &[String],
    edge_only: bool,
    default_ticks: i32,
) -> Result<Cut> {
    ensure!(l.canvas(), "Drop on a camera output or a 2D layer");
    l.editable()?;
    if !edge_only && let Some(old) = existing(cuts, &l.id, at) {
        return Ok(old.clone());
    }
    let first = (at - l.start).abs() < (at - l.end()).abs();
    let mut a = if first { None } else { Some(l) };
    let mut b = if first { Some(l) } else { None };
    if !edge_only {
        // Honour an explicit pair even if other layers share the edge.
        let other = if selection.len() == 2 && selection.contains(&l.id) {
            selection.iter().find(|x| **x != l.id).and_then(|id| sc.layer(id))
        } else {
            let mut matches = sc.layers.iter().map(Arc::as_ref).filter(|x| {
                x.id != l.id
                    && !x.locked
                    && x.canvas()
                    && if first {
                        x.end() == l.start
                    } else {
                        x.start == l.end()
                    }
            });
            let one = matches.next();
            if matches.next().is_none() { one } else { None }
        };
        if let Some(other) = other {
            other.editable()?;
            (a, b) = if l.start < other.start {
                (Some(l), Some(other))
            } else {
                (Some(other), Some(l))
            };
        }
    }
    let mut cut = Cut {
        outgoing: a.map_or_else(String::new, |x| x.id.clone()),
        incoming: b.map_or_else(String::new, |x| x.id.clone()),
        ..Default::default()
    };
    if let Some(old) = cuts
        .iter()
        .find(|x| x.outgoing == cut.outgoing && x.incoming == cut.incoming)
    {
        return Ok(old.clone());
    }
    let length = [a, b]
        .into_iter()
        .flatten()
        .fold(default_ticks, |span, x| span.min(x.length));
    cut.anchor(sc, length)?;
    Ok(cut)
}
impl App {
    pub(in crate::desktop) fn apply_visual_transition(
        &mut self,
        code: String,
        drop: Option<Cut>,
    ) -> Result<()> {
        let selection = self.active_join();
        let mut cut = if let Some(cut) = drop {
            cut
        } else if let Some((key, cut)) = selection {
            ensure!(!key.is_sound(), "Choose a picture transition or a canvas layer");
            cut
        } else {
            let sc = self.e.scene()?;
            let (outgoing, incoming) = crate::desktop::library::cut_targets(sc, &self.e.focus)?;
            let length = self
                .e
                .focus
                .selected
                .iter()
                .filter_map(|id| sc.layer(id))
                .fold(self.browser.transition_ticks, |n, l| n.min(l.length));
            let mut new = Cut {
                outgoing,
                incoming,
                ..Default::default()
            };
            if let Some(old) = self
                .e
                .project
                .cuts()
                .into_iter()
                .find(|x| x.outgoing == new.outgoing && x.incoming == new.incoming)
            {
                old
            } else {
                new.anchor(sc, length)?;
                new
            }
        };
        let duration = cut.ticks();
        cut.kind = code;
        cut.settings.clear();
        cut.asset_id.clear();
        if self
            .e
            .project
            .asset(&cut.kind)
            .is_some_and(|v| s(v, "scriptType") == "transition")
        {
            cut.asset_id = std::mem::replace(&mut cut.kind, "script".into());
        }
        let res = self.e.edit("Apply transition", |p, f, lib| {
            p.transition(&f.source, lib, cut, duration)
        })?;
        if let Some(cut) = res {
            self.tracks.selected_cut = Some(joins::Handle::from_cut(self.e.scene()?, &cut, false));
            self.e.focus.select(vec![]);
        } else {
            self.tracks.selected_cut = None
        }
        Ok(())
    }
    pub(super) fn preview_cut_drop(
        &mut self,
        ui: &Ui,
        cuts: &[Cut],
        item: &DropItem,
        point: DropPoint<'_>,
    ) -> bool {
        let DropPoint { a, rows, sc, id, at } = point;
        let Some(effect) = Effect::from_item(item, &self.e.lib, self.browser.transition_ticks) else {
            return false;
        };
        let (edge_only, release) = ui.input(|i| (i.modifiers.alt, i.pointer.any_released()));
        let chosen = id
            .and_then(|id| sc.layer(id))
            .context("Drop on a canvas layer")
            .and_then(|l| {
                target(
                    sc,
                    cuts,
                    l,
                    a.time(at.x),
                    &self.e.focus.selected,
                    edge_only,
                    effect.duration,
                )
            });
        let c = self.kit.colors;
        let p = ui.painter().with_clip_rect(a.r);
        if let Ok(cut) = &chosen {
            for row in rows {
                if let Target::Object(id) = &row.kind
                    && cut.includes(id)
                {
                    let clip = a.span(row.r, cut.first, cut.last + 1);
                    fill(&p, clip, c.teal.gamma_multiply(0.30));
                    border(&p, clip, c.teal);
                }
            }
            let name =
                |id: &str, empty: &str| sc.layer(id).map_or_else(|| empty.to_owned(), |l| l.name.clone());
            let route = format!(
                "{}  →  {}   ·   {} f",
                name(&cut.outgoing, "In"),
                name(&cut.incoming, "Out"),
                cut.ticks()
            );
            let width = (measure(&p, &route, 12.) + 22.).min(a.r.width());
            let badge = rect(
                at.x.min(a.r.right() - width),
                (at.y - 36.).max(a.r.top()),
                width,
                26.,
            );
            fill(&p, badge, c.active);
            border(&p, badge, c.edge);
            center(&p, badge, &ellipsis(&p, &route, 12., width - 14.), 12., c.teal);
        } else {
            ui.ctx().set_cursor_icon(CursorIcon::NotAllowed);
        }
        if release {
            egui::DragAndDrop::take_payload::<DropItem>(ui.ctx());
            let result = chosen.and_then(|cut| self.apply_visual_transition(effect.code, Some(cut)));
            self.finish(result);
        }
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn target_edge_pair_and_existing_transition() -> Result<()> {
        let lib = Catalog::load()?;
        let mut p = Project::blank("Drop");
        let k = p.add_source(&lib, "A", false, 240)?;
        let mut a = lib.create("video", "Opening", 120)?;
        let mut b = lib.create("video", "End", 120)?;
        b.start = 120;
        let mut other = b.clone();
        other.set_id("second-end");
        a.start = 0;
        let sc = p.source_mut(&k)?;
        sc.insert(a.clone());
        sc.insert(b.clone());
        let mut cut = target(sc, &[], &a, 98, &[], false, 30)?;
        assert_eq!((&cut.outgoing, &cut.incoming), (&a.id, &b.id));
        assert_eq!(cut.first, 105);
        cut.anchor(sc, 48)?;
        let next = target(sc, &[cut.clone()], &b, 125, &[], false, 30)?;
        assert_eq!(next.ticks(), 48);
        assert!(target(sc, &[], &b, 125, &[], true, 30)?.outgoing.is_empty());
        sc.insert(other);
        assert!(target(sc, &[], &a, 98, &[], false, 30)?.incoming.is_empty());
        assert_eq!(
            target(sc, &[], &a, 92, &[b.id.clone(), a.id.clone()], false, 30)?.incoming,
            b.id
        );
        Ok(())
    }
}
