// SPDX-License-Identifier: MPL-2.0
//! Context commands for an existing transition. The clicked edge and the
//! document revision stay attached while a submenu is open. A concurrent
//! edit through MCP must never redirect a command to a different clip.
use super::*;
use rekala_studio::audio::edges;

#[derive(Clone, PartialEq)]
pub(in crate::desktop) struct JoinEdit {
    key: Handle,
    epoch: u64,
    revision: u64,
    edit: Edit,
}

#[derive(Clone, PartialEq)]
enum Edit {
    Inspect,
    Duration(i32),
    Align(i32),
    Ease,
    Curve(&'static str),
    Style(String),
    OneSide(bool),
    Overlap,
    Browse,
    Remove,
}

fn section(title: &str, children: Vec<Entry>) -> Entry {
    let icon = match title {
        "Quick duration" => Icon::Trim,
        "Curve" => Icon::Volume,
        "Alignment" => Icon::Clock,
        _ => Icon::Transition,
    };
    Entry::new(icon, title, Action::More(title.into(), children))
}

impl Handle {
    // The mix window can be shorter than the saved crossfade when a clip
    // runs out of audio. Switching curve or alignment must keep the request.
    pub(super) fn duration(&self, sc: &Source, cut: &Cut) -> i32 {
        if self.sound
            && self.paired()
            && let Some(row) = sc.layer(&self.from)
        {
            return int(settings(row), "duration", cut.ticks()).clamp(1, animation::MAX_TICKS);
        }
        cut.ticks()
    }
    fn command(&self, e: &Editor, edit: Edit) -> Action {
        Action::EditJoin(Box::new(JoinEdit {
            key: self.clone(),
            epoch: e.epoch,
            revision: e.revision,
            edit,
        }))
    }

    fn styles(&self, e: &Editor, cut: &Cut) -> Vec<Entry> {
        let make = |icon, name: &str, edit| Entry::new(icon, name, self.command(e, edit));
        let mut styles: Vec<_> = e
            .lib
            .all("transitions")
            .iter()
            .filter(|v| s(v, "id") != "cut")
            .map(|v| {
                let id = s(v, "id");
                make(
                    if cut.kind == id {
                        Icon::Check
                    } else {
                        Icon::Transition
                    },
                    s(v, "name"),
                    Edit::Style(id.into()),
                )
                .info("Built in", s(v, "category"))
            })
            .collect();
        for v in e
            .project
            .assets
            .iter()
            .filter(|v| s(v, "scriptType") == "transition")
        {
            let id = s(v, "id");
            styles.push(
                make(
                    if cut.asset_id == id {
                        Icon::Check
                    } else {
                        Icon::Script
                    },
                    s(v, "name"),
                    Edit::Style(id.into()),
                )
                .info("Project", "Custom transition"),
            );
        }

        styles
    }
    fn options(&self, e: &Editor, sc: &Source, cut: &Cut) -> Vec<Entry> {
        let make = |icon, name: &str, edit| Entry::new(icon, name, self.command(e, edit));
        let length = self.duration(sc, cut);
        let cuts = if self.sound { Vec::new() } else { e.project.cuts() };
        let limit = |align| {
            if self.sound {
                edges::limit(sc, cut)
            } else {
                sc.transition_limit(&Cut { align, ..cut.clone() }, &cuts)
            }
        };
        let span = |n: i32| format!("{} s", value_str(f64::from(n) / 60.));
        let mut menu = vec![
            make(Icon::Clock, "Duration and settings…", Edit::Inspect)
                .info("Timing", format!("{}  ·  {length}f", span(length))),
        ];
        let max = limit(cut.align);
        let quick: Vec<_> = [6, 12, 15, 24, 30, 45, 60, 90, 120]
            .into_iter()
            .filter(|n| *n <= max)
            .map(|n| {
                make(
                    if length == n { Icon::Check } else { Icon::Clock },
                    &span(n),
                    Edit::Duration(n),
                )
                .info("Duration", format!("{n} frames"))
            })
            .collect();
        if !quick.is_empty() {
            menu.push(section("Quick duration", quick).info("Timing", span(length)));
        }
        if self.paired() {
            let mut options = Vec::new();
            for (align, label) in [(-1, "End at cut"), (0, "Center on cut"), (1, "Start at cut")] {
                let n = if self.sound {
                    length
                } else {
                    length.min(limit(align))
                };
                if n < 2 && !self.sound {
                    continue;
                }
                let note = if self.sound {
                    "Limited by available source audio".to_string()
                } else if n == length {
                    format!("{n} frames")
                } else {
                    format!("Shorten to {n} frames to fit")
                };
                options.push(
                    make(
                        if align == cut.align {
                            Icon::Check
                        } else {
                            Icon::Clock
                        },
                        label,
                        Edit::Align(align),
                    )
                    .info("Alignment", note),
                );
            }
            if !options.is_empty() {
                menu.push(section("Alignment", options).info(
                    "Timing",
                    match cut.align {
                        -1 => "End at cut",
                        1 => "Start at cut",
                        _ => "Center on cut",
                    },
                ));
            }
        }
        if self.sound {
            let choices = audio::CURVES
                .iter()
                .filter(|(id, _)| self.paired() || *id != "dip")
                .map(|&(id, name)| {
                    make(
                        if id == cut.kind { Icon::Check } else { Icon::Volume },
                        name,
                        Edit::Curve(id),
                    )
                })
                .collect();
            let current = audio::CURVES
                .iter()
                .find(|(id, _)| *id == cut.kind)
                .map_or("Fade", |a| a.1);
            menu.push(section("Curve", choices).info("Audio", current));
            if self.paired()
                && let (Some(a), Some(b)) = (sc.layer(&self.from), sc.layer(&self.to))
            {
                let shift = length - (a.end() - b.start);
                if b.kind == "audio" && s(settings(b), "link").is_empty() && length < max && shift > 0 {
                    menu.push(
                        make(Icon::Transition, "Overlap incoming audio", Edit::Overlap)
                            .info("Audio", format!("Move {} earlier by {}", b.name, span(shift))),
                    );
                }
                menu.push(
                    make(Icon::Out, "Fade out only…", Edit::OneSide(false)).info("Single side", &a.name),
                );
                menu.push(make(Icon::In, "Fade in only…", Edit::OneSide(true)).info("Single side", &b.name));
            }
        } else {
            menu.push(
                make(
                    if cut.smooth { Icon::Check } else { Icon::Sliders },
                    "Smooth easing",
                    Edit::Ease,
                )
                .info("Timing", if cut.smooth { "On" } else { "Linear" }),
            );
            let styles = self.styles(e, cut);
            if !styles.is_empty() {
                menu.push(section("Choose style", styles).info("Style", self.caption(cut, e)));
            }
        }
        menu.push(
            make(
                if self.sound {
                    Icon::Volume
                } else {
                    Icon::Transition
                },
                if self.sound {
                    "Browse audio transitions…"
                } else {
                    "Browse transitions…"
                },
                Edit::Browse,
            )
            .info("Library", "Preview and apply a different transition"),
        );
        menu.push(
            Entry::new(
                Icon::Trash,
                if self.sound && !self.paired() {
                    "Remove fade"
                } else {
                    "Remove transition"
                },
                self.command(e, Edit::Remove),
            )
            .info("Edit", "Keep the clips in place"),
        );
        menu
    }
}
impl App {
    /// Enumerate the actual start/end candidates only on demand. A busy
    /// composition can have dozens of layers crossing the same boundary.
    pub(in crate::desktop) fn boundary_menu(
        &mut self,
        at: Pos2,
        edge: Option<(String, String)>,
    ) -> Result<()> {
        let sc = self.e.scene()?;
        let l = self.e.current().context("Select a canvas layer")?;
        l.editable()?;
        ensure!(l.canvas(), "Choose a canvas layer or camera output");
        if let Some((from, to)) = edge {
            let mut choice = Cut {
                outgoing: from,
                incoming: to,
                ..Default::default()
            };
            ensure!(choice.includes(&l.id), "The selected layer changed");
            sc.boundary(&choice)?;
            let key = Handle::from_cut(sc, &choice, false);
            let (title, rows) = if let Some(existing) = key.locate(&self.e.project) {
                (
                    key.caption(&existing, &self.e),
                    key.options(&self.e, sc, &existing),
                )
            } else {
                let max = sc.transition_limit(&choice, &self.e.project.cuts());
                ensure!(
                    max >= 2,
                    "Shorten the transition at the other end or extend the layer first."
                );
                let length = self.browser.transition_ticks.min(max);
                choice.anchor(sc, length)?;
                let label = if key.paired() {
                    "Cross dissolve"
                } else if key.from.is_empty() {
                    "Fade in"
                } else {
                    "Fade out"
                };
                let mut rows = vec![
                    Entry::new(
                        Icon::Transition,
                        label,
                        key.command(&self.e, Edit::Style("mix".into())),
                    )
                    .info("Apply", format!("{length} frames")),
                ];
                rows.push(
                    section("Choose style", key.styles(&self.e, &Cut::empty()))
                        .info("Style", format!("{length} frames")),
                );
                (format!("New transition  ·  {length}f"), rows)
            };
            self.show_menu(&title, at, rows);
            return Ok(());
        }
        let mut rows = Vec::new();
        let cuts = self.e.project.cuts();
        let mut add = |from: &str, to: &str, label: &str, group, icon| {
            let hint = cuts
                .iter()
                .find(|k| k.incoming == to && k.outgoing == from)
                .map(|cut| {
                    format!(
                        "{}  ·  {}f",
                        Handle::from_cut(sc, cut, false).caption(cut, &self.e),
                        cut.ticks()
                    )
                })
                .unwrap_or_else(|| "Choose a transition".into());
            let action = Action::Object(context::Item::ChooseBoundary(from.into(), to.into()));
            rows.push(Entry::new(icon, label, action).info(group, hint));
        };
        add("", &l.id, "Fade in…", "Start", Icon::In);
        add(&l.id, "", "Fade out…", "End", Icon::Out);
        for other in sc
            .layers
            .iter()
            .filter(|other| other.id != l.id && other.canvas() && !other.locked)
        {
            if other.start < l.start && l.start <= other.end() && other.end() < l.end() {
                add(
                    &other.id,
                    &l.id,
                    &format!("From {}…", other.name),
                    "Start",
                    Icon::Transition,
                );
            }
            if l.start < other.start && other.start <= l.end() && l.end() < other.end() {
                add(
                    &l.id,
                    &other.id,
                    &format!("To {}…", other.name),
                    "End",
                    Icon::Transition,
                );
            }
        }
        rows.push(
            Entry::new(
                Icon::Transition,
                "Browse transitions…",
                Action::Object(context::Item::BrowseTransitions),
            )
            .info("Library", "Preview styles and drag one onto a clip edge"),
        );
        self.show_menu("Transitions", at, rows);
        Ok(())
    }
    pub(in crate::desktop) fn show_join_menu(&mut self, origin: Pos2) {
        if let Some((key, cut)) = self.active_join()
            && let Some(sc) = self.e.active()
        {
            self.show_menu(
                if key.sound {
                    "Audio transition"
                } else {
                    "Transition"
                },
                origin,
                key.options(&self.e, sc, &cut),
            );
        }
    }

    pub(in crate::desktop) fn edit_join(&mut self, cmd: JoinEdit) -> Result<()> {
        let key = cmd.key;
        let active = self.tracks.selected_cut.as_ref() == Some(&key) && self.e.focus.selected.is_empty();
        let selected = self.e.focus.primary();
        let targeted = !key.sound && !selected.is_empty() && (key.from == selected || key.to == selected);
        ensure!(
            (active || targeted)
                && key.scene == self.e.focus.source
                && self.e.revision == cmd.revision
                && self.e.epoch == cmd.epoch,
            "The project changed. Right-click the transition again."
        );
        let Some(mut cut) = key.locate(&self.e.project) else {
            if targeted && let Edit::Style(id) = cmd.edit {
                let sc = self.e.scene()?;
                let mut choice = Cut {
                    outgoing: key.from,
                    incoming: key.to,
                    ..Default::default()
                };
                choice.anchor(
                    sc,
                    self.browser
                        .transition_ticks
                        .min(sc.transition_limit(&choice, &self.e.project.cuts())),
                )?;
                return self.apply_visual_transition(id, Some(choice));
            }
            bail!("The transition has changed. Choose the clip edge again.");
        };
        if !active {
            self.e.focus.select(Vec::new());
            self.tracks.selected_cut = Some(key.clone());
            self.fields.project = None;
            self.fields.asset = None;
        }
        let sc = self.e.scene()?;
        let mut len = key.duration(sc, &cut);
        match cmd.edit {
            Edit::Inspect if key.sound => return self.fade_settings(&key, None),
            Edit::Inspect => {
                self.panels.show_inspector();
                self.tracks.focus_duration = Some(key);
                return Ok(());
            }
            Edit::OneSide(head) => return self.fade_settings(&key, Some(head)),
            Edit::Browse => {
                self.panels.maximized = false;
                self.dispatch(Action::Browse(Tab::Effects))?;
                if key.sound {
                    self.browser.browse_audio();
                } else {
                    self.browser.browse_transitions();
                }
                return Ok(());
            }
            Edit::Remove => return self.remove_join(),
            Edit::Duration(n) => len = n,
            Edit::Align(bias) => {
                cut.align = bias;
                if !key.sound {
                    len = len.min(sc.transition_limit(&cut, &self.e.project.cuts()));
                }
            }
            Edit::Curve(id) => cut.kind = id.into(),
            Edit::Ease => cut.smooth = !cut.smooth,
            Edit::Style(id) => {
                if cut.kind == id || cut.asset_id == id {
                    return Ok(());
                }
                return self.apply_visual_transition(id, Some(cut));
            }
            Edit::Overlap => {
                return self.e.edit("Overlap incoming audio", |p, _, _| {
                    p.sound_transition(
                        &key.scene,
                        &key.from,
                        &key.to,
                        rekala_studio::clips::Fade {
                            kind: if cut.kind == "dip" { "power" } else { &cut.kind },
                            ticks: len,
                            align: cut.align,
                            overlap: true,
                        },
                    )
                });
            }
        }
        self.e
            .edit("Edit transition", |p, _, lib| key.change(p, lib, cut, len))
    }

    pub(super) fn fade_settings(&mut self, key: &Handle, side: Option<bool>) -> Result<()> {
        let incoming = side.unwrap_or(key.from.is_empty());
        let id = if incoming { &key.to } else { &key.from };
        self.e.focus.select(vec![id.clone()]);
        self.tracks.selected_cut = None;
        self.dispatch(Action::Clip(if side.is_none() && key.paired() {
            Command::Cross(key.to.clone())
        } else {
            Command::Fade(incoming)
        }))
    }
}
