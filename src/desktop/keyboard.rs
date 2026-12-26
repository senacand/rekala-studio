// SPDX-License-Identifier: MPL-2.0
//! Typed desktop input. egui owns text and modal navigation. This module
//! resolves editor keys without drawing widgets or changing the document.
use super::{
    Action, App, CacheAction, Icon, Key, PropertyView, Workspace, egui, sheet, timing::Command as Time,
    viewport,
};
use catalog::BINDINGS;
use std::time::{Duration, Instant};

mod catalog;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Chord {
    key: Key,
    command: bool,
    shift: bool,
    alt: bool,
}

impl Chord {
    fn plain(key: Key) -> Self {
        Self {
            key,
            shift: false,
            command: false,
            alt: false,
        }
    }
    fn ctrl(key: Key) -> Self {
        Self {
            command: true,
            ..Self::plain(key)
        }
    }
    fn alt(key: Key) -> Self {
        Self {
            alt: true,
            ..Self::plain(key)
        }
    }
    fn shift(key: Key) -> Self {
        Self {
            shift: true,
            ..Self::plain(key)
        }
    }
    fn ctrl_shift(key: Key) -> Self {
        Self {
            command: true,
            shift: true,
            ..Self::plain(key)
        }
    }

    fn from_input(key: Key, held: egui::Modifiers) -> Option<Self> {
        // The platform command modifier is Ctrl on Windows and Cmd on macOS.
        // Keep extra modifiers significant, especially the Ctrl+Alt used by AltGr.
        if held.ctrl && !held.command || held.mac_cmd && held.ctrl {
            return None;
        }
        Some(Self {
            key,
            command: held.command,
            shift: held.shift,
            alt: held.alt,
        })
    }

    fn label(self) -> String {
        let mut out = String::new();
        if self.command {
            out.push_str(if cfg!(target_os = "macos") {
                "Cmd + "
            } else {
                "Ctrl + "
            });
        }
        if self.alt {
            out.push_str(if cfg!(target_os = "macos") {
                "Option + "
            } else {
                "Alt + "
            });
        }
        if self.shift {
            out.push_str("Shift + ");
        }
        out.push_str(match self.key {
            Key::Escape => "Esc",
            Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp | Key::ArrowDown => self.key.name(),
            other => other.symbol_or_name(),
        });
        out
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Scope {
    Any,
    Canvas,
    World,
    Beat,
    Pose,
    Selected,
    Editing,
    Overview,
    Puppet,
    Crop,
    OpenSource,
    PreRender,
}

/// All context-sensitive keys are disjoint. A matching row never wins
/// by falling earlier in a long if-chain. See the collision tests below.
#[derive(Clone, Copy)]
struct Context {
    open: bool,
    overview: bool,
    canvas: bool,
    world: bool,
    selected: bool,
    pose: bool,
    enter: Scope,
}
impl Context {
    fn read(app: &App) -> Self {
        let e = &app.e;
        let current = e.current();
        let world = e.focus.workspace == Workspace::World;
        let enter = if !e.in_gesture() && !app.canvas.pin_layer.is_empty() {
            Scope::Puppet
        } else if !e.in_gesture() && !app.canvas.cropping.is_empty() {
            Scope::Crop
        } else if current.is_some_and(|l| l.displays_scene() || matches!(l.kind.as_str(), "set" | "scene")) {
            Scope::OpenSource
        } else {
            Scope::PreRender
        };
        Self {
            open: e.is_open(),
            overview: app.at_overview(),
            canvas: e.focus.workspace == Workspace::Canvas,
            world,
            selected: current.is_some(),
            pose: world
                && e.focus.selected.len() == 1
                && current.is_some_and(|l| l.kind == "model" && !l.locked && l.prop("j0rx").is_some()),
            enter,
        }
    }

    fn matches(self, scope: Scope) -> bool {
        match scope {
            Scope::Any => true,
            Scope::Canvas => self.canvas,
            Scope::World => self.world,
            Scope::Pose => self.pose,
            Scope::Beat => !self.pose,
            Scope::Selected => self.selected,
            Scope::Editing => !self.overview,
            Scope::Overview => self.overview,
            Scope::Puppet | Scope::Crop | Scope::OpenSource | Scope::PreRender => self.enter == scope,
        }
    }
}

/// The exceptional keys need actual pointer or clock state. All other keys
/// go through the same typed Action as a menu or toolbar click.
enum Endpoint {
    Action(Action),
    Step(i32),
    Tool(usize),
    Reveal,
    Cancel,
}

struct Binding {
    keys: Vec<(Chord, String)>,
    group: &'static str,
    name: &'static str,
    target: Endpoint,
    scope: Scope,
    tip: String,
    double: String,
    repeat: bool,
}
impl Binding {
    fn new(group: &'static str, key: Chord, name: &'static str, target: Endpoint) -> Self {
        let label = key.label();
        let double = if matches!(target, Endpoint::Reveal) {
            format!("{label} {label}")
        } else {
            String::new()
        };
        Self {
            tip: format!("{name} · {label}"),
            keys: vec![(key, label)],
            group,
            name,
            target,
            scope: Scope::Any,
            double,
            repeat: false,
        }
    }
    fn group(group: &'static str) -> impl Fn(Chord, &'static str, Action) -> Self {
        move |key, name, action| Self::new(group, key, name, Endpoint::Action(action))
    }
    fn alias(mut self, key: Chord) -> Self {
        let label = key.label();
        self.tip.push_str(" or ");
        self.tip.push_str(&label);
        self.keys.push((key, label));
        self
    }
    fn when(mut self, scope: Scope) -> Self {
        self.scope = scope;
        self
    }
    fn repeating(mut self) -> Self {
        self.repeat = true;
        self
    }

    fn key(&self) -> &str {
        self.keys.first().map_or("", |(_, s)| s)
    }

    fn available(&self, context: Context) -> bool {
        (context.open || matches!(&self.target, Endpoint::Action(action) if action.without_project()))
            && context.matches(self.scope)
    }
}

fn lookup(context: Context, chord: Chord, repeat: bool) -> Option<&'static Endpoint> {
    BINDINGS
        .iter()
        .find(|b| (!repeat || b.repeat) && b.keys.iter().any(|(k, _)| *k == chord) && b.available(context))
        .map(|b| &b.target)
}

// Toolbars ask each frame, and the finder can contain thousands of actions.
// Index by variant and still compare payloads, e.g. Add(kinds::TEXT) vs Add(kinds::CUBE).
fn direct(action: &Action, context: Option<Context>) -> Option<&'static Binding> {
    use std::{
        collections::HashMap,
        mem::{Discriminant, discriminant},
        sync::LazyLock,
    };
    type Index = HashMap<Discriminant<Action>, Vec<&'static Binding>>;
    static INDEX: LazyLock<Index> = LazyLock::new(|| {
        let mut index = Index::new();
        for binding in BINDINGS.iter() {
            if let Endpoint::Action(a) = &binding.target {
                index.entry(discriminant(a)).or_default().push(binding);
            }
        }
        index
    });
    INDEX.get(&discriminant(action))?.iter().copied().find(|b| {
        context.is_none_or(|c| c.matches(b.scope)) && matches!(&b.target, Endpoint::Action(a) if a == action)
    })
}

/// Toolbar hints for actions with fixed bindings. Menus use the contextual resolver below.
pub(super) fn reveal_tip() -> &'static str {
    BINDINGS
        .iter()
        .find(|b| matches!(b.target, Endpoint::Reveal))
        .map_or("", |b| b.tip.as_str())
}
pub(super) fn step_tip(delta: i32) -> &'static str {
    BINDINGS
        .iter()
        .find(|b| matches!(b.target,Endpoint::Step(n) if n==delta))
        .map_or("", |b| b.tip.as_str())
}
pub(super) fn tip(action: &Action) -> &'static str {
    direct(action, None).map_or("", |b| b.tip.as_str())
}
pub(super) fn key(action: &Action) -> &'static str {
    direct(action, None).map_or("", Binding::key)
}

/// Evaluated once when opening a menu. Contextual aliases such as Q/W
/// take precedence over universal alternatives such as Alt+[ and Alt+].
pub(super) struct Hints(Context);
impl Hints {
    pub fn new(app: &App) -> Self {
        Self(Context::read(app))
    }

    pub fn for_action(&self, action: &Action) -> &'static str {
        use Action::*;
        if let At(_, inner) = action {
            return self.for_action(inner);
        }
        let action = match action {
            Zoom(factor) if *factor == 0. => &Home,
            Puppet("remove") | RemoveFx(_) => &Delete,
            _ => action,
        };
        let binding = match action {
            Timing(
                Time::Properties(PropertyView::Animated | PropertyView::Modified) | Time::ToggleProperties(_),
            ) => BINDINGS
                .iter()
                .find(|b| matches!(b.target, Endpoint::Reveal) && self.0.matches(b.scope)),
            Back => BINDINGS.iter().find(|b| matches!(b.target, Endpoint::Cancel)),
            _ => direct(action, Some(self.0)),
        };
        match binding {
            Some(b)
                if matches!(
                    action,
                    Timing(
                        Time::ToggleProperties(PropertyView::Modified)
                            | Time::Properties(PropertyView::Modified)
                    )
                ) =>
            {
                &b.double
            }
            Some(b) => b.key(),
            None => "",
        }
    }
}

fn pressed(event: &egui::Event) -> Option<(Chord, bool)> {
    let egui::Event::Key {
        key,
        pressed: true,
        modifiers,
        repeat,
        ..
    } = event
    else {
        return None;
    };
    Some((Chord::from_input(*key, *modifiers)?, *repeat))
}

fn is_double(last: &mut Option<Instant>, now: Instant) -> bool {
    let twice = last
        .take()
        .is_some_and(|t| now.saturating_duration_since(t) < Duration::from_millis(480));
    if !twice {
        *last = Some(now);
    }
    twice
}

impl App {
    pub(super) fn shortcuts(&mut self, ctx: &egui::Context) {
        if mv_studio_ui::popup_open(ctx) {
            return;
        }
        if self.fields.scrubbing() {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.fields.stop_scrub(ctx);
                self.e.cancel_gesture();
            }
            return;
        }
        // On Escape, egui releases the text field before shortcuts run. Resolve
        // the search first so it cannot also deselect a layer or exit its Scene.
        if self.tracks.find && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)) {
            self.tracks.stop_search();
            return;
        }
        if ctx.egui_wants_keyboard_input() || mv_studio_ui::dragging_slider(ctx) {
            return;
        }

        // Do no document or viewport queries on frames without a key press.
        let mut context = None;
        let mut step: i32 = 0;
        let endpoint = ctx.input(|i| {
            for (chord, repeat) in i.events.iter().filter_map(pressed) {
                if i.pointer.secondary_down() && !chord.command && chord.key != Key::Escape {
                    // Fly controls own unmodified input during right-drag.
                    continue;
                }
                let scope = context.get_or_insert_with(|| Context::read(self));
                if let Some(target) = lookup(*scope, chord, repeat) {
                    match target {
                        Endpoint::Step(n) => step = step.saturating_add(*n),
                        other => return Some(other),
                    }
                }
            }
            None
        });
        match endpoint {
            Some(Endpoint::Action(a)) => self.action(a.clone()),
            Some(Endpoint::Cancel) => self.cancel_interaction(ctx),
            Some(Endpoint::Tool(index)) => {
                if let Some(tool) = viewport::layout(&self.e).get(*index) {
                    self.action(Action::SetTool(tool.mode));
                }
            }
            Some(Endpoint::Reveal) => {
                let double = is_double(&mut self.tracks.last_reveal, Instant::now());
                let mode = if double {
                    PropertyView::Modified
                } else {
                    PropertyView::Animated
                };
                self.action(Action::Timing(Time::ToggleProperties(mode)));
            }
            _ if step != 0 => self.jump_to(self.e.focus.time.saturating_add(step)),
            _ => {}
        }
    }

    // A single Escape unwinds at most one active interaction. Menus, modals
    // and text fields handle it before the application keymap.
    fn cancel_interaction(&mut self, ctx: &egui::Context) {
        if self
            .e
            .active()
            .is_some_and(|sc| self.tracks.cancel_pan(sc.ticks as f32))
        {
            return;
        }
        if self.preview.warm {
            self.preview.manage(CacheAction::Stop);
            return;
        }
        if self.e.in_gesture() && self.canvas.dragging() {
            self.canvas.cancel_drag();
            self.e.cancel_gesture();
            ctx.request_repaint();
            return;
        }
        self.e.cancel_gesture();
        if !self.canvas.cropping.is_empty() {
            self.canvas.cropping.clear();
            self.canvas.cancel_drag();
            return;
        }
        if !self.tracking.source.is_empty() {
            self.stop_tracking();
            return;
        }
        if !self.canvas.pin_layer.is_empty() {
            self.canvas.pin_layer.clear();
            self.canvas.pin.clear();
            self.canvas.cancel_drag();
            return;
        }
        if !self.e.focus.workspace.previewing()
            && !self.panels.maximized
            && !self.tracks.scissors
            && !self.e.focus.parents.is_empty()
            && self.e.focus.keys.is_empty()
            && !ctx.input(|i| i.pointer.any_down())
        {
            self.action(Action::Back);
            return;
        }
        if self.e.focus.workspace.previewing() {
            self.e.focus.workspace = self.e.focus.workspace.editing();
            return;
        }
        self.panels.maximized = false;
        self.tracks.scissors = false;
        self.e.focus.select(vec![]);
    }

    pub(super) fn shortcut_list(&self) -> sheet::List<()> {
        let mut rows = vec![];
        let mut row = |group, key: &str, name: &str| {
            rows.push(sheet::Choice::new(key, name, Icon::Help, false, ()).category(group))
        };
        for binding in BINDINGS.iter() {
            let name = if let Endpoint::Tool(slot) = binding.target {
                viewport::layout(&self.e)
                    .get(slot)
                    .map_or(binding.name, |tool| tool.hint)
            } else {
                binding.name
            };
            for (_, label) in &binding.keys {
                row(binding.group, label, name);
            }
            if matches!(binding.target, Endpoint::Reveal) {
                row(binding.group, &binding.double, "Modified properties");
            }
        }
        // Gesture hints are independent of keyboard routing.
        for (group, keys, name) in [
            ("Viewer", "Click again", "Cycle through overlapping objects"),
            ("3D", "Right drag + WASD", "Fly in 3D"),
            ("3D", "Alt + drag", "Orbit"),
            ("Canvas", "Shift + drag", "Move horizontally or vertically"),
            ("Canvas", "Alt + drag edge", "Crop a layer"),
            ("Timeline", "Alt + wheel", "Zoom timeline"),
            ("Timeline", "Shift + wheel", "Pan timeline"),
        ] {
            row(group, keys, name);
        }
        sheet::List::new("Keyboard shortcuts", rows).columns(70., 171.)
    }
}

#[cfg(test)]
mod tests;
