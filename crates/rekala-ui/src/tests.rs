// SPDX-License-Identifier: MPL-2.0
//! Drive the same egui widgets as the desktop, with no GPU or native window.
use super::*;
use anyhow::{Context as _, Result};
use egui::{Event, FullOutput, Modifiers, PointerButton, RawInput};

struct Screen {
    ctx: egui::Context,
    kit: Kit,
}

impl Screen {
    fn new() -> Result<Self> {
        let ctx = egui::Context::default();
        let kit = Kit::new(&ctx, false)?;
        Ok(Self { ctx, kit })
    }

    fn draw(&self, events: Vec<Event>, mut paint: impl FnMut(&mut Ui, &Kit)) -> FullOutput {
        let mut frame = self.ctx.run_ui(
            RawInput {
                screen_rect: Some(rect(0., 0., 640., 480.)),
                events,
                ..Default::default()
            },
            |ui| paint(ui, &self.kit),
        );
        // This harness exercises input and layout without a GPU.
        frame.textures_delta.clear();
        frame
    }

    fn button(&self, events: Vec<Event>, width: f32, desc: Button<'_>) -> Result<(Response, FullOutput)> {
        let mut hit = None;
        let out = self.draw(events, |ui, kit| {
            hit = Some(kit.button(ui, rect(12., 12., width, 30.), desc))
        });
        Ok((hit.context("button was not drawn")?, out))
    }
}
fn pointer(at: Pos2, pressed: bool) -> Vec<Event> {
    vec![
        Event::PointerMoved(at),
        Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        },
    ]
}

#[test]
fn identity_survives_resize_and_caption_changes() -> Result<()> {
    let screen = Screen::new()?;
    let at = pos2(22., 25.);
    let play = Button::new("transport", "Play").icon(Icon::Play);
    let pause = Button::new("transport", "Pause").icon(Icon::Pause);
    let (first, _) = screen.button(vec![], 120., play)?;
    let (down, out) = screen.button(pointer(at, true), 120., play)?;
    assert!(down.is_pointer_button_down_on());
    assert_eq!(out.platform_output.cursor_icon, CursorIcon::PointingHand);
    let (up, out) = screen.button(pointer(at, false), 31., pause)?;
    assert_eq!(first.id, up.id);
    assert!(up.clicked());
    assert!(
        out.platform_output
            .events
            .iter()
            .any(|e| e.widget_info().label.as_deref() == Some("Pause"))
    );
    Ok(())
}

#[test]
fn disabling_an_action_mid_press_cancels_the_click() -> Result<()> {
    let screen = Screen::new()?;
    let at = pos2(32., 30.);
    let action = Button::new("submit", "Apply").primary();
    screen.button(vec![], 90., action)?;
    screen.button(pointer(at, true), 90., action)?;
    let (up, out) = screen.button(pointer(at, false), 90., action.enabled(false))?;
    assert!(!up.clicked());
    assert!(!up.sense.is_focusable());
    assert_ne!(out.platform_output.cursor_icon, CursorIcon::PointingHand);
    assert!(!screen.button(vec![], 90., action)?.0.clicked());
    Ok(())
}

#[test]
fn reordering_rows_does_not_activate_a_different_item() -> Result<()> {
    let screen = Screen::new()?;
    let at = pos2(32., 30.);
    let first = Button::new(("open", 1), "Untitled");
    let other = Button::new(("open", 2), "Untitled");
    screen.button(vec![], 120., first)?;
    let (down, _) = screen.button(pointer(at, true), 120., first)?;
    let (up, _) = screen.button(pointer(at, false), 120., other)?;
    assert_ne!(down.id, up.id);
    assert!(!up.clicked());
    Ok(())
}

#[test]
fn keyboard_activation_exposes_an_icon_name_and_toggle_state() -> Result<()> {
    let screen = Screen::new()?;
    let button = Button::icon_only("pin", Icon::Pin, "Pin to timeline").toggle(true);
    let (first, _) = screen.button(vec![], 32., button)?;
    first.request_focus();
    let event = Event::Key {
        key: Key::Space,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    let (hit, out) = screen.button(vec![event], 32., button)?;
    assert!(hit.has_focus() && hit.clicked());
    assert!(out.platform_output.events.iter().any(|e| {
        let info = e.widget_info();
        info.label.as_deref() == Some("Pin to timeline") && info.selected == Some(true) && info.enabled
    }));
    Ok(())
}

#[test]
fn unicode_rename_selects_all_once_and_preserves_subsequent_edits() -> Result<()> {
    let screen = Screen::new()?;
    let mut name = String::from("音楽 • Écouter");
    let input = |first| TextField::new("rename").focus(first);
    let r = rect(20., 20., 240., 32.);
    let mut value = None;
    screen.draw(vec![], |ui, kit| {
        value = Some(kit.input(ui, r, &mut name, input(true)).editor.id)
    });
    let state = egui::TextEdit::load_state(&screen.ctx, value.context("text ID")?).context("text state")?;
    let range = state.cursor.char_range().context("selection")?;
    let index = |n| egui::text::CCursor::new(n).index;
    assert_eq!(
        range.as_sorted_char_range(),
        index(0)..index(name.chars().count())
    );
    for s in ["Biru", " 空"] {
        screen.draw(vec![Event::Text(s.into())], |ui, kit| {
            kit.input(ui, r, &mut name, input(false));
        });
    }
    assert_eq!(name, "Biru 空");
    Ok(())
}

#[test]
fn clearing_a_search_preserves_the_keyboard_target() -> Result<()> {
    let screen = Screen::new()?;
    let mut name = "test".to_string();
    let input = TextField::search("command", "Find", SearchLayout::Finder);
    let r = rect(20., 20., 240., 38.);
    let clear = r.right_center() - vec2(16., 0.);
    let mut changed = false;
    for events in [vec![], pointer(clear, true), pointer(clear, false)] {
        screen.draw(events, |ui, kit| {
            let hit = kit.input(ui, r, &mut name, input).editor;
            changed |= hit.changed();
        });
    }
    assert!(changed && name.is_empty());
    screen.draw(vec![Event::Text("wind".into())], |ui, kit| {
        kit.input(ui, r, &mut name, input);
    });
    assert_eq!(name, "wind");
    Ok(())
}

fn key(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn returning_from_a_child_dialog_restores_picker_focus_and_position() -> Result<()> {
    let screen = Screen::new()?;
    let mut list = List::new(
        "Test",
        vec![
            Choice::new("Match", "", Icon::Check, true, 0),
            Choice::new("Landscape", "", Icon::Landscape, false, 1),
            Choice::new("Shorts", "", Icon::Portrait, false, 2),
        ],
    );
    let mut show = |events| {
        let mut selection = None;
        screen.draw(events, |ui, kit| {
            selection = list.panel(ui, kit, &mut false);
        });
        selection
    };
    assert_eq!(show(vec![]), None);
    show(vec![key(Key::ArrowDown)]);
    assert_eq!(show(vec![key(Key::Enter)]), Some(1));
    // The child takes keyboard focus, then the list reappears on Esc.
    screen.draw(vec![], |ui, kit| {
        kit.add_button(ui, Button::new("child", "Create")).request_focus();
    });
    assert_eq!(show(vec![key(Key::Escape)]), None);
    show(vec![key(Key::ArrowDown)]);
    assert_eq!(show(vec![key(Key::Enter)]), Some(2));
    Ok(())
}

#[test]
fn measured_fields_do_not_move_a_flowing_panel_cursor() -> Result<()> {
    let screen = Screen::new()?;
    let mut draft = "model".to_owned();
    screen.draw(vec![], |ui, kit| {
        let body = rect(22., 20., 318., 339.);
        ScrollPanel::new("measured", body)
            .gutter(300.)
            .gap(6.)
            .show(ui, |ui| {
                let first = full_row(ui, 120.);
                let (_, value) = field_columns(area(first, 0., 6., first.width(), 29.), 0.4);
                kit.input(ui, value, &mut draft, TextField::new("name"));
                let check = kit.button(
                    ui,
                    area(first, 0., 45., 30., 30.),
                    Button::icon_only("test", Icon::Close, "Close"),
                );
                assert!(first.contains_rect(check.rect));
                text_box(ui, value.translate(vec2(0., 45.)), "number", &mut draft, "");
                let next = full_row(ui, 28.);
                assert_eq!(next.top(), first.bottom() + 6.);
                assert_eq!(next.width(), 300.);
                assert!(next.right() <= body.right() - 9.);
            });
    });
    Ok(())
}

#[test]
fn field_bounds_leave_the_header_and_scrollbar_alone() -> Result<()> {
    for width in [0., 5., 30., 130., 242.5, 504.] {
        let parent = rect(8., 17., width, 28.);
        for fraction in [-1., 0., 0.4, 0.85, 1., 2.] {
            let (label, field) = field_columns(parent, fraction);
            assert!(label.right() <= field.left());
            assert!(parent.contains_rect(field));
            assert!(parent.contains_rect(label));
        }
    }
    let screen = Screen::new()?;
    screen.draw(vec![], |ui, _| {
        let container = rect(20., 95., 304., 100.);
        ui.set_clip_rect(container);
        ScrollPanel::new("short", rect(0., 80., 320., 200.))
            .gutter(320.)
            .show(ui, |ui| {
                let first = full_row(ui, 26.);
                assert!(ui.clip_rect().top() >= container.top());
                assert!(first.width() <= 311.);
            });
    });
    Ok(())
}

#[test]
fn numeric_drafts_keep_their_id_when_a_sibling_appears_or_the_row_moves() -> Result<()> {
    let screen = Screen::new()?;
    let mut hits = vec![];
    for insert in [false, true] {
        screen.draw(vec![], |ui, kit| {
            let mut number = 20;
            if insert {
                kit.add_button(ui, Button::new("other", "Other"));
            }
            let r = full_row(ui, 30.);
            let hit = kit.number(ui, r, &mut number, NumberField::new("speed", 0..=50));
            if !insert {
                hits.clear();
            }
            hits.push(hit.id);
        });
    }
    let first = hits.first().context("no numeric editor")?;
    assert!(hits.len() >= 2 && hits.iter().all(|v| v == first));
    Ok(())
}

#[test]
fn long_unicode_labels_fit_without_splitting_a_grapheme() -> Result<()> {
    let screen = Screen::new()?;
    screen.draw(vec![], |ui, _| {
        let p = ui.painter();
        let name = "A\u{0301}👩🏽‍💻Bongos in a very long project name";
        let mid = measure(p, "A\u{0301}👩🏽‍💻…", 13.);
        let full = measure(p, name, 13.);
        assert_eq!(ellipsis(p, name, 13., full), name);
        assert_eq!(ellipsis(p, name, 13., mid), "A\u{0301}👩🏽‍💻…");
        assert_eq!(ellipsis(p, name, 13., 0.), "");
        for w in 1..120 {
            let s = ellipsis(p, name, 13., w as f32);
            assert!(measure(p, &s, 13.) <= w as f32);
            if let Some(head) = s.strip_suffix('…') {
                use unicode_segmentation::UnicodeSegmentation as _;
                assert!(name.grapheme_indices(true).any(|(i, _)| i == head.len()));
            }
        }
    });
    Ok(())
}

fn slider_frame(screen: &Screen, events: Vec<Event>, value: &mut f32) -> Result<Response> {
    let mut hit = None;
    screen.draw(events, |ui, kit| {
        hit = Some(kit.slider(ui, rect(100., 30., 100., 20.), value, Slider::new("mix", "Blend")));
    });
    hit.context("slider was not drawn")
}

#[test]
fn slider_cancel_restores_start_and_ignores_remainder_of_drag() -> Result<()> {
    let screen = Screen::new()?;
    let mut v = 0.3;
    slider_frame(&screen, vec![], &mut v)?;
    slider_frame(&screen, pointer(pos2(130., 40.), true), &mut v)?;
    let hit = slider_frame(&screen, vec![Event::PointerMoved(pos2(175., 40.))], &mut v)?;
    assert!(hit.changed() && hit.dragged());
    assert!(dragging_slider(&screen.ctx));
    assert_eq!(v, 0.75);
    slider_frame(&screen, vec![key(Key::Escape)], &mut v)?;
    assert_eq!(v, 0.3);
    slider_frame(&screen, vec![Event::PointerMoved(pos2(280., 40.))], &mut v)?;
    slider_frame(&screen, pointer(pos2(198., 40.), false), &mut v)?;
    assert_eq!(v, 0.3);
    assert!(!dragging_slider(&screen.ctx));
    slider_frame(&screen, pointer(pos2(145., 40.), true), &mut v)?;
    slider_frame(&screen, pointer(pos2(145., 40.), false), &mut v)?;
    assert_eq!(v, 0.45);
    Ok(())
}

#[test]
fn focused_slider_steps_and_stops_at_the_bounds() -> Result<()> {
    let screen = Screen::new()?;
    let mut v = 0.;
    slider_frame(&screen, vec![], &mut v)?.request_focus();
    let hit = slider_frame(&screen, vec![], &mut v)?;
    assert!(hit.has_focus());
    let hit = slider_frame(&screen, vec![key(Key::ArrowLeft)], &mut v)?;
    assert!(hit.has_focus() && !hit.changed());
    slider_frame(&screen, vec![key(Key::ArrowRight)], &mut v)?;
    assert_eq!(v, 0.01);
    Ok(())
}

#[test]
fn settings_page_clips_scrolling_content_above_the_footer() -> Result<()> {
    let screen = Screen::new()?;
    let rows = std::array::from_fn::<_, 12, _>(|i| Setting::new(i, "Field").note("Detail"));
    let page = SettingsPage::new("Test", Icon::Info, rows);
    let natural = page.height_in(1200.);
    let more = SettingsPage::new("Test", Icon::Info, [Setting::new(0, "Field").note("Detail"); 13]);
    assert!(more.height_in(1200.) > natural);
    assert!(natural > page.height_in(480.));
    assert!(page.height_in(480.) < 480.);
    screen.draw(vec![], |ui, kit| {
        let mut n = 0;
        let mut clip = Rect::NOTHING;
        let mut prev = 0.;
        let mut close = false;
        let form = page.show(ui, kit, &mut close, |ui, r, key| {
            n += 1;
            clip = ui.clip_rect();
            assert!(r.top() > prev);
            prev = r.bottom();
            kit.button(ui, r, Button::new(key, "Edit"));
        });
        form.footer(ui, "", form.c.secondary, "Apply", &mut close);
        assert_eq!(n, 12);
        assert!(clip.top() >= form.r.top() + form::HEADER);
        assert!(clip.bottom() <= form.r.bottom() - form::FOOTER + 0.1);
        assert!(prev > clip.bottom());
    });
    Ok(())
}

#[test]
fn action_row_keeps_a_gap_and_clicks_only_the_enabled_cell() -> Result<()> {
    #[derive(Debug, PartialEq)]
    enum Target {
        Single,
        Both,
    }
    let screen = Screen::new()?;
    let render = |events| {
        let mut result = None;
        screen.draw(events, |ui, kit| {
            result = kit.button_row(
                ui,
                rect(12., 10., 206., 30.),
                6.,
                [
                    (Button::new("single", "One").enabled(false), Target::Single),
                    (Button::new("both", "Both"), Target::Both),
                ],
            );
        });
        result
    };
    render(vec![]);
    for (x, expected) in [
        (44., None),
        (115., None),
        (117.8, None),
        (118.2, Some(Target::Both)),
        (138., Some(Target::Both)),
        (219., None),
    ] {
        let at = pos2(x, 21.);
        assert_eq!(render(pointer(at, true)), None);
        assert_eq!(render(pointer(at, false)), expected, "pointer at {x}");
    }
    Ok(())
}

mod controls;
mod roles;
