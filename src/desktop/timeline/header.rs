// SPDX-License-Identifier: MPL-2.0
//! The left side of the timeline. Keep clip geometry and gestures in the lanes.
use super::*;

// Shared geometry for the parts of one layer header.
#[derive(Clone, Copy)]
struct Header {
    r: Rect,
    strip: Rect,
    hot: bool,
    selected: bool,
}

fn header_fill(p: &Painter, area: Rect, selected: bool, hovered: bool, section: bool, c: Palette) {
    let background = if selected && hovered {
        c.theme(0xc4e6e2, 0x1e4848)
    } else if selected {
        c.active
    } else if hovered {
        c.raised
    } else if section {
        c.bar
    } else {
        c.panel
    };
    fill(p, area, background);
    if selected {
        fill(p, rect(area.left(), area.top(), 3., area.height()), c.edge)
    }
}
impl App {
    fn audio_row_controls(&mut self, ui: &Ui, p: &Painter, r: Rect, l: &Layer) {
        use rekala_studio::audio::settings;
        let c = self.kit.colors;
        let t = self.e.focus.time;
        let mute = l.v("mute", t, 0.) > 0.5;
        let solo = b(settings(l), "solo");
        let guide = b(settings(l), "guide");
        let tint = |on| if on { c.base } else { c.secondary };
        let a = area(r, 22., 25., 27., 21.);
        let b = area(r, 52., 25., 24., 21.);
        let toggle = click(ui, a, ("mute", &l.id))
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(if mute { "Unmute" } else { "Mute audio" });
        let single = click(ui, b, ("solo", &l.id))
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(if solo {
                "Stop solo"
            } else {
                "Solo in playback and export"
            });
        if mute || toggle.hovered() {
            fill(p, a, if mute { c.ink } else { c.control });
        }
        if solo || single.hovered() {
            fill(p, b, if solo { c.amber } else { c.control });
        }
        self.kit.icon(
            p,
            a.center(),
            if mute { Icon::Muted } else { Icon::Volume },
            15.,
            tint(mute),
        );
        center(p, b, "S", 12., tint(solo));
        let linked = !s(settings(l), "link").is_empty();
        if linked {
            self.kit.icon(
                p,
                pos2(r.right() - 13., r.top() + 36.),
                Icon::Link,
                15.,
                c.secondary,
            );
        }
        let level = l.v("gainDb", t, 0.);
        let db = level + l.v("trimDb", t, 0.) + l.v("duckDb", t, 0.);
        let value = if mute || level <= -80. {
            "Silent".to_string()
        } else {
            format!("{} dB", value_str((db * 10.).round() / 10.))
        };
        let name = if guide { format!("Guide    {value}") } else { value };
        let field = area(
            r,
            84.,
            24.,
            (r.width() - if linked { 107. } else { 87. }).max(0.),
            22.,
        );
        label(
            p,
            field,
            &ellipsis(p, &name, 11., field.width()),
            11.,
            if guide { c.audio_wave } else { c.secondary },
        );
        if !l.locked {
            if toggle.clicked() {
                self.action(Action::SetNumber(
                    l.id.clone(),
                    "mute".into(),
                    if mute { 0. } else { 1. },
                ));
            }
            if single.clicked() {
                let result = self.e.edit("Solo audio", |p, f, _| {
                    p.source_mut(&f.source)?.mix_flag(&l.id, "solo", !solo)
                });
                self.finish(result);
            }
        }
    }
    pub(super) fn track_header(&mut self, ui: &mut Ui, row: &Row, sc: &Source, names: Rect) {
        let pp = ui.painter().clone();
        let p = &pp;
        let c = self.kit.colors;
        let header = row.lane(names);
        let spacing = if header.width() > 270. { 16. } else { 12. };
        let dx = 6. + row.depth as f32 * spacing;
        let base = area(header, 1., 0., header.width() - 6., header.height() - 1.);
        let r = area(header, dx, 0., header.width() - dx - 10., base.height());
        let hot = ui.rect_contains_pointer(base);
        let selected = match &row.kind {
            Target::Channel(id, key) => self.e.focus.primary() == id && self.e.focus.channel == *key,
            Target::Object(id) => self.e.focus.selected.contains(id),
            _ => false,
        };
        hline(p, header, header.bottom() - 1., c.base);
        header_fill(
            p,
            base,
            selected,
            hot,
            matches!(row.kind, Target::Section(_) | Target::Group(_)),
            c,
        );
        for n in 0..row.depth {
            vline(p, header, header.left() + 14. + n as f32 * spacing, c.line);
        }
        match &row.kind {
            Target::Channel(id, key) => {
                let Some(l) = sc.layer(id) else { return };
                self.property_row(ui, area(r, 5., 0., r.width() - 4., r.height() - 1.), l, key, true);
            }
            Target::Section(g) => {
                if self
                    .kit
                    .disclosure(ui, r, (&g.id, g.kind), &g.title, g.open)
                    .clicked()
                {
                    self.tracks.disclosures.set(&g.id, g.kind, !g.open);
                }
            }
            Target::Group(id) => {
                let Some(g) = sc.folders.iter().find(|g| g.id == *id) else {
                    return;
                };
                let exp = self.tracks.expanded.contains(id) || !self.tracks.query.is_empty();
                self.kit.icon(
                    p,
                    area(r, 0., 0., 16., r.height()).center(),
                    if exp { Icon::Down } else { Icon::Right },
                    14.,
                    c.ink,
                );
                fill(p, area(r, 22., 8., 14., 10.), c.amber);
                fill(p, area(r, 22., 6., 6., 3.), c.amber);
                fill(p, area(r, 23., 10., 12., 7.), c.panel);
                label(
                    p,
                    area(r, 42., 0., r.width() - 42., r.height()),
                    &ellipsis(p, &g.name, 13., r.width() - 44.),
                    13.,
                    c.ink,
                );
                let res = region(ui, r, ("folder", id), Sense::click_and_drag());
                if res.clicked() {
                    self.tracks.expand(id);
                    if exp && g.members.iter().any(|k| k == self.e.focus.primary()) {
                        self.e.focus.select(vec![])
                    }
                } else if res.drag_started() {
                    self.e.focus.select(g.members.clone())
                }
                if res.secondary_clicked() {
                    self.layer_folder_menu(res.interact_pointer_pos().unwrap_or(r.left_bottom()), g);
                }
                self.stack_drag(ui, &res, header, id, true, false);
            }
            Target::Object(id) => {
                self.object_header(
                    ui,
                    sc,
                    id,
                    Header {
                        r,
                        strip: header,
                        hot,
                        selected,
                    },
                );
            }
        }
    }

    fn object_header(&mut self, ui: &mut Ui, sc: &Source, id: &str, header: Header) {
        let Header {
            r,
            strip,
            hot,
            selected,
        } = header;
        let p = ui.painter();
        let c = self.kit.colors;
        let Some(l) = sc.layer(id) else { return };
        let color = if selected { c.teal } else { c.ink };
        let sound = l.kind == "audio" || self.tracks.filter == TrackFilter::Audio && l.audio();
        let fold = area(r, 0., 0., 19., if sound { 26. } else { r.height() });
        let expanded = self.tracks.expanded.contains(id) || !self.tracks.query.is_empty();
        self.kit.icon(
            p,
            fold.center(),
            if expanded { Icon::Down } else { Icon::Right },
            14.,
            c.secondary,
        );
        if click(ui, fold, ("show", id)).clicked() {
            self.tracks.expand(id)
        }
        if sound {
            let icon = match &*l.kind {
                "scene" => Icon::Layers,
                "video" => Icon::Clips,
                _ => Icon::Music,
            };
            self.kit.icon(
                p,
                r.min + vec2(31., 13.),
                icon,
                15.,
                if selected { c.teal } else { c.audio_wave },
            );
            self.audio_row_controls(ui, p, r, l);
        } else {
            layer_glyph(
                &self.kit,
                p,
                pos2(r.left() + 30., r.center().y),
                l,
                c.track_tint(l),
            );
        }
        let show_vis = !sound && l.prop(l.visibility()).is_some();
        let lock = (hot || selected || l.locked) && l.kind != "output";
        let end = if sound { 25. } else { 69. };
        let body = area(
            r,
            43.,
            0.,
            (r.width() - 43. - end).max(0.),
            if sound { 25. } else { r.height() },
        );
        if body.height() > 37. {
            label(
                p,
                area(body, 0., 0., body.width(), r.height() * 0.58),
                &ellipsis(p, &l.name, 13., body.width() - 2.),
                13.,
                color,
            );
            let caption = format!("{}    {}", title_for(&l.kind), timecode(l.length));
            label(
                p,
                area(body, 0., r.height() * 0.5, body.width(), 19.),
                &ellipsis(p, &caption, 11., body.width()),
                11.,
                c.secondary,
            );
        } else {
            label(p, body, &ellipsis(p, &l.name, 13., body.width() - 2.), 13., color);
        }
        let res = region(
            ui,
            area(r, 19., 0., (r.width() - 19. - end).max(0.), body.height()),
            ("layer header", id),
            Sense::click_and_drag(),
        )
        .on_hover_text(&l.name);
        let mods = ui.input(|i| i.modifiers);
        if res.double_clicked() {
            self.e.focus.select(vec![id.to_owned()]);
            match l.kind.as_str() {
                "scene" | "set" => self.action(Action::Enter),
                "text" => self.action(Action::ChangeText),
                _ => self.frame_selection(),
            }
        } else if res.clicked() {
            self.e.focus.click(id, mods.command, mods.shift, sc)
        } else if res.secondary_clicked() {
            if !selected {
                self.e.focus.select(vec![id.to_owned()])
            }
            self.object_menu(res.interact_pointer_pos().unwrap_or(r.center()));
        }
        if res.drag_started() && !selected {
            self.e.focus.click(id, mods.command, mods.shift, sc)
        }
        self.stack_drag(ui, &res, strip, id, false, false);
        if lock {
            let area = if sound {
                area(r, r.width() - 23., 1., 24., 22.)
            } else {
                area(r, r.width() - 67., (r.height() - 22.) / 2., 23., 22.)
            };
            self.kit.icon(
                p,
                area.center(),
                if l.locked { Icon::Locked } else { Icon::Unlocked },
                16.,
                if l.locked { c.amber } else { c.secondary },
            );
            if click(ui, area, ("lock", id))
                .on_hover_text(if l.locked { "Unlock" } else { "Lock" })
                .clicked()
            {
                if !selected {
                    self.e.focus.select(vec![id.to_owned()]);
                }
                self.action(Action::Lock)
            }
        }
        if show_vis {
            self.visibility_button(ui, sc, l, r);
        }
    }

    fn visibility_button(&mut self, ui: &Ui, sc: &Source, l: &Layer, r: Rect) {
        let p = ui.painter();
        let c = self.kit.colors;
        let id = &l.id;
        let area = area(r, r.width() - 41., (r.height() - 21.) * 0.5, 39., 21.);
        let inside = self.e.focus.time >= l.start && self.e.focus.time < l.end();
        let active = l.visible(self.e.focus.time);
        let disabled = active
            && self.e.project.asset(&l.asset).is_some_and(|asset| {
                rekala_studio::extensions::scripted(asset)
                    && !self.e.project.grants.allowed(&self.e.root, asset)
            });
        let transparent = active
            && (l.v("opacity", self.e.focus.time, 1.) <= 0.
                || l.v("outOpacity", self.e.focus.time, 1.) <= 0.);
        let unseen = disabled || transparent;
        fill(
            p,
            area,
            if ui.rect_contains_pointer(area) {
                c.hover
            } else if !inside {
                c.bar
            } else if active {
                c.active
            } else {
                c.raised
            },
        );
        center(
            p,
            area,
            if !inside {
                "Find"
            } else if disabled {
                "Off*"
            } else if transparent {
                "ON!"
            } else if active {
                "ON"
            } else {
                "OFF"
            },
            11.,
            if unseen {
                c.amber
            } else if active {
                c.teal
            } else {
                c.secondary
            },
        );
        let hint = if !inside {
            "Go to the closest frame in this clip"
        } else if disabled {
            "Script is disabled. Review Python scripts."
        } else if transparent {
            "This layer has zero opacity."
        } else if l.prop(l.visibility()).is_some_and(|p| !p.track.keys.is_empty()) {
            "Key visibility at the playhead"
        } else {
            "Toggle visibility for the whole layer"
        };
        if click(ui, area, ("on", id)).on_hover_text(hint).clicked() {
            if !inside {
                self.e.focus.select(vec![l.id.clone()]);
                self.e
                    .seek(self.e.focus.time.clamp(l.start, (l.end() - 1).max(l.start)));
                self.tracks.center(sc.ticks.max(1) as f32, self.e.focus.time);
            } else if disabled {
                self.action(Action::ReviewScripts);
            } else {
                let state = if active { 0. } else { 1. };
                self.action(Action::SetNumber(id.clone(), l.visibility().into(), state));
            }
        }
    }
}
