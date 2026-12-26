// SPDX-License-Identifier: MPL-2.0
//! Audio fades operate on mix windows. A drop never moves picture clips,
//! alters the visual transition or seeks the user's playhead.
use super::*;
use crate::desktop::library::DropItem;
use rekala_studio::audio::edges;
impl App {
    pub(in crate::desktop) fn current_sound_edge(&self) -> Option<Cut> {
        if let Some((_, edge)) = self.active_join().filter(|(k, _)| k.is_sound()) {
            return Some(edge);
        }
        let sc = self.e.active()?;
        let f = &self.e.focus;
        let p = &self.e.project;
        let l = self.e.current().filter(|l| edges::audible(p, l)).or_else(|| {
            sc.layers
                .iter()
                .map(Arc::as_ref)
                .find(|l| l.start <= f.time && l.end() > f.time && edges::audible(p, l))
        })?;
        edges::target(p, sc, l, f.time, &f.selected, false)
    }
    pub(in crate::desktop) fn apply_sound_curve(&mut self, curve: &str, drop: Option<Cut>) -> Result<()> {
        let edge = drop
            .or_else(|| self.current_sound_edge())
            .context("Choose a sound or drop on the audio part of a clip")?;
        let pair = !edge.outgoing.is_empty() && !edge.incoming.is_empty();
        ensure!(
            curve != "dip" || pair,
            "Dip to silence needs two touching or overlapping sounds"
        );
        let sc = self.e.scene()?;
        let key = joins::Handle::from_cut(sc, &edge, true);
        let length = self.browser.fade_ticks.min(edges::limit(sc, &edge));
        ensure!(length > 0, "Choose a clip with sound");
        self.e.edit("Apply audio transition", |p, f, _| {
            p.sound_transition(
                &f.source,
                &edge.outgoing,
                &edge.incoming,
                rekala_studio::clips::Fade {
                    kind: curve,
                    ticks: length,
                    align: edge.align,
                    overlap: false,
                },
            )?;
            f.select(vec![]);
            Ok(())
        })?;
        self.tracks.selected_cut = Some(key);
        Ok(())
    }
    pub(super) fn preview_sound_drop(&mut self, ui: &Ui, item: &DropItem, point: DropPoint<'_>) -> bool {
        let DropPoint { a, rows, sc, id, at } = point;
        let Action::SoundCurve(curve) = &item.action else {
            return false;
        };
        let (single, release) = ui.input(|i| (i.modifiers.alt, i.pointer.any_released()));
        let target = id
            .and_then(|id| sc.layer(id))
            .filter(|l| at.x >= a.x(l.start) - 14. && at.x <= a.x(l.end()) + 14.)
            .and_then(|l| edges::target(&self.e.project, sc, l, a.time(at.x), &[], single));
        let c = self.kit.colors;
        let p = ui.painter().with_clip_rect(a.r);
        let valid = target
            .as_ref()
            .is_some_and(|ed| *curve != "dip" || !ed.incoming.is_empty() && !ed.outgoing.is_empty());
        if let Some(edge) = &target
            && valid
        {
            for row in rows {
                let Target::Object(id) = &row.kind else { continue };
                if !edge.includes(id) {
                    continue;
                }
                if let Some(layer) = sc.layer(id) {
                    let x = a.x(if *id == edge.incoming {
                        layer.start
                    } else {
                        layer.end()
                    });
                    fill(&p, rect(x - 2., row.r.top(), 4., row.r.height()), c.audio_wave);
                }
            }
        } else {
            ui.ctx().set_cursor_icon(CursorIcon::NotAllowed);
        }
        let route = match target.as_ref() {
            Some(t) if valid => format!(
                "{}   ·   {} f",
                edges::name(sc, t),
                self.browser.fade_ticks.min(edges::limit(sc, t))
            ),
            Some(_) => "Drop between two sounds".into(),
            None => "Drop on a clip with audio".into(),
        };
        let width = (measure(&p, &route, 12.) + 22.).min(a.r.width());
        let badge = rect(
            at.x.min(a.r.right() - width),
            (at.y - 36.).max(a.r.top()),
            width,
            26.,
        );
        fill(&p, badge, if valid { c.active } else { c.raised });
        border(&p, badge, c.edge);
        center(
            &p,
            badge,
            &ellipsis(&p, &route, 12., width - 14.),
            12.,
            if valid { c.teal } else { c.ink },
        );
        if release {
            egui::DragAndDrop::take_payload::<DropItem>(ui.ctx());
            let result = target
                .context("Choose a sound clip")
                .and_then(|ed| self.apply_sound_curve(curve, Some(ed)));
            self.finish(result);
        }
        true
    }
}
