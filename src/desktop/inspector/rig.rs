// SPDX-License-Identifier: MPL-2.0
//! Bone channels and blendshapes share the regular keyframe/property editor.
//! Keep their search controls in view even on rigs with hundreds of channels.
use super::*;

#[derive(Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Filter {
    #[default]
    All,
    Animated,
    Modified,
}
#[derive(Default)]
pub(super) struct RigPanel {
    query: String,
    filter: Filter,
    opened: HashSet<usize>,
    initialized: bool,
    pub(super) selected: Option<usize>,
    browsing: bool,
    folded: bool,
}
impl RigPanel {
    pub(super) fn show(&mut self, j: usize) {
        self.query.clear();
        self.filter = Filter::All;
        self.initialized = true;
        self.opened.insert(j);
        self.selected = Some(j);
        self.browsing = false;
        self.folded = false;
    }
    fn matches(&self, p: &Property) -> bool {
        match self.filter {
            Filter::All => true,
            Filter::Animated => !p.track.keys.is_empty(),
            Filter::Modified => !p.track.keys.is_empty() || p.track.initial.abs() > 1e-7,
        }
    }
}
pub(in crate::desktop) fn joint(key: &str) -> Option<(usize, &str)> {
    let tail = key.strip_prefix('j').or_else(|| key.strip_prefix("bone"))?;
    let count = tail.bytes().take_while(u8::is_ascii_digit).count();
    Some((
        tail.get(..count)?.parse().ok()?,
        tail.get(count..)?.trim_start_matches('_'),
    ))
}
pub(super) fn axis(key: &str) -> Option<(&'static str, usize)> {
    match joint(key)?.1 {
        "rx" => Some(("Rotation", 0)),
        "ry" => Some(("Rotation", 1)),
        "rz" => Some(("Rotation", 2)),
        "x" => Some(("Position", 0)),
        "y" => Some(("Position", 1)),
        "z" => Some(("Position", 2)),
        _ => None,
    }
}
pub(in crate::desktop) fn display_name(raw: &str) -> &str {
    // Some exporters append an internal GUID to make otherwise shared names unique.
    raw.split_once('$')
        .filter(|(_, id)| {
            uuid::Uuid::parse_str(id).is_ok()
                || (id.len() >= 26
                    && id.bytes().all(|x| x == b'-' || x.is_ascii_hexdigit())
                    && id.matches('-').count() == 4)
        })
        .map_or(raw, |(name, _)| name)
}

struct Bone<'a> {
    index: usize,
    name: &'a str,
    keys: Vec<&'a str>,
    animated: bool,
    modified: bool,
}
fn group<'a>(layer: &'a Layer, names: &'a [serde_json::Value]) -> Vec<Bone<'a>> {
    let mut list: Vec<Bone<'_>> = Vec::new();
    let mut indices = HashMap::new();
    for key in &layer.order {
        let Some((index, _)) = joint(key) else { continue };
        let Some(prop) = layer.prop(key) else { continue };
        let slot = *indices.entry(index).or_insert_with(|| {
            let name = names
                .get(index)
                .and_then(|s| s.as_str())
                .unwrap_or_else(|| prop.label.split_once('·').map_or(key.as_str(), |(n, _)| n.trim()));
            list.push(Bone {
                index,
                name,
                keys: Vec::new(),
                animated: false,
                modified: false,
            });
            list.len() - 1
        });
        if let Some(row) = list.get_mut(slot) {
            row.keys.push(key);
            row.animated |= !prop.track.keys.is_empty();
            row.modified |= prop.track.initial.abs() > 1e-7;
        }
    }
    list
}

impl App {
    fn reset_bone(&mut self, l: &Layer, bone: &Bone<'_>) {
        let result = self.e.edit("Reset bone pose", |p, f, _| {
            let layer = p.source_mut(&f.source)?.layer_mut(&l.id)?;
            layer.editable()?;
            for k in &bone.keys {
                let channel = layer.prop_mut(k)?;
                if channel.at(f.time).abs() > 1e-7 {
                    channel.set(f.time, 0., false)?;
                }
            }
            Ok(())
        });
        self.finish(result);
    }
    fn active_joint(&mut self, ui: &mut Ui, viewport: Rect, l: &Layer, doc: &Project) {
        let names = doc.asset(&l.asset).map_or(&[][..], |a| arr(a, "joints"));
        let bones = group(l, names);
        let index = joint(&self.e.focus.channel)
            .map(|x| x.0)
            .or(self.fields.bones.selected);
        let Some(bone) = bones
            .iter()
            .find(|b| Some(b.index) == index)
            .or_else(|| bones.first())
        else {
            return;
        };
        self.fields.bones.selected = Some(bone.index);
        let c = self.kit.colors;
        let w = viewport.width();
        let button = area(viewport, 0., 0., w, 26.);
        let title = format!(
            "{}   /   Find…",
            ellipsis(ui.painter(), display_name(bone.name), 13., (w - 94.).max(12.))
        );
        if self
            .kit
            .button(
                ui,
                button,
                Button::new("armature-search", &title).hint("Search the armature"),
            )
            .clicked()
        {
            self.fields.bones.browsing = true;
            self.fields.bones.opened.clear();
            return;
        }
        let header = area(viewport, 0., 32., w, 28.);
        let shut = self.fields.bones.folded;
        let hit = click(ui, area(header, 0., 0., w - 29., 28.), ("Pose", &l.id))
            .on_hover_cursor(CursorIcon::PointingHand);
        self.kit.icon(
            ui.painter(),
            area(header, 0., 0., 17., 28.).center(),
            if shut { Icon::Right } else { Icon::Down },
            14.,
            c.secondary,
        );
        label(
            ui.painter(),
            area(header, 21., 0., w - 45., 28.),
            "Pose",
            13.,
            c.ink,
        );
        if hit.clicked() {
            self.fields.bones.folded = !shut;
        }
        if self
            .kit
            .button(
                ui,
                area(header, w - 28., 0., 27., 27.),
                Button::icon_only("reset-bone", Icon::Reset, "Reset this bone at the playhead")
                    .enabled(!l.locked),
            )
            .clicked()
        {
            self.reset_bone(l, bone);
        }
        if shut {
            return;
        }
        let body = area(viewport, 0., 65., w, (viewport.height() - 65.).max(0.));
        if body.height() < 4. {
            return;
        }
        ScrollPanel::new(("pose", &l.id, bone.index), body)
            .gap(metrics::GAP)
            .show(ui, |ui| {
                for k in &bone.keys {
                    let rect = full_row(ui, 28.);
                    self.property_in_view(ui, rect, l, k);
                }
            });
    }
    pub(super) fn rig_panel(&mut self, ui: &mut Ui, viewport: Rect, l: &Layer, doc: &Project) {
        let bones = self.fields.tab == InspectorPage::Bones;
        if bones && !self.fields.bones.browsing {
            self.active_joint(ui, viewport, l, doc);
            return;
        }
        let viewport = if bones {
            let back = area(viewport, 0., 0., viewport.width(), 26.);
            if self
                .kit
                .button(
                    ui,
                    back,
                    Button::new("close-pose", "Pose")
                        .icon(Icon::Back)
                        .hint("Return to the selected bone")
                        .flat(),
                )
                .clicked()
            {
                self.fields.bones.browsing = false;
            }
            area(
                viewport,
                0.,
                29.,
                viewport.width(),
                (viewport.height() - 29.).max(0.),
            )
        } else {
            viewport
        };
        let panel = if bones {
            &mut self.fields.bones
        } else {
            &mut self.fields.shapes
        };
        let c = self.kit.colors;
        let w = viewport.width();
        let search = area(viewport, 0., 1., w, 28.);
        fill(ui.painter(), search, c.field);
        self.kit.icon(
            ui.painter(),
            area(search, 5., 0., 17., 28.).center(),
            Icon::Search,
            15.,
            c.secondary,
        );
        text_box(
            ui,
            area(search, 23., 0., w - 49., 28.),
            ("find in rig", &l.id, bones),
            &mut panel.query,
            if bones { "Find a bone" } else { "Find a blendshape" },
        );
        if !panel.query.is_empty()
            && self
                .kit
                .button(
                    ui,
                    area(search, w - 25., 1., 24., 25.),
                    Button::icon_only("clear-armature", Icon::Close, "Clear search"),
                )
                .clicked()
        {
            panel.query.clear();
        }
        let third = (w - 4.) / 3.;
        for (i, (filter, title, hint)) in [
            (Filter::All, "All", "Every channel"),
            (Filter::Animated, "Keyed", "Has animation keys"),
            (
                Filter::Modified,
                "Modified",
                "Animated or changed from the rest pose",
            ),
        ]
        .into_iter()
        .enumerate()
        {
            if self
                .kit
                .button(
                    ui,
                    area(viewport, (third + 2.) * i as f32, 34., third, 25.),
                    Button::new(("filter-bone", i), title)
                        .hint(hint)
                        .selected(panel.filter == filter),
                )
                .clicked()
            {
                panel.filter = filter;
            }
        }
        let needle = panel.query.trim().to_lowercase();
        let mode = panel.filter;
        let body = area(viewport, 0., 64., w, (viewport.height() - 64.).max(0.));
        if body.height() < 4. {
            return;
        }
        ScrollPanel::new(("rig", &l.id, bones, mode, &needle), body)
            .gap(2.)
            .show(ui, |ui| {
                let mut count = 0usize;
                if bones {
                    let model = doc.asset(&l.asset);
                    let names = model.map_or(&[][..], |a| arr(a, "joints"));
                    let parents = model.map_or(&[][..], |a| arr(a, "parents"));
                    let list = group(l, names);
                    if !self.fields.bones.initialized {
                        let first = list.iter().find(|row| row.animated).or_else(|| list.first());
                        if let Some(bone) = first {
                            self.fields.bones.opened.insert(bone.index);
                        }
                        self.fields.bones.initialized = true;
                    }
                    for bone in &list {
                        if !needle.is_empty() && !bone.name.to_lowercase().contains(&needle) {
                            continue;
                        }
                        if mode != Filter::All
                            && !bone.animated
                            && (mode != Filter::Modified || !bone.modified)
                        {
                            continue;
                        }
                        count += 1;
                        let r = full_row(ui, 28.);
                        let w = r.width();
                        let open = self.fields.bones.opened.contains(&bone.index);
                        if ui.is_rect_visible(r) {
                            let focused =
                                joint(&self.e.focus.channel).is_some_and(|(ix, _)| ix == bone.index);
                            let hit = click(ui, area(r, 0., 0., w - 28., 28.), ("bone", &l.id, bone.index))
                                .on_hover_cursor(CursorIcon::PointingHand);
                            fill(
                                ui.painter(),
                                r,
                                if hit.hovered() {
                                    c.hover
                                } else if focused {
                                    c.active
                                } else {
                                    c.bar
                                },
                            );
                            self.kit.icon(
                                ui.painter(),
                                area(r, 4., 0., 16., 28.).center(),
                                if open { Icon::Down } else { Icon::Right },
                                14.,
                                c.secondary,
                            );
                            let title = area(r, 24., 0., (w - 74.).max(0.), 28.);
                            label(
                                ui.painter(),
                                title,
                                &ellipsis(ui.painter(), display_name(bone.name), 13., title.width()),
                                13.,
                                if focused { c.teal } else { c.ink },
                            );
                            if bone.animated {
                                draw_diamond(
                                    ui.painter(),
                                    pos2(r.right() - 37., r.center().y),
                                    4.,
                                    c.by_layer(l),
                                    true,
                                );
                            }
                            let parent = parents
                                .get(bone.index)
                                .and_then(|x| x.as_u64())
                                .and_then(|j| names.get(j as usize))
                                .and_then(|x| x.as_str());
                            let hint = parent.map_or_else(
                                || bone.name.to_owned(),
                                |n| format!("{}  /  {}", display_name(n), bone.name),
                            );
                            if hit.on_hover_text(hint).clicked() {
                                if ui
                                    .input(|i| i.pointer.interact_pos())
                                    .is_some_and(|pos| pos.x < r.left() + 24.)
                                {
                                    if !self.fields.bones.opened.remove(&bone.index) {
                                        self.fields.bones.opened.insert(bone.index);
                                    }
                                } else {
                                    self.choose_bone(bone.index, Transform::Rotate, true);
                                }
                            }
                            if self
                                .kit
                                .button(
                                    ui,
                                    area(r, w - 27., 1., 25., 26.),
                                    Button::icon_only(
                                        ("restore-bone", bone.index),
                                        Icon::Reset,
                                        "Restore this bone at the playhead",
                                    )
                                    .enabled(!l.locked),
                                )
                                .clicked()
                            {
                                self.reset_bone(l, bone);
                            }
                        }
                        if open {
                            for k in &bone.keys {
                                let rect = full_row(ui, 25.);
                                self.property_in_view(ui, area(rect, 8., 0., rect.width() - 8., 25.), l, k);
                            }
                        }
                    }
                } else {
                    for key in &l.order {
                        if !is_shape(key) {
                            continue;
                        }
                        let Some(prop) = l.prop(key) else { continue };
                        if !self.fields.shapes.matches(prop)
                            || (!needle.is_empty() && !prop.label.to_lowercase().contains(&needle))
                        {
                            continue;
                        }
                        count += 1;
                        let r = full_row(ui, 26.);
                        self.property_in_view(ui, r, l, key);
                    }
                }
                if count == 0 {
                    let r = full_row(ui, 40.);
                    center(
                        ui.painter(),
                        r,
                        if !needle.is_empty() {
                            "No matches"
                        } else if mode == Filter::Animated {
                            "No keyframes yet"
                        } else if mode == Filter::Modified {
                            "No changes yet"
                        } else if bones {
                            "No bones in this model"
                        } else {
                            "No blendshapes in this model"
                        },
                        13.,
                        c.secondary,
                    );
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exported_channels_are_grouped_by_full_bone_index() {
        assert_eq!(axis("j117rx"), Some(("Rotation", 0)));
        assert_eq!(joint("j11z"), Some((11, "z")));
        assert_eq!(joint("j1rx"), Some((1, "rx")));
        assert_eq!(joint("m1"), None);
        assert_eq!(joint("bone2_ry"), Some((2, "ry")));
        assert_eq!(joint("j💡"), None);
        assert_eq!(display_name("Arm$main"), "Arm$main");
        assert_eq!(display_name("Arm$9cb94cdc-f47d-4599-a082-31e8a3c464e8"), "Arm");
    }
}
