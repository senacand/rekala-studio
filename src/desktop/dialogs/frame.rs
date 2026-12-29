// SPDX-License-Identifier: MPL-2.0
//! Shared modal chrome. Use a stable ID per level so an open picker
//! cannot inherit focus or size from the parent it covers.
use super::*;

impl Dialog {
    fn offset(&self, h: f32) -> f32 {
        let floating = |height| -0.04 * (h - height);
        let list = |height| -0.05 * (h - height);
        match self {
            Self::SoundPicker(v) => list(v.height_in(h)),
            Self::Clip(v) => graph::offset(h, v.height(h)),
            Self::Beats(_) => floating(430.),
            Self::Captions(_) => floating(332.),
            Self::Curve(_) => graph::offset(h, easing::Curve::height(h)),
            Self::Scripts(v) => floating(v.height(h)),
            Self::Script(..) => floating(354.),
            Self::Recover => list(271.),
            Self::Review(_) => floating(proposal::Review::height(h)),
            Self::Package(_) => floating(packaging::Sheet::height(h)),
            Self::MediaIssues(_) => floating(issues::Sheet::height(h)),
            Self::Done(job) => floating(output::done_height(job)),
            Self::Mcp(v) => list(v.height_in(h)),
            Self::Shortcuts(v) => list(v.height_in(h)),
            Self::SceneShape(v) => list(v.height_in(h)),
            Self::Fonts(v) | Self::SourceOptions(v) => list(v.height_in(h)),
            Self::Palette(_) => -0.03 * (h - 538.),
            Self::Format(v) => list(v.height()),
            Self::Preferences(_) => floating(settings::Settings::height(h)),
            Self::Media(_) => floating(settings::Playback::height(h)),
            #[cfg(windows)]
            Self::Updates => floating(updates::HEIGHT),
            Self::About(_) => floating(350.),
            Self::Export(o) if o.sub_menu() => list(o.height()),
            Self::Export(o) => floating(o.height()),
            _ => self.prompt_height().map_or(0., list),
        }
    }
    pub(super) fn modal(&self, app: &App, ctx: &egui::Context) -> egui::Modal {
        let d = self;
        // One focus scope per dialog type and stack level. Localized
        // titles and the current project name do not identify controls.
        let mut id = egui::Id::unique(("settings", std::mem::discriminant(d), app.dialogs.len()));
        if let Dialog::Name(kind, _) = d {
            id = id.with(std::mem::discriminant(kind));
        }

        let offset = self.offset(ctx.content_rect().height());
        let curve = matches!(d, Dialog::Curve(_)) || matches!(d,Dialog::Clip(t) if t.is_ramp());

        let id = if let Dialog::Export(o) = d {
            id.with((o.sub_menu(), o.height() as u32))
        } else {
            id
        };
        let style = if matches!(d, Dialog::Name(Naming::Caption, _)) {
            ModalStyle::Borderless
        } else if curve {
            ModalStyle::Graph
        } else {
            ModalStyle::Dialog
        };
        app.kit.modal(id, offset, style)
    }
}
