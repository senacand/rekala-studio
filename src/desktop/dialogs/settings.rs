// SPDX-License-Identifier: MPL-2.0
//! Drafts belong to their dialog. Changing a choice must not change the
//! editor, start a decoder or write preferences before Apply.
use super::super::sheet::Form;
use super::*;

pub(in crate::desktop) struct Settings {
    decode: bool,
    encode: bool,
    wrap: bool,
    light: bool,
    indicator: bool,
    link_video: bool,
    #[cfg(windows)]
    updates: updates::Mode,
    #[cfg(windows)]
    portable: bool,
}
impl Settings {
    pub(in crate::desktop) fn new(app: &App) -> Self {
        Self {
            decode: app.prefs.hw_decode,
            encode: app.prefs.encoder != "CPU",
            wrap: app.prefs.wrap_values,
            light: app.e.theme_light,
            indicator: app.e.mcp_visible,
            #[cfg(windows)]
            updates: app.prefs.updates,
            #[cfg(windows)]
            portable: app.updates.portable(),
            link_video: app.e.video_import == media::VideoImport::Link,
        }
    }
}

/// Preferences are drafts. Inserting a row changes both layout and the
/// modal's measured height, without changing the IDs of other controls.
#[derive(Clone, Copy, Debug, Hash)]
enum Preference {
    Import,
    Decode,
    Encode,
    Wrap,
    Light,
    Indicator,
    #[cfg(windows)]
    Updates,
}

const PREFERENCES: SettingsPage<'static, Preference, { 8 + cfg!(windows) as usize }> = SettingsPage::new(
    "Preferences",
    Icon::Sliders,
    [
        Setting::section("VIDEO"),
        Setting::new(Preference::Import, "New video imports")
            .note("Link keeps footage in place. Copy stores a separate file in the project folder."),
        Setting::new(Preference::Decode, "Preview decoding")
            .note("Automatic uses supported hardware for video previews and falls back to the CPU."),
        Setting::new(Preference::Encode, "H.264 export")
            .note("Automatic checks the selected size and rate. You can override this for any export."),
        Setting::section("EDITOR"),
        Setting::new(Preference::Wrap, "Number drags")
            .note("Wrap at the window edges to keep adjusting. Hold Shift for fine control."),
        Setting::new(Preference::Light, "Appearance")
            .note("These settings apply on this computer across projects."),
        Setting::new(Preference::Indicator, "MCP indicator")
            .note("Hiding the indicator keeps your connection active. Manage it from Help."),
        #[cfg(windows)]
        Setting::new(Preference::Updates, "App updates")
            .note("Check daily or choose Manual to check from Help. You decide when to restart."),
    ],
);

impl Settings {
    pub(super) fn height(h: f32) -> f32 {
        PREFERENCES.height_in(h)
    }
    pub(super) fn panel(&mut self, ui: &mut Ui, kit: &Kit, close: &mut bool) -> bool {
        let form = PREFERENCES.show(ui, kit, close, |ui, r, option| {
            let (value, on, off) = match option {
                Preference::Import => (&mut self.link_video, "Link original", "Copy to project"),
                Preference::Decode => (&mut self.decode, "Automatic", "CPU"),
                Preference::Encode => (&mut self.encode, "Automatic", "CPU"),
                Preference::Wrap => (&mut self.wrap, "Wrap cursor", "Stop at edge"),
                Preference::Light => (&mut self.light, "Light", "Dark"),
                Preference::Indicator => (&mut self.indicator, "Show", "Hide"),
                #[cfg(windows)]
                Preference::Updates => {
                    use updates::Mode::*;
                    let choices: &[_] = if self.portable {
                        &[(Notify, "Notify"), (Manual, "Manual")]
                    } else {
                        &[(Download, "Download"), (Notify, "Notify"), (Manual, "Manual")]
                    };
                    let mut choice = self.updates.display(self.portable);
                    kit.segmented(ui, r, option, choices, &mut choice);
                    self.updates.choose(self.portable, choice);
                    return;
                }
            };
            kit.segmented(ui, r, option, &[(true, on), (false, off)], value);
        });
        form.footer(
            ui,
            "Applies to this computer. Existing media stays in place.",
            form.c.secondary,
            "Apply",
            close,
        )
    }
    pub(super) fn apply(&self, app: &mut App) {
        app.prefs.hw_decode = self.decode;
        if !self.encode {
            app.prefs.encoder = "CPU".into()
        } else if app.prefs.encoder == "CPU" {
            app.prefs.encoder = "Auto".into()
        }
        app.prefs.wrap_values = self.wrap;
        app.e.theme_light = self.light;
        app.e.mcp_visible = self.indicator;
        app.prefs.copy_videos = !self.link_video;
        #[cfg(windows)]
        app.set_update_mode(self.updates);
        app.e.video_import = if self.link_video {
            media::VideoImport::Link
        } else {
            media::VideoImport::Copy
        };
        app.notify("Preferences saved on this computer", false);
    }
}
pub(in crate::desktop) struct Playback {
    volume: f32,
    rolling: bool,
    idle: bool,
    budget: CacheBudget,
    encoder: String,
    clear: bool,
}
impl Playback {
    pub(in crate::desktop) fn new(app: &App) -> Self {
        Self {
            volume: app.e.volume,
            rolling: app.preview.rolling,
            idle: app.preview.idle,
            budget: CacheBudget::from_gib(app.preview.disk_gib),
            encoder: app.prefs.encoder.clone(),
            clear: false,
        }
    }
}
#[derive(Clone, Copy, Debug, Hash)]
enum PlaybackField {
    Volume,
    Prepare,
    Budget,
    Encoder,
}

fn playback_page(device: &str) -> SettingsPage<'_, PlaybackField, 6> {
    use PlaybackField::*;
    SettingsPage::new(
        "Media settings",
        Icon::Sliders,
        [
            Setting::section("PLAYBACK"),
            Setting::new(Volume, "Preview volume")
                .width(353.)
                .note("Preview volume only changes what you hear in Rekala Studio."),
            Setting::new(Prepare, "Prepare frames").width(353.),
            Setting::new(Budget, "Pre-render cache").width(398.),
            Setting::section("DEFAULT VIDEO ENCODER"),
            Setting::new(Encoder, "").note(device),
        ],
    )
}

impl Playback {
    pub(super) fn height(h: f32) -> f32 {
        playback_page("").height_in(h)
    }
    pub(super) fn panel(&mut self, ui: &mut Ui, kit: &Kit, device: &str, close: &mut bool) -> bool {
        let c = kit.colors;
        let f = playback_page(device).show(ui, kit, close, |ui, r, item| match item {
            PlaybackField::Volume => {
                let w = (r.width() - 69.).max(1.);
                let bar = area(r, 0., 0., w, r.height());
                kit.slider(ui, bar, &mut self.volume, Slider::new(item, "Preview volume"));
                right(
                    ui.painter(),
                    area(r, w + 6., 2., 63., 26.),
                    &format!("{:.0}%", 100. * self.volume),
                    13.,
                    c.ink,
                );
            }
            PlaybackField::Prepare => {
                let w = (r.width() - 6.) * 0.5;
                for (x, flag, key, title) in [
                    (0., &mut self.rolling, "rolling", "While playing"),
                    (w + 6., &mut self.idle, "idle", "While paused"),
                ] {
                    if kit
                        .button(
                            ui,
                            area(r, x, 0., w, r.height()),
                            Button::new(key, title).selected(*flag),
                        )
                        .clicked()
                    {
                        *flag = !*flag;
                    }
                }
            }
            PlaybackField::Budget => {
                let mut row = ToolRow::new(r);
                let clear = row.tail(94., 4.);
                let cells = area(r, 0., 0., row.remaining(), r.height());
                for (gb, cell) in segments(cells, &CacheBudget::ALL, 4., |_| 1.) {
                    if kit
                        .button(
                            ui,
                            cell,
                            Button::new((item, gb.gib()), gb.label()).selected(self.budget == gb),
                        )
                        .clicked()
                    {
                        self.budget = gb;
                    }
                }
                if kit
                    .button(
                        ui,
                        clear,
                        Button::new("clear-cache", "Clear cache").selected(self.clear),
                    )
                    .clicked()
                {
                    self.clear = !self.clear;
                }
            }
            PlaybackField::Encoder => {
                for (encoder, cell) in segments(r, rekala_studio::export::ENCODERS, 7., |_| 1.) {
                    if kit
                        .button(
                            ui,
                            cell,
                            Button::new((item, encoder), encoder).selected(self.encoder == encoder),
                        )
                        .clicked()
                    {
                        self.encoder = encoder.to_owned();
                    }
                }
            }
        });
        f.footer(
            ui,
            if self.clear {
                "Apply to clear cached previews."
            } else {
                "You can choose another encoder for each export."
            },
            if self.clear { c.amber } else { c.secondary },
            "Apply",
            close,
        )
    }
    pub(super) fn apply(&self, app: &mut App) {
        app.e.set_volume(self.volume);
        if app.preview.rolling != self.rolling {
            app.preview.manage(CacheAction::Playing(self.rolling));
        }
        if app.preview.idle != self.idle {
            app.preview.manage(CacheAction::Idle(self.idle));
        }
        if self.budget.gib() != app.preview.disk_gib {
            app.preview.manage(CacheAction::Budget(self.budget));
        }
        if self.clear {
            app.preview.manage(CacheAction::Clear);
        }
        app.prefs.encoder.clone_from(&self.encoder);
    }
}
pub(super) fn about(ui: &mut Ui, kit: &Kit, copied: &mut bool, close: &mut bool) -> Result<()> {
    let f = Form::new(
        ui,
        kit,
        vec2(516., 350.),
        "About Rekala Studio",
        Icon::Info,
        close,
    );
    let c = f.c;
    kit.logo(&f.p, area(f.r, 101., 96., 314., 42.));
    let version = env!("CARGO_PKG_VERSION");
    center(
        &f.p,
        f.at(0., 149., 468., 25.),
        &format!("Version {version}"),
        14.,
        c.secondary,
    );
    center(
        &f.p,
        f.at(0., 201., 468., 25.),
        "Created by Rekala Studio Development Team",
        15.,
        c.ink,
    );
    center(
        &f.p,
        f.at(0., 229., 468., 25.),
        "Copyright © 2026",
        13.,
        c.secondary,
    );
    f.rule(281.);
    if kit
        .button(
            ui,
            f.at(0., 298., 140., 34.),
            Button::new("copy-version", if *copied { "Copied" } else { "Copy version" })
                .icon(Icon::Copy)
                .hint("Copy application and platform details"),
        )
        .clicked()
    {
        ui.ctx().copy_text(format!(
            "Rekala Studio {version} · wgpu 30 · {} {}",
            std::env::consts::OS,
            std::env::consts::ARCH
        ));
        *copied = true;
    }
    let notices = resources::folder("ThirdParty").join("Notices.txt");
    if notices.is_file()
        && kit
            .button(
                ui,
                f.at(148., 298., 183., 34.),
                Button::new("notices", "Third-party notices")
                    .icon(Icon::Open)
                    .hint("View the license information"),
            )
            .clicked()
    {
        actions::open_folder(&notices, None)?;
    }
    if kit
        .button(
            ui,
            f.at(365., 298., 103., 34.),
            Button::new("about-close", "Close").primary().large(),
        )
        .clicked()
    {
        *close = true
    }
    Ok(())
}

pub(in crate::desktop) fn error_details(
    ui: &mut Ui,
    kit: &Kit,
    message: &str,
    copied: &mut bool,
    close: &mut bool,
) {
    let f = Form::new(ui, kit, vec2(576., 370.), "Last error", Icon::Warn, close);
    let area = f.at(0., 76., 528., 204.);
    fill(&f.p, area, f.c.field);
    let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(area.shrink(12.)));
    rekala_ui::scroll_body("settings message").show(&mut inner, |ui| {
        ui.add(
            egui::Label::new(egui::RichText::new(message).font(font(14.)).color(f.c.ink))
                .wrap()
                .selectable(true),
        );
    });
    f.rule(296.);
    if kit
        .button(
            ui,
            f.at(0., 313., 148., 34.),
            Button::new("copy-notices", if *copied { "Copied" } else { "Copy details" })
                .icon(Icon::Copy)
                .hint("Copy the error message"),
        )
        .clicked()
    {
        ui.ctx().copy_text(message.to_owned());
        *copied = true;
    }
    if kit
        .button(
            ui,
            f.at(424., 313., 104., 34.),
            Button::new("notices-close", "Close"),
        )
        .clicked()
    {
        *close = true;
    }
}
