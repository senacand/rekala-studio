// SPDX-License-Identifier: MPL-2.0
//! Decode a frontend request once, before telling a client that it succeeded.
//! Never ask a second consumer to infer a UI action from raw request JSON.
use super::*;
use crate::{
    geometry::Lens,
    viewport::{
        CacheAction, CacheBudget, GUIDE_NAMES, LibraryTab, PropertyView, TrackFilter, TrackView, Transform,
        inspector::InspectorPage, tool_for,
    },
};

/// The validated part of an operation that needs a live desktop to display it.
/// No project values or UI widgets are kept here.
pub enum ViewChange {
    Cache(CacheAction),
    Timeline(TrackView),
    FrameSelection,
    InspectControl,
    Editor(EditorView),
}

pub enum EditorView {
    Refresh,
    Plane(bool),
    Grid(bool),
    Reframe(bool),
    Canvas {
        zoom: f32,
        pan: [f32; 2],
    },
    Puppet {
        enabled: bool,
        pin: String,
    },
    Workspace {
        tab: Option<LibraryTab>,
        captions: bool,
        page: Option<InspectorPage>,
        tool: Option<Transform>,
    },
}

pub(super) fn preview_cache(e: &mut Editor, a: &Value) -> Result<CacheAction> {
    let cmd = match s(a, "action") {
        "start" => CacheAction::Start,
        "stop" => CacheAction::Stop,
        "clear" => CacheAction::Clear,
        "play_on" => CacheAction::Playing(true),
        "play_off" => CacheAction::Playing(false),
        "idle_on" => CacheAction::Idle(true),
        "idle_off" => CacheAction::Idle(false),
        "gpu_only" => CacheAction::Budget(CacheBudget::GpuOnly),
        "disk_4" => CacheAction::Budget(CacheBudget::Four),
        "disk_12" => CacheAction::Budget(CacheBudget::Twelve),
        "disk_24" => CacheAction::Budget(CacheBudget::TwentyFour),
        _ => bail!("Choose a preview mode"),
    };
    if cmd == CacheAction::Start {
        ensure!(
            a["frame"].as_i64() == Some(i64::from(e.focus.time)),
            "Start at the playhead"
        );
        e.live = true;
        e.focus.playing = false;
    }
    Ok(cmd)
}

pub(super) fn timeline(e: &Editor, args: &Value) -> Result<TrackView> {
    let action = s(args, "action");
    Ok(match action {
        "fit" => TrackView::Fit,
        "range" => {
            let first = int(args, "first", -1);
            let last = int(args, "last", -1);
            ensure!(
                first >= 0 && last >= first && last < e.scene()?.ticks,
                "Choose a visible range in the Scene"
            );
            TrackView::Range { first, last }
        }
        "pin" | "unpin" => {
            let channel = s(args, "channel");
            let (lid, key) = channel.split_once('.').context("Use the full property ID")?;
            ensure!(
                e.scene()?.layer(lid).is_some_and(|l| l.prop(key).is_some()),
                "Property not found"
            );
            TrackView::Pin {
                channel: channel.into(),
                enabled: action == "pin",
            }
        }
        "clear_pins" => TrackView::ClearPins,
        "all" => TrackView::Filter(TrackFilter::All),
        "2d" => TrackView::Filter(TrackFilter::Canvas),
        "3d" => TrackView::Filter(TrackFilter::World),
        "focus" => TrackView::Filter(TrackFilter::Selection),
        "audio" => TrackView::Filter(TrackFilter::Audio),
        code => TrackView::Properties(
            PropertyView::ALL
                .into_iter()
                .find(|p| p.code() == code)
                .context("Choose a timeline view")?,
        ),
    })
}

pub(super) fn open(e: &mut Editor, args: &Value, t: i32) -> Result<()> {
    let space = match s(args, "view") {
        "scene" => Workspace::World,
        "shot" if !e.scene()?.is_set => e.focus.workspace.preview(),
        "canvas" if !e.scene()?.is_set => Workspace::Canvas,
        "timeline" => e.focus.workspace,
        _ => bail!("Choose an available view"),
    };
    e.focus.playing = false;
    e.seek(t);
    e.focus.workspace = space;
    Ok(())
}

pub(super) fn navigate(e: &mut Editor, a: &Value, t: i32) -> Result<EditorView> {
    ensure!(e.focus.time == t, "Playhead moved. Read get_context again.");
    ensure!(
        !e.focus.playing && !e.in_gesture(),
        "Pause playback and finish the current edit first"
    );

    let change = match s(a, "mode") {
        "workspace" => {
            let kind = s(a, "kind");
            let area = s(a, "area");
            let slot = s(a, "action");
            ensure!(
                !kind.is_empty() || !area.is_empty() || !slot.is_empty(),
                "Choose a library tab, inspector page or tool"
            );

            let tab = LibraryTab::from_area(area);
            let page = InspectorPage::text_page(kind);
            let tool = tool_for(e, slot).map(|t| t.mode);
            ensure!(area.is_empty() || tab.is_some(), "Unknown library tab");
            ensure!(
                kind.is_empty() || page.is_some() && e.current().is_some_and(|l| l.kind == "text"),
                "Select a text layer and choose Text, Style, Motion or Layer."
            );
            ensure!(
                slot.is_empty() || tool.is_some(),
                "Choose an available tool in the 3D scene."
            );
            EditorView::Workspace {
                tab,
                captions: area == "captions",
                page,
                tool,
            }
        }
        "puppet" => {
            if b(a, "enabled") {
                let l = e
                    .current()
                    .filter(|l| l.pin_target() && !l.locked)
                    .context("Select an unlocked 2D layer or image plane")?;
                let pin = s(a, "pin");
                ensure!(
                    pin.is_empty() || l.pins().iter().any(|p| p.id == pin),
                    "Unknown pin on this layer."
                );
                ensure!(e.live, "Resume live preview to pose artwork");
                ensure!(e.focus.selected.len() == 1, "Select one artwork layer to pose");
                e.focus.workspace = if l.world() {
                    Workspace::World
                } else {
                    Workspace::Canvas
                };
            }

            EditorView::Puppet {
                enabled: b(a, "enabled"),
                pin: s(a, "pin").into(),
            }
        }
        "canvas" => {
            ensure!(!e.scene()?.is_set, "A Set has a 3D view only");
            ensure!(
                (0.25..=12.).contains(&n(a, "zoom", 1.))
                    && n(a, "panX", 0.).abs() <= 0.5
                    && n(a, "panY", 0.).abs() <= 0.5,
                "Use 0.25–12× magnification and a center offset within half the frame."
            );
            e.focus.workspace = Workspace::Canvas;

            EditorView::Canvas {
                zoom: n(a, "zoom", 1.) as f32,
                pan: [n(a, "panX", 0.) as f32, n(a, "panY", 0.) as f32],
            }
        }
        "reframe" => {
            ensure!(
                a["enabled"].is_boolean() && !e.scene()?.is_set,
                "Choose Layout or Reframe in a Scene"
            );
            ensure!(
                !b(a, "enabled") || e.current().is_some_and(|l| l.camera_rect() && !l.locked),
                "Select an unlocked camera or feed first"
            );
            e.focus.workspace = Workspace::Canvas;

            EditorView::Reframe(b(a, "enabled"))
        }
        "plane" | "grid" => {
            ensure!(
                s(a, "mode") != "plane" || !e.scene()?.is_set,
                "A Set has no 2D canvas"
            );
            ensure!(
                a["enabled"].is_boolean(),
                "Choose whether to display this overlay"
            );
            e.focus.workspace = Workspace::World;

            if s(a, "mode") == "plane" {
                EditorView::Plane(b(a, "enabled"))
            } else {
                EditorView::Grid(b(a, "enabled"))
            }
        }
        "guides" => {
            let guide = GUIDE_NAMES
                .iter()
                .find(|v| v.0 == s(a, "guide"))
                .context("Choose a known canvas guide")?
                .1;
            e.last_guide = guide.into();
            e.guides = if b(a, "enabled") {
                guide.into()
            } else {
                String::new()
            };

            EditorView::Refresh
        }
        "pose" | "home" | "camera" => {
            let view = match s(a, "mode") {
                "pose" => input_pose(a)?,
                "camera" => Lens::from_layer(
                    e.scene()?
                        .layer(s(a, "group"))
                        .filter(|l| l.kind == "camera")
                        .context("Choose a camera in the current Scene.")?,
                    t,
                ),
                _ => Lens::default(),
            };
            ensure!(view.roll.is_finite() && view.roll.abs() <= 3600., "Invalid roll");
            let target = if view.eye.distance_squared(view.target) < 1e-9 {
                view.eye + glam::Vec3::Z
            } else {
                view.target
            };
            e.focus.inspect = Lens {
                eye: view.eye,
                target,
                roll: view.roll,
                ..e.focus.inspect
            };
            e.focus.workspace = Workspace::World;

            EditorView::Refresh
        }
        _ => bail!("Unknown editor view"),
    };
    e.focus.workspace = e.focus.workspace.editing();
    Ok(change)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_navigation_leaves_the_playhead_alone() -> Result<()> {
        let mut e = Editor::empty(Arc::new(Catalog::load()?));
        e.file = Some("test.mvstudio".into());
        e.add_source("Stage", false, 160)?;
        e.seek(23);
        e.focus.playing = true;
        assert!(open(&mut e, &json!({"view":"unknown"}), 91).is_err());
        assert_eq!(e.focus.time, 23);
        assert!(e.focus.playing);
        assert!(timeline(&e, &json!({"action":"typo"})).is_err());
        for mode in PropertyView::ALL {
            assert_eq!(
                timeline(&e, &json!({"action":mode.code()}))?,
                TrackView::Properties(mode)
            );
        }
        Ok(())
    }
}
