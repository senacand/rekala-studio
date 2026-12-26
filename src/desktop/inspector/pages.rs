// SPDX-License-Identifier: MPL-2.0
//! A page owns its width and availability. Selecting a camera page
//! restores its most recent channel without changing the other page.
use super::*;

fn width(page: InspectorPage, model: bool) -> f32 {
    if !model {
        return 1.;
    }
    match page {
        InspectorPage::Transform | InspectorPage::Materials => 29.,
        InspectorPage::Bones => 19.,
        _ => 23.,
    }
}

impl App {
    pub(super) fn inspector_pages(&mut self, ui: &mut Ui, inner: Rect, l: &Layer) -> f32 {
        let tabs = InspectorPage::tabs(l);
        let w = inner.width();
        let mut y = 0.;
        if let Some(&first) = tabs.first() {
            if !tabs.contains(&self.fields.tab) || !self.fields.tab.enabled(l) {
                self.fields.tab = if l.kind == "camera" && self.e.focus.workspace == Workspace::Canvas {
                    InspectorPage::Output
                } else {
                    first
                };
            }
            if l.kind == "camera" {
                let key = self.e.focus.channel.as_str();
                if let Some(prop) = l
                    .prop(key)
                    .filter(|_| !matches!(key, "enabled" | "backgroundMode"))
                {
                    let tab = channel(l, key).0;
                    let index = tab.camera_slot();
                    if !prop.track.id.is_empty() {
                        self.fields.camera_channels[index] = key.to_owned();
                    }
                }
            }

            let model = l.kind == "model";
            let (inset, gap, right, height) = match l.kind.as_str() {
                "model" => (0., 3., 0., 27.),
                "camera" => (0., 4., 0., 26.),
                "text" => (-4., 2., -2., 27.),
                _ => (0., 2., 2., 27.),
            };
            let bounds = area(inner, inset, 0., w - inset - right, height);
            for (page, mut cell) in segments(bounds, tabs, gap, move |page| width(page, model)) {
                if model {
                    cell.min.x = bounds.left() + (cell.left() - bounds.left()).round();
                    cell.max.x = bounds.left() + (cell.right() - bounds.left()).round();
                }

                let icon = match page {
                    InspectorPage::Camera => Icon::Shot,
                    InspectorPage::Output => Icon::Canvas,
                    _ => Icon::Blank,
                };
                if self
                    .kit
                    .button(
                        ui,
                        cell,
                        Button::new(("page", page), page.label())
                            .icon(icon)
                            .tab(page == self.fields.tab)
                            .enabled(page.enabled(l))
                            .compact(),
                    )
                    .clicked()
                {
                    self.activate_page(l, page);
                }
            }
            y += match l.kind.as_str() {
                "model" | "text" => 33.,
                "camera" => 31.,
                _ => 32.,
            };
        } else if l.kind == "audio" {
            self.fields.tab = InspectorPage::Audio;
        } else if l.kind == "video"
            && matches!(self.fields.tab, InspectorPage::Tracking | InspectorPage::Speed)
        {
            if self
                .kit
                .button(
                    ui,
                    area(inner, 0., y, w, 26.),
                    Button::new("back-clip", "Clip properties")
                        .icon(Icon::Back)
                        .hint("Return to the clip")
                        .flat(),
                )
                .clicked()
            {
                self.fields.tab = InspectorPage::Layer;
            }
            y += 31.;
        } else if matches!(l.kind.as_str(), "scene" | "video") {
            if self.fields.tab == InspectorPage::Audio {
                self.fields.disclosures.set(&l.kind, Group::Audio, true);
            }
            self.fields.tab = InspectorPage::Layer;
        } else {
            self.fields.tab = InspectorPage::General;
        }

        y
    }

    fn activate_page(&mut self, l: &Layer, page: InspectorPage) {
        self.fields.tab = page;
        if l.kind == "camera" {
            let last = &self.fields.camera_channels[page.camera_slot()];
            let key = l.prop(last).map(|_| last).or_else(|| {
                l.order
                    .iter()
                    .find(|k| !matches!(k.as_str(), "enabled" | "backgroundMode") && channel(l, k).0 == page)
            });
            if let Some(key) = key {
                self.e.focus.channel = key.clone();
                self.e.focus.keys.clear();
                self.tracks.reveal_property(l, key);
                self.fields.scroll = Some(key.clone());
            }
        }
        if l.kind == "model" {
            if page == InspectorPage::Bones {
                let j = self.fields.bones.selected.unwrap_or(0);
                self.choose_bone(j, Transform::Rotate, true);
            } else if rig::joint(&self.e.focus.channel).is_some() {
                self.e.focus.channel = if page == InspectorPage::Shapes {
                    "m0".into()
                } else {
                    "x".into()
                };
                self.e.focus.keys.clear();
                self.canvas.mode = Transform::Move;
            }
        }
    }

    pub(super) fn select_inspected_layer(&mut self, l: &Layer) {
        if self.fields.object != l.id {
            if l.id != self.canvas.pin_layer {
                self.canvas.pin.clear();
                self.canvas.pin_layer.clear();
            }
            if !self.fields.object.is_empty() {
                self.fields.tab = InspectorPage::General;
            }
            self.fields.object = l.id.clone();
            self.fields.slot.clear();
            self.fields.camera_channels = Default::default();
            self.fields.grade = Default::default();
            self.fields.bones = Default::default();
            self.fields.shapes = Default::default();
        }
        if let Some((id, key)) = self.fields.reveal.take()
            && id == l.id
            && l.prop(&key).is_some()
        {
            let (tab, section) = channel(l, &key);
            self.fields.disclosures.set(&l.kind, section, true);
            self.fields.tab = tab;
            self.fields.scroll = Some(key.clone());
            self.fields.grade.reveal(&key);
            if tab == InspectorPage::Materials
                && let Some(prop) = l.prop(&key)
            {
                self.fields.slot = s(&prop.meta, "slot").to_string();
            }
            self.fields.shapes = Default::default();
            if let Some((j, _)) = rig::joint(&key) {
                self.fields.bones.show(j);
            }
        }
    }
}
