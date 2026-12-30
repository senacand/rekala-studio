// SPDX-License-Identifier: MPL-2.0
//! Check what assistive technology receives, including icon-only controls.
use super::*;
use egui::accesskit::{HasPopup, Node, Toggled};

fn control_node<'a>(out: &'a FullOutput, name: &str) -> Result<&'a Node> {
    out.platform_output
        .accesskit_update
        .as_ref()
        .context("missing AccessKit tree")?
        .nodes
        .iter()
        .map(|(_, node)| node)
        .find(|node| node.label() == Some(name))
        .with_context(|| format!("missing control {name}"))
}

#[test]
fn navigation_and_menu_expansion_are_distinct_from_on_off_state() -> Result<()> {
    let screen = Screen::new()?;
    screen.ctx.enable_accesskit();
    for current in [false, true] {
        let out = screen.draw(vec![], |ui, kit| {
            let mut row = ToolRow::new(rect(10., 10., 570., 32.));
            for button in [
                Button::new(1, "Assets").tab(current),
                Button::new(2, "File").menu(current),
                Button::icon_only(3, Icon::Loop, "Loop").toggle(current),
                Button::new(4, "Dark").choice(current),
                Button::new(5, "Details").status(current),
            ] {
                kit.button(ui, row.take(90., 5.), button);
            }
            kit.switch(ui, row.take(60., 5.), Switch::new("monitor", "音声", current));
            kit.choice_tile(ui, row.take(30., 0.), "ratio", "Square", current);
        });
        let tab = control_node(&out, "Assets")?;
        assert_eq!(tab.role(), egui::Role::Tab);
        assert_eq!(tab.is_selected(), Some(current));
        assert_eq!(tab.toggled(), None);
        let menu = control_node(&out, "File")?;
        assert_eq!(menu.has_popup(), Some(HasPopup::Menu));
        assert_eq!(menu.is_expanded(), Some(current));
        assert_eq!(menu.toggled(), None);
        let details = control_node(&out, "Details")?;
        assert_eq!(details.role(), egui::Role::Button);
        assert_eq!(details.toggled(), None);
        assert_eq!(details.is_selected(), None);
        let value = if current { Toggled::True } else { Toggled::False };
        for (label, role) in [
            ("Loop", egui::Role::Button),
            ("Dark", egui::Role::RadioButton),
            ("Square", egui::Role::RadioButton),
            ("音声", egui::Role::Switch),
        ] {
            let node = control_node(&out, label)?;
            assert_eq!(node.role(), role);
            assert_eq!(node.toggled(), Some(value));
            assert_eq!(node.is_selected(), None);
        }
    }
    Ok(())
}

fn switch(screen: &Screen, events: Vec<Event>, width: f32, enabled: bool) -> Result<Response> {
    let mut hit = None;
    screen.draw(events, |ui, kit| {
        let spec = Switch::new(("layer", 4), "Visible", true).enabled(enabled);
        hit = Some(kit.switch(ui, rect(10., 10., width, 21.), spec));
    });
    hit.context("no switch")
}

#[test]
fn secondary_click_on_a_property_switch_only_requests_a_menu() -> Result<()> {
    let screen = Screen::new()?;
    let pos = pos2(32., 18.);
    switch(&screen, vec![], 110., true)?;
    for pressed in [true, false] {
        let events = vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                button: PointerButton::Secondary,
                pressed,
                modifiers: Modifiers::NONE,
            },
        ];
        let hit = switch(&screen, events, 110., true)?;
        assert!(!hit.clicked() && !hit.changed());
        assert_eq!(hit.secondary_clicked(), !pressed);
    }
    Ok(())
}

#[test]
fn switch_keeps_focus_when_compact_and_cancels_if_locked_during_press() -> Result<()> {
    let screen = Screen::new()?;
    let at = pos2(27., 18.);
    let first = switch(&screen, vec![], 120., true)?;
    first.request_focus();
    let compact = switch(&screen, vec![key(Key::Space)], 32., true)?;
    assert_eq!(first.id, compact.id);
    assert!(compact.clicked() && compact.has_focus());
    let down = switch(&screen, pointer(at, true), 32., true)?;
    assert!(down.is_pointer_button_down_on());
    let up = switch(&screen, pointer(at, false), 32., false)?;
    assert!(!up.clicked() && !up.sense.is_focusable());
    assert!(!switch(&screen, vec![], 32., true)?.clicked());
    Ok(())
}

#[test]
fn a_named_menu_button_announces_its_complete_name_and_expansion() -> Result<()> {
    let screen = Screen::new()?;
    screen.ctx.enable_accesskit();
    let mut opener = None;
    for (title, expanded) in [("New project", false), ("Long title that needs truncating", true)] {
        let out = screen.draw(vec![], |ui, kit| {
            let hit = kit.menu_trigger(ui, rect(2., 2., 104., 32.), Button::new("project", title), opener);
            opener = Some(hit.id);
        });
        let node = control_node(&out, title)?;
        assert_eq!(node.role(), egui::Role::Button);
        assert_eq!(node.has_popup(), Some(HasPopup::Menu));
        assert_eq!(node.is_expanded(), Some(expanded));
        assert_eq!(node.toggled(), None);
    }
    Ok(())
}
