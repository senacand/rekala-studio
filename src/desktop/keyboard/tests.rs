// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::desktop::Tab;
use rekala_studio::construct::kinds;
use std::collections::HashSet;

fn editing() -> Context {
    Context {
        open: true,
        overview: false,
        canvas: true,
        world: false,
        selected: true,
        pose: false,
        enter: Scope::PreRender,
    }
}

#[test]
fn no_chord_has_two_meanings_in_the_same_context() {
    for (world, canvas, pose) in [
        (true, false, false),
        (true, false, true),
        (false, true, false),
        (false, false, false),
    ] {
        for enter in [Scope::Crop, Scope::Puppet, Scope::OpenSource, Scope::PreRender] {
            for overview in [true, false] {
                let context = Context {
                    world,
                    canvas,
                    pose,
                    enter,
                    overview,
                    ..editing()
                };
                let mut chords = HashSet::new();
                for binding in BINDINGS.iter().filter(|b| b.available(context)) {
                    for (key, label) in &binding.keys {
                        assert!(chords.insert(*key), "Duplicate key {label} for {}", binding.name);
                        assert_eq!(key.label(), *label);
                    }
                }
            }
        }
    }
}

#[test]
fn exact_modifiers_aliases_and_repeat() {
    let c = editing();
    let mut altgr = egui::Modifiers::CTRL | egui::Modifiers::ALT;
    altgr.command = true;
    assert!(
        Chord::from_input(Key::S, altgr)
            .and_then(|key| lookup(c, key, false))
            .is_none()
    );
    assert!(lookup(c, Chord::ctrl_shift(Key::S), false).is_none());
    assert!(lookup(c, Chord::ctrl(Key::V), true).is_none());
    assert!(lookup(c, Chord::plain(Key::Delete), true).is_none());
    assert!(matches!(
        lookup(c, Chord::shift(Key::ArrowLeft), true),
        Some(Endpoint::Step(-10))
    ));
    for chord in [Chord::ctrl(Key::Y), Chord::ctrl_shift(Key::Z)] {
        assert!(matches!(
            lookup(c, chord, false),
            Some(Endpoint::Action(Action::Redo))
        ));
    }
    for key in [Key::B, Key::K] {
        assert!(matches!(
            lookup(c, Chord::ctrl(key), false),
            Some(Endpoint::Action(Action::Split))
        ));
        assert!(matches!(
            lookup(c, Chord::ctrl_shift(key), false),
            Some(Endpoint::Action(Action::Timing(Time::SplitAll)))
        ));
    }
}

#[test]
fn hint_and_dispatch_follow_the_view_and_selection() {
    let canvas = editing();
    let world = Context {
        canvas: false,
        world: true,
        pose: true,
        ..canvas
    };
    let trim = Action::Trim(super::super::Edge::Right);
    assert_eq!(Hints(canvas).for_action(&trim), "W");
    assert!(matches!(lookup(canvas, Chord::plain(Key::W), false), Some(Endpoint::Action(a)) if a == &trim));
    assert!(matches!(
        lookup(world, Chord::plain(Key::W), false),
        Some(Endpoint::Tool(0))
    ));
    assert_eq!(
        Hints(world).for_action(&trim),
        Chord::alt(Key::CloseBracket).label()
    );
    assert_eq!(Hints(world).for_action(&Action::Timing(Time::ToggleBeat)), "");
    assert!(matches!(
        lookup(world, Chord::plain(Key::B), false),
        Some(Endpoint::Action(Action::Pose))
    ));
    assert!(matches!(
        lookup(canvas, Chord::plain(Key::B), false),
        Some(Endpoint::Action(Action::Timing(Time::ToggleBeat)))
    ));
    assert_eq!(Hints(canvas).for_action(&Action::Browse(Tab::Assets)), "");
    assert_eq!(
        Hints(canvas).for_action(&Action::Browse(Tab::Layers)),
        Chord::ctrl(Key::Space).label()
    );
    assert_eq!(
        Hints(canvas).for_action(&Action::Timing(Time::Properties(PropertyView::Modified))),
        "U U"
    );
}

#[test]
fn enter_has_exactly_one_destination_and_shift_enter_is_explicit() {
    for (enter, action) in [
        (Scope::Crop, Action::Crop),
        (Scope::Puppet, Action::Puppet("toggle")),
        (Scope::OpenSource, Action::Enter),
        (Scope::PreRender, Action::PreRender),
    ] {
        let c = Context { enter, ..editing() };
        assert!(
            matches!(lookup(c, Chord::plain(Key::Enter), false), Some(Endpoint::Action(a)) if *a == action)
        );
        assert!(matches!(
            lookup(c, Chord::shift(Key::Enter), false),
            Some(Endpoint::Action(Action::PreRender))
        ));
    }
}

#[test]
fn home_allows_help_but_no_document_command() {
    let home = Context {
        open: false,
        ..editing()
    };
    assert!(matches!(
        lookup(home, Chord::plain(Key::F1), false),
        Some(Endpoint::Action(Action::Help))
    ));
    assert!(lookup(home, Chord::ctrl(Key::S), false).is_none());
    assert!(lookup(home, Chord::plain(Key::ArrowRight), false).is_none());
}

#[test]
fn property_reveal_has_one_double_tap_and_never_repeats() {
    let mut last = None;
    let now = Instant::now();
    assert!(!is_double(&mut last, now));
    assert!(is_double(&mut last, now + Duration::from_millis(420)));
    assert!(!is_double(&mut last, now + Duration::from_millis(450)));
    assert!(!is_double(&mut last, now + Duration::from_millis(930)));
    assert!(lookup(editing(), Chord::plain(Key::U), true).is_none());
}

#[test]
fn tooltips_and_menus_use_the_same_shortcuts_including_aliases() {
    let split = &Action::Split;
    let (primary, alias) = (Chord::ctrl(Key::B).label(), Chord::ctrl(Key::K).label());
    assert_eq!(key(split), Hints(editing()).for_action(split));
    assert!(tip(split).contains(&primary) && tip(split).contains(&alias));
    assert!(!tip(&Action::Add(kinds::TEXT)).is_empty());
    assert_eq!(tip(&Action::Add(kinds::CUBE)), "");
    for binding in BINDINGS.iter() {
        if let Endpoint::Action(action) = &binding.target
            && binding.available(editing())
        {
            assert!(direct(action, Some(editing())).is_some(), "{}", binding.name);
        }
    }
}
