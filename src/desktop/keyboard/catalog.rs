// SPDX-License-Identifier: MPL-2.0
//! The desktop keymap. The first chord is the preferred menu hint. Change
//! a key here once for dispatch, F1 and every menu that uses the action.
use super::{Binding, Chord, Endpoint, Scope};
use crate::desktop::{Action::*, NoteAction, Tab, timing::Command as Time};
use eframe::egui::Key;
use rekala_studio::{construct::kinds, timeline::Edge, viewport::TOOL_KEYS};
use std::sync::LazyLock;

pub(super) static BINDINGS: LazyLock<Vec<Binding>> = LazyLock::new(|| {
    use Chord as C;
    use Key as K;
    let file = Binding::group("File");
    let edit = Binding::group("Edit");
    let timeline = Binding::group("Timeline");
    let view = Binding::group("Viewer");
    let app = Binding::group("Application");
    let create = Binding::group("Add");
    let world = Binding::group("3D");
    let canvas = Binding::group("Canvas");

    let mut bindings = vec![
        file(C::ctrl(K::N), "New project", New),
        file(C::ctrl(K::O), "Open project", Open),
        file(C::ctrl(K::S), "Save", Save),
        file(C::ctrl(K::W), "Close project", Close),
        file(C::ctrl(K::I), "Import media", Import),
        file(C::ctrl(K::E), "Export video", Export),
        edit(C::ctrl(K::Z), "Undo", Undo).repeating(),
        edit(C::ctrl(K::Y), "Redo", Redo)
            .alias(C::ctrl_shift(K::Z))
            .repeating(),
        edit(C::ctrl(K::C), "Copy layers or selected keys", Copy),
        edit(C::ctrl(K::X), "Cut layers or selected keys", Cut),
        edit(C::ctrl(K::V), "Paste at playhead", Paste),
        edit(C::ctrl_shift(K::V), "Paste at original time", PasteOriginal),
        edit(C::ctrl(K::A), "Select all", SelectAll),
        edit(C::ctrl(K::D), "Duplicate", Duplicate),
        edit(C::plain(K::Delete), "Delete selection", Delete).alias(C::plain(K::Backspace)),
        edit(C::shift(K::F10), "Selection actions", SelectionActions).when(Scope::Selected),
        edit(C::plain(K::F2), "Rename", EditName),
        edit(C::ctrl(K::G), "Group in folder", Group),
        edit(C::ctrl_shift(K::G), "Remove from folder", Ungroup),
        edit(C::ctrl(K::F), "Find in timeline", Find),
        create(C::ctrl(K::T), "Add text", Add(kinds::TEXT)),
        create(C::shift(K::A), "Add object", AddMenu("all")).when(Scope::Editing),
        create(
            C::shift(K::A),
            "Start a scene in an empty project",
            NewSource(false),
        )
        .when(Scope::Overview),
        timeline(C::plain(K::Space), "Play or pause", Play),
        timeline(C::ctrl(K::B), "Split selection", Split).alias(C::ctrl(K::K)),
        timeline(
            C::ctrl_shift(K::B),
            "Split all clips at playhead",
            Timing(Time::SplitAll),
        )
        .alias(C::ctrl_shift(K::K)),
        timeline(C::plain(K::C), "Scissors", Scissors),
        timeline(C::plain(K::K), "Toggle keyframe", ToggleKey),
        timeline(C::plain(K::B), "Toggle beat marker", Timing(Time::ToggleBeat)).when(Scope::Beat),
        timeline(C::shift(K::Home), "First frame", Start),
        timeline(C::plain(K::End), "Last frame", End),
        timeline(C::ctrl(K::J), "Go to time", Timing(Time::Jump)),
        timeline(C::plain(K::N), "Snapping", Timing(Time::Snap)),
        timeline(C::plain(K::I), "Set range start", Range(true)),
        timeline(C::plain(K::O), "Set range end", Range(false)),
        timeline(C::alt(K::X), "Clear in and out", ResetRange),
        timeline(C::plain(K::M), "Pin this frame", Marker(NoteAction::Pin)),
        timeline(C::shift(K::M), "Review pins", Timing(Time::Notes)),
        timeline(C::plain(K::Enter), "Open selected Scene or Set", Enter).when(Scope::OpenSource),
        timeline(C::shift(K::Enter), "Start or stop pre-render", PreRender),
        timeline(
            C::plain(K::Enter),
            "Pre-render with no source selected",
            PreRender,
        )
        .when(Scope::PreRender),
        timeline(C::plain(K::ArrowUp), "Previous edit", Timing(Time::LeftCut)).repeating(),
        timeline(C::plain(K::ArrowDown), "Next edit", Timing(Time::RightCut)).repeating(),
        timeline(C::shift(K::ArrowUp), "Previous beat", Timing(Time::PreviousBeat)).repeating(),
        timeline(C::shift(K::ArrowDown), "Next beat", Timing(Time::NextBeat)).repeating(),
        timeline(C::plain(K::Backslash), "Fit timeline", Timing(Time::Fit)),
        timeline(C::plain(K::Plus), "Zoom in", Timing(Time::ZoomBy(4. / 3.)))
            .alias(C::plain(K::Equals))
            .alias(C::shift(K::Equals))
            .alias(C::shift(K::Plus))
            .repeating(),
        timeline(C::plain(K::Minus), "Zoom out", Timing(Time::ZoomBy(0.75))).repeating(),
        Binding::new(
            "Timeline",
            C::plain(K::ArrowLeft),
            "Previous frame",
            Endpoint::Step(-1),
        )
        .repeating(),
        Binding::new(
            "Timeline",
            C::plain(K::ArrowRight),
            "Next frame",
            Endpoint::Step(1),
        )
        .repeating(),
        Binding::new(
            "Timeline",
            C::shift(K::ArrowLeft),
            "Back 10 frames",
            Endpoint::Step(-10),
        )
        .repeating(),
        Binding::new(
            "Timeline",
            C::shift(K::ArrowRight),
            "Forward 10 frames",
            Endpoint::Step(10),
        )
        .repeating(),
        Binding::new(
            "Timeline",
            C::plain(K::U),
            "Animated properties",
            Endpoint::Reveal,
        ),
        canvas(C::plain(K::Q), "Trim start to playhead", Trim(Edge::Left)).when(Scope::Canvas),
        canvas(C::plain(K::W), "Trim end to playhead", Trim(Edge::Right)).when(Scope::Canvas),
        timeline(C::alt(K::OpenBracket), "Trim start to playhead", Trim(Edge::Left)),
        timeline(C::alt(K::CloseBracket), "Trim end to playhead", Trim(Edge::Right)),
        canvas(C::plain(K::Enter), "Finish crop", Crop).when(Scope::Crop),
        canvas(C::plain(K::Enter), "Finish posing pins", Puppet("toggle")).when(Scope::Puppet),
        world(C::plain(K::B), "Pose a rigged model", Pose).when(Scope::Pose),
        view(C::plain(K::F), "Frame selected object", FrameSelection),
        view(C::plain(K::Home), "Fit canvas or reset 3D view", Home),
        view(C::plain(K::Tab), "Clean preview", Clean),
        view(C::shift(K::Space), "Maximize viewer", Maximize),
        view(C::plain(K::F5), "Reload preview", Reload),
        view(C::ctrl(K::Space), "Object tree", Browse(Tab::Layers)),
        view(C::ctrl(K::Num1), "Library", ToggleLeft),
        view(C::ctrl(K::Num2), "Inspector", ToggleRight),
        app(C::ctrl(K::Comma), "Preferences", Prefs),
        app(C::ctrl_shift(K::P), "Find scenes and commands", Commands),
        app(C::plain(K::F1), "Keyboard shortcuts", Help),
        Binding::new(
            "Application",
            C::plain(K::Escape),
            "Cancel or return to parent",
            Endpoint::Cancel,
        ),
    ];
    for (slot, &key) in TOOL_KEYS.iter().enumerate() {
        if let Some(k) = Key::from_name(&key.to_string()) {
            bindings.push(
                Binding::new(
                    "3D",
                    C::plain(k),
                    rekala_studio::viewport::default_tool_hint(slot),
                    Endpoint::Tool(slot),
                )
                .when(Scope::World),
            );
        }
    }
    bindings
});
