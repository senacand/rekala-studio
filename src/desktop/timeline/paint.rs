// SPDX-License-Identifier: MPL-2.0
//! Clip faces, waveforms and key diamonds. Row geometry is shared with hit tests.
use super::*;

impl App {
    pub(super) fn waveform(&mut self, p: &Painter, r: Rect, a: Axis, l: &Layer) {
        let c = self.kit.colors;
        let visible = r.intersect(a.r);
        if !visible.is_positive() {
            return;
        }
        let elapsed = |x: f32| {
            let tick = f64::from(x - a.r.left()) / f64::from(a.ppf.max(0.000001)) + f64::from(a.start);
            (tick - f64::from(l.start)).clamp(0., f64::from(l.length.max(1)))
        };
        let span = elapsed(visible.left())..elapsed(visible.right());
        self.sound.paint_wave(&self.e, l, p, visible, span, c);
    }
    fn layer_face(&mut self, ui: &Ui, row: &Row, sc: &Source, a: Axis, l: &Arc<Layer>, cuts: &[Cut]) {
        let has_keys = !self.tracks.marks.times(l, &row.kind).is_empty();
        let p = ui.painter();
        let c = self.kit.colors;
        let mut lane = row.lane(a.r);
        lane.max.y -= 1.;
        let selected = self.e.focus.selected.contains(&l.id);
        let tint = c.track_tint(l);
        if selected {
            fill(p, lane, c.base.lerp_to_gamma(tint, 0.12));
        }
        let sound = l.kind == "audio" || self.tracks.filter == TrackFilter::Audio && l.audio();
        let scene = l.kind == "scene";
        let picture = !sound && (scene || l.kind == "video");
        if !picture && !sound {
            self.tracks.bands.paint(p, lane, a, l, tint, c);
        }
        if !l.has_clip() {
            return;
        }
        let full = a.span(lane, l.start, l.end()).expand2(vec2(0., 1.));
        if !full.intersects(a.r) {
            return;
        }
        let mut r = full;
        r.min.x = r.min.x.max(a.r.left());
        r.max.x = r.max.x.min(a.r.right());
        if r.width() <= 0. {
            return;
        }
        let hot = ui.rect_contains_pointer(r);
        let active_drag = selected && matches!(self.tracks.drag, Some(Drag::Clips(_)));
        let tone = if l.locked {
            c.secondary
        } else if active_drag {
            c.amber
        } else if selected {
            c.edge
        } else if sound {
            c.audio_wave
        } else {
            c.theme(0x185497, 0x8cc9ff)
        };
        let art = l.canvas() && l.kind != "camera" && l.kind != "feed";
        let trimmed = art && (l.length < sc.ticks || l.start > 0);
        let body = r.height() - if has_keys { 9. } else { 0. };
        if sound {
            fill(p, r, c.audio_bed);
            let wave = area(
                r,
                2.,
                2.,
                r.width() - 4.,
                r.height() - if has_keys { 12. } else { 4. },
            );
            if wave.is_positive() {
                self.waveform(p, wave, a, l);
            }
        } else {
            if picture || active_drag || art && (hot || trimmed) {
                let base = if selected && hot {
                    c.theme(0xc4e6e2, 0x1e4848)
                } else if selected {
                    c.active
                } else if hot {
                    c.theme(0xdae1eb, 0x394050)
                } else if scene {
                    c.theme(0xeee8f7, 0x343047)
                } else {
                    c.theme(0xe1ebf8, 0x253449)
                };
                fill(p, r, base);
            }
            let with_sound = picture && rekala_studio::audio::show_mix(&self.e.project, sc, l);
            let image_h = if with_sound { (body * 0.53).max(19.) } else { body };
            if with_sound {
                let section = area(r, 0., image_h, r.width(), body - image_h - 1.);
                fill(p, section, c.audio_bed);
                if section.width() > 2. {
                    self.waveform(p, section.shrink(1.), a, l);
                }
            }
            // A row with summary keys does not have enough vertical room
            // for a title. Its full name remains visible in the track header.
            if r.width() > 42. && body >= 15. && (picture || hot || active_drag || trimmed) {
                let mut inset = 9.;
                if l.kind == "video" {
                    let lane = area(r, 3., 2., r.width() - 6., image_h - 3.);
                    let w = lane.height() * 16. / 9.;
                    let mut x = lane.left();
                    let paint = p.with_clip_rect(lane);
                    let span = self.e.project.media_span(l);
                    while x < lane.right() && w > 0. {
                        let tick = (l.video_tick(a.time(x), span) / 30) * 30;
                        if let Some(img) = self.tiles.media(&self.e, &l.asset, tick) {
                            crate::desktop::kit::picture(
                                &paint,
                                rect(x, lane.top(), w, lane.height()),
                                img.id(),
                            );
                        }
                        x += w;
                    }
                } else if l.kind == "image"
                    && r.width() > 140.
                    && body >= 18.
                    && let Some(img) = self.tiles.media(&self.e, &l.asset, 0)
                {
                    crate::desktop::kit::picture(p, area(r, 8., 2., 27., body - 4.), img.id());
                    inset = 41.;
                }
                let mut label_text = l.name.clone();
                if l.kind == "video" {
                    if l.speed != 1. {
                        label_text = format!("{}×    {label_text}", value_str(l.speed));
                    }
                    if l.ramp().is_some() {
                        label_text = format!("Speed curve    {label_text}");
                    }
                    if l.repeat {
                        label_text.push_str("    •    Loop");
                    }
                }
                let caption = area(
                    r,
                    inset,
                    1.,
                    r.width() - inset - 8.,
                    if picture { (image_h - 1.).min(20.) } else { body },
                );
                let text = ellipsis(p, &label_text, 12., caption.width());
                if l.kind == "video" {
                    fill(
                        p,
                        area(
                            caption,
                            -5.,
                            0.,
                            (caption.width() + 10.).min(measure(p, &text, 12.) + 10.),
                            caption.height(),
                        ),
                        Color::from_black_alpha(195),
                    );
                }
                label(
                    p,
                    caption,
                    &text,
                    12.,
                    if l.kind == "video" {
                        Color::WHITE
                    } else if selected {
                        c.teal
                    } else {
                        c.ink
                    },
                );
            }
        }
        if has_keys {
            fill(
                p,
                area(r, 0., r.height() - 9., r.width(), 9.),
                c.theme(0xf5f6f8, 0x16181c),
            );
        }
        let focused = selected || hot || active_drag;
        let grip = (r.width() * 0.2).min(if sound {
            4.
        } else if focused {
            5.
        } else {
            2.
        });
        if selected && (picture || trimmed) {
            border(p, r, c.edge);
        }
        fill(
            p,
            area(r, 0., 0., r.width(), if selected { 2. } else { 1. }),
            tone,
        );
        if selected {
            hline(p, r, r.bottom() - 1., tone);
        }
        if full.left() >= a.r.left() - 0.1 {
            fill(p, area(r, 0., 0., grip, r.height()), tone);
        }
        if full.right() <= a.r.right() + 0.1 {
            fill(p, area(r, r.width() - grip, 0., grip, r.height()), tone);
        }
        self.joins(p, sc, l, row.lane(a.r), a, cuts);
    }
    pub(super) fn draw_clip(
        &mut self,
        ui: &mut Ui,
        row: &Row,
        sc: &Source,
        a: Axis,
        cuts: &[Cut],
        hand: &mut clock::Hand,
    ) {
        let p = ui.painter();
        let c = self.kit.colors;
        let track = row.lane(a.r);
        let mut markers = p.clone();
        markers.set_clip_rect(a.r.expand2(vec2(7., 0.)));
        if matches!(row.kind, Target::Group(_)) {
            fill(p, area(track, 0., 10., track.width(), 2.), c.line);
        }
        if let Some((key, children)) = row.kind.group_rows(sc, self.e.focus.time) {
            let marks = self.tracks.marks.merged(key, &children);
            let y = track.center().y;
            let mut last = f32::NEG_INFINITY;
            let start = a.time(a.r.left() - 6.);
            let end = a.time(a.r.right() + 6.);
            for &time in marks
                .iter()
                .skip(marks.partition_point(|&t| t < start))
                .take_while(|&&t| t <= end)
            {
                let live = self.e.focus.time == time;
                let x = a.x(time);
                if !live && x < last + 4. {
                    continue;
                }
                if live {
                    hand.protect(y, 3.);
                    draw_diamond(&markers, pos2(x, y), 4.5, c.base, true)
                }
                draw_diamond(
                    &markers,
                    pos2(x, y),
                    2.95,
                    if live { c.ink } else { c.secondary },
                    true,
                );
                last = x;
            }
            return;
        }
        let Some(id) = row.kind.layer_id() else { return };
        let Some(l) = sc.layers.iter().find(|l| l.id == id) else {
            return;
        };
        let color = c.track_tint(l);
        let f = self.e.focus.time;
        let row_channel = match &row.kind {
            Target::Object(_) => {
                self.layer_face(ui, row, sc, a, l, cuts);
                None
            }
            Target::Section(_) => None,
            Target::Channel(_, k) => {
                let on = self.e.focus.primary() == id && self.e.focus.channel == *k;
                if on {
                    fill(
                        p,
                        area(track, 0., 0., track.width(), track.height() - 1.),
                        c.base.lerp_to_gamma(color, 0.12),
                    );
                }
                Some(k.as_str())
            }
            _ => return,
        };
        let mut last = f32::NEG_INFINITY;
        let mut key_marks = egui::Mesh::default();
        let selected_times = row.kind.selected(&l.id, &self.e.focus.keys);
        let marks = self.tracks.marks.times(l, &row.kind);
        let start = a.time(a.r.left() - 5.);
        let end = a.time(a.r.right() + 5.);
        for &time in marks
            .iter()
            .skip(marks.partition_point(|&f| f < start))
            .take_while(|&&f| f <= end)
        {
            let x = a.x(time);
            let picked = selected_times.contains(&time);
            let summary = row_channel.is_none();
            let live = f == time;
            let spacing = if summary { 4. } else { 3. };
            if !picked && !live && (x < last + spacing || x < a.r.left() - 3. || x > a.r.right() + 3.) {
                continue;
            }
            last = x;
            let at = pos2(x, row.marker_y(l));
            let side = match (summary, picked) {
                (true, true) => 9.,
                (true, false) => 5.,
                (false, true) => 11.,
                (false, false) => 8.,
            };
            if live {
                hand.protect(at.y, side * std::f32::consts::FRAC_1_SQRT_2);
            }
            if picked || live {
                key_square(&mut key_marks, at, side + 3., c.base);
            }
            key_square(
                &mut key_marks,
                at,
                side,
                if picked {
                    c.edge
                } else if live {
                    c.theme(0x17191e, 0xffffff)
                } else if summary {
                    c.theme(0x424959, 0xd4d9e4)
                } else {
                    color
                },
            );
        }
        if !key_marks.vertices.is_empty() {
            markers.add(key_marks);
        }
    }
}
