// SPDX-License-Identifier: MPL-2.0
//! Exercise the components as consumers do, including focus across frames.
use super::*;

fn choose(screen: &Screen, events: Vec<Event>, rows: &[(i32, &str)]) -> Option<i32> {
    let mut next = None;
    screen.draw(events, |ui, kit| {
        ui.set_width(200.);
        next = kit.select(ui, Dropdown::new("preset", "First"), 10, rows.iter().copied());
    });
    next
}
const OPTIONS: &[(i32, &str)] = &[(10, "First"), (20, "Second"), (30, "Third")];

fn open(screen: &Screen) {
    let at = pos2(36., 14.);
    assert_eq!(choose(screen, vec![], OPTIONS), None);
    assert_eq!(choose(screen, pointer(at, true), OPTIONS), None);
    assert_eq!(choose(screen, pointer(at, false), OPTIONS), None);
    choose(screen, vec![], OPTIONS);
    assert!(popup_open(&screen.ctx));
}

#[test]
fn selection_follows_a_value_across_renames_and_reordering() -> Result<()> {
    let screen = Screen::new()?;
    open(&screen);
    assert_eq!(choose(&screen, vec![key(Key::ArrowDown)], OPTIONS), None);
    let reordered = [(30, "Third"), (10, "First"), (20, "Changed")];
    choose(&screen, vec![], &reordered);
    assert_eq!(choose(&screen, vec![key(Key::Enter)], &reordered), Some(20));
    assert!(!popup_open(&screen.ctx));
    Ok(())
}

#[test]
fn escape_and_trigger_toggle_discard_the_tentative_choice() -> Result<()> {
    let screen = Screen::new()?;
    open(&screen);
    choose(&screen, vec![key(Key::End)], OPTIONS);
    assert_eq!(choose(&screen, vec![key(Key::Escape)], OPTIONS), None);
    assert!(!popup_open(&screen.ctx));
    open(&screen);
    assert_eq!(choose(&screen, vec![key(Key::Enter)], OPTIONS), None);
    assert!(!popup_open(&screen.ctx));
    open(&screen);
    let at = pos2(36., 14.);
    choose(&screen, pointer(at, true), OPTIONS);
    assert_eq!(choose(&screen, pointer(at, false), OPTIONS), None);
    assert!(!popup_open(&screen.ctx));
    Ok(())
}

#[test]
fn selection_click_returns_one_value_and_closes() -> Result<()> {
    let screen = Screen::new()?;
    open(&screen);
    let second = pos2(45., 80.);
    choose(&screen, vec![Event::PointerMoved(second)], OPTIONS);
    assert_eq!(choose(&screen, pointer(second, true), OPTIONS), None);
    assert_eq!(choose(&screen, pointer(second, false), OPTIONS), Some(20));
    assert!(!popup_open(&screen.ctx));
    assert_eq!(choose(&screen, vec![], OPTIONS), None);
    Ok(())
}

#[test]
fn closed_choices_are_lazy() -> Result<()> {
    let screen = Screen::new()?;
    let mut built = 0;
    screen.draw(vec![], |ui, kit| {
        let options = OPTIONS.iter().copied().inspect(|_| built += 1);
        assert_eq!(kit.select(ui, Dropdown::new("large", "First"), 10, options), None);
    });
    assert_eq!(built, 0);
    Ok(())
}

#[test]
fn integer_slider_steps_by_units_and_never_changes_an_idle_value() -> Result<()> {
    let screen = Screen::new()?;
    let mut value = 8;
    let paint = |events, value: &mut i32, width| {
        let mut changed = false;
        screen.draw(events, |ui, kit| {
            ui.set_width(width);
            changed = kit.adjustment(
                ui,
                "Width",
                value,
                NumberField::new("box width", 3..=32).suffix("%"),
            );
        });
        changed
    };
    assert!(!paint(vec![], &mut value, 310.));
    assert_eq!(value, 8);
    let at = pos2(156., 14.);
    paint(pointer(at, true), &mut value, 310.);
    assert!(paint(pointer(at, false), &mut value, 310.));
    let clicked = value;
    assert!(clicked > 3 && clicked < 32);
    paint(vec![], &mut value, 310.);
    assert!(paint(vec![key(Key::ArrowRight)], &mut value, 310.));
    assert_eq!(value, clicked + 1);
    assert!(!paint(vec![], &mut value, 129.));
    assert_eq!(value, clicked + 1);
    Ok(())
}

#[test]
fn disabling_a_choice_closes_its_popup_without_committing() -> Result<()> {
    let screen = Screen::new()?;
    open(&screen);
    screen.draw(vec![key(Key::ArrowDown), key(Key::Enter)], |ui, kit| {
        ui.disable();
        assert_eq!(
            kit.select(ui, Dropdown::new("preset", "First"), 10, OPTIONS.iter().copied()),
            None
        );
    });
    assert!(!popup_open(&screen.ctx));
    Ok(())
}

#[test]
fn first_visible_menu_frame_has_an_opaque_backdrop() -> Result<()> {
    let screen = Screen::new()?;
    let draw = |events| {
        screen.draw(events, |ui, kit| {
            ui.set_width(200.);
            kit.select(ui, Dropdown::new("preset", "First"), 10, OPTIONS.iter().copied());
        })
    };
    let anchor = pos2(36., 14.);
    draw(vec![]);
    draw(pointer(anchor, true));
    draw(pointer(anchor, false));
    let painted = draw(vec![]);
    // egui groups the frame and its shadow into one compound shape.
    fn backdrop(shape: &egui::Shape, fill: Color) -> bool {
        match shape {
            egui::Shape::Vec(children) => children.iter().any(|child| backdrop(child, fill)),
            egui::Shape::Rect(r) => r.fill == fill && r.rect.contains(pos2(45., 80.)),
            _ => false,
        }
    }
    assert!(
        painted
            .shapes
            .iter()
            .any(|shape| backdrop(&shape.shape, screen.kit.colors.raised)),
        "Choice list background is translucent"
    );
    Ok(())
}

#[test]
fn entering_a_scrubbed_number_selects_once_and_reopens_fresh() -> Result<()> {
    let screen = Screen::new()?;
    let mut draft = "-123.456".to_owned();
    let mut draw = |events, first| {
        screen.draw(events, |ui, _| {
            inline_number(ui, rect(10., 10., 130., 30.), "amount", &mut draft, first);
        });
        draft.clone()
    };
    draw(vec![], true);
    assert_eq!(draw(vec![Event::Text("456".into())], false), "456");
    // The next click in the same session is regular caret positioning.
    let leading = pos2(18., 23.);
    draw(pointer(leading, true), false);
    draw(pointer(leading, false), false);
    assert_eq!(draw(vec![Event::Text("1".into())], false), "1456");
    screen.draw(vec![], |_, _| {});
    draw(vec![], true);
    assert_eq!(draw(vec![Event::Text("0".into())], false), "0");
    Ok(())
}

#[test]
fn adjustment_reserves_room_for_the_value_before_the_track() {
    for n in 0..512 {
        let row = rect(17., 10., n as f32, 29.);
        let cells = AdjustmentLayout::for_label(row, 72., 57.);
        let short = AdjustmentLayout::for_label(row, 31., 57.);
        if cells.rail.is_some() {
            assert_eq!(cells.rail, short.rail, "Adjacent tracks at {n} pt");
        }
        assert_eq!(cells.number.right(), row.right());
        assert!(cells.number.width() >= 0. && cells.number.width() <= row.width());
        assert!(cells.label.right() <= cells.number.left());
        assert_eq!(cells.rail.is_some(), n >= 74 + 7 + 56 + 10 + 57);
        if let Some(rail) = cells.rail {
            assert!(rail.width() >= metrics::ADJUSTMENT_TRACK);
            assert!(cells.label.right() + 7. <= rail.left());
            assert!(rail.right() + 10. <= cells.number.left());
        }
    }
}

#[test]
fn compact_selection_at_window_edge_is_fully_interactive() -> Result<()> {
    let screen = Screen::new()?;
    let button = rect(550., 440., 78., 28.);
    let draw = |events| {
        let mut result = None;
        screen.draw(events, |ui, kit| {
            result = kit.select_at(
                ui,
                button,
                Dropdown::new("compact", "First"),
                10,
                OPTIONS.iter().copied(),
            );
        });
        result
    };
    let toggle = || {
        draw(vec![]);
        draw(pointer(button.center(), true));
        draw(pointer(button.center(), false));
        draw(vec![]);
        assert!(popup_open(&screen.ctx));
    };
    toggle();
    // All three options must fit above the button and stay inside the
    // 640 × 480 viewport, including the extra width to the left.
    let middle = pos2(499., 391.);
    assert_eq!(draw(vec![Event::PointerMoved(middle)]), None);
    assert_eq!(draw(vec![key(Key::Enter)]), Some(20));
    assert!(!popup_open(&screen.ctx));
    toggle();
    draw(vec![Event::PointerMoved(middle)]);
    draw(vec![key(Key::ArrowDown)]);
    draw(vec![]);
    assert_eq!(draw(vec![key(Key::Enter)]), Some(30));
    toggle();
    let outside = pos2(30., 30.);
    draw(pointer(outside, true));
    assert_eq!(draw(pointer(outside, false)), None);
    assert!(!popup_open(&screen.ctx));
    Ok(())
}

#[test]
fn numeric_drafts_select_on_first_click_only() -> Result<()> {
    let screen = Screen::new()?;
    let mut draft = "1080".to_owned();
    let mut draw = |events| {
        screen.draw(events, |ui, kit| {
            kit.input(
                ui,
                rect(10., 10., 140., 32.),
                &mut draft,
                TextField::new("height").replace_on_focus(true),
            );
        });
        draft.clone()
    };
    let first = pos2(23., 24.);
    draw(vec![]);
    draw(pointer(first, true));
    draw(pointer(first, false));
    assert_eq!(draw(vec![Event::Text("720".into())]), "720");
    let last = pos2(50., 25.);
    draw(pointer(last, true));
    draw(pointer(last, false));
    assert_eq!(draw(vec![Event::Text("1".into())]), "7201");
    Ok(())
}
