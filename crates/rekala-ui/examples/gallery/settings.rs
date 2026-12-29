// SPDX-License-Identifier: MPL-2.0
//! A complete small dialog. The view owns only a copy of its inputs.
//! The caller can discard the draft, or commit it as a single action.
use egui::{Context, Id};
use rekala_ui::{Icon, Kit, ModalStyle, Setting, SettingsPage, Slider, Switch};

#[derive(Clone, Copy)]
pub(super) struct Playback {
    pub enabled: bool,
    pub repeat: bool,
    pub duration: i32,
}

#[derive(Clone, Copy, Debug, Hash)]
enum Field {
    Enabled,
    Repeat,
    Duration,
}

pub(super) enum Decision {
    KeepEditing,
    Discard,
    Apply,
}

impl Playback {
    pub fn show(&mut self, ctx: &Context, kit: &Kit) -> Decision {
        let mut close = false;
        let reply = kit
            .modal(Id::unique("sample settings"), 0., ModalStyle::Dialog)
            .show(ctx, |ui| {
                let duration = format!("Duration  ·  {} frames", self.duration);
                let page = SettingsPage::new(
                    "Gallery settings",
                    Icon::Sliders,
                    [
                        Setting::section("PLAYBACK"),
                        Setting::new(Field::Enabled, "Play button")
                            .note("Disable the button to see its inactive state."),
                        Setting::new(Field::Repeat, "Loop"),
                        Setting::new(Field::Duration, &duration),
                    ],
                );
                let f = page.show(ui, kit, &mut close, |ui, cell, key| match key {
                    Field::Enabled => {
                        kit.segmented(
                            ui,
                            cell,
                            key,
                            &[(true, "Enabled"), (false, "Disabled")],
                            &mut self.enabled,
                        );
                    }
                    Field::Repeat => {
                        if kit
                            .switch(ui, cell, Switch::new(key, "Loop", self.repeat))
                            .clicked()
                        {
                            self.repeat = !self.repeat;
                        }
                    }
                    Field::Duration => {
                        let mut value = (self.duration - 1) as f32 / 3599.;
                        if kit
                            .slider(ui, cell, &mut value, Slider::new(key, "Duration"))
                            .changed()
                        {
                            self.duration = 1 + (value * 3599.).round() as i32;
                        }
                    }
                });
                f.footer(
                    ui,
                    "Changes apply to the gallery only.",
                    f.c.secondary,
                    "Apply",
                    &mut close,
                )
            });
        if reply.inner {
            Decision::Apply
        } else if close || reply.should_close() {
            Decision::Discard
        } else {
            Decision::KeepEditing
        }
    }
}
