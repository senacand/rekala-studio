// SPDX-License-Identifier: MPL-2.0
//! Describe placement once, before choosing an Inspector button or a menu entry.
//! A drag carries the neutral intent. The drop target supplies time and space.
use super::*;

pub(in crate::desktop) struct Offer {
    pub icon: Icon,
    pub title: &'static str,
    pub action: Action,
}
impl Offer {
    fn new((icon, title, action): (Icon, &'static str, Action)) -> Self {
        Self { icon, title, action }
    }
}

pub(in crate::desktop) struct Placement {
    pub primary: Offer,
    pub secondary: Option<Offer>,
    pub enabled: bool,
}
impl Placement {
    pub(in crate::desktop) fn drop_action(x: &Value) -> Action {
        let (kind, id) = (s(x, "kind"), s(x, "id"));
        match (kind, s(x, "scriptType")) {
            ("lut", _) | (_, "effect") => Action::AddFx(id.into()),
            (_, "transition") => Action::AddTransition(id.into()),
            ("font", _) => Action::Asset(id.into(), AssetAction::Font),
            ("material", _) => Action::Asset(id.into(), AssetAction::Material),
            (_, "surface") => Action::Asset(id.into(), AssetAction::Surface),
            (_, "world") => Action::Asset(id.into(), AssetAction::World),
            (_, "unity") => Action::Asset(id.into(), AssetAction::Unity),
            _ => Action::Asset(id.to_owned(), AssetAction::Place),
        }
    }

    pub(in crate::desktop) fn for_editor(a: &Value, e: &Editor) -> Self {
        Self::resolve(a, e.active().is_some_and(|sc| sc.is_set), e.current())
    }
    fn resolve(a: &Value, is_set: bool, active: Option<&Layer>) -> Self {
        let (kind, code, id) = (s(a, "kind"), s(a, "scriptType"), s(a, "id"));
        let sub = |v| Action::Asset(id.into(), v);
        let action = Self::drop_action(a);
        let destination = active.is_some_and(|l| l.kind == "camera" || l.canvas());
        let (icon, title, first, second) = match (kind, code) {
            ("image", _) if !is_set => (
                Icon::Canvas,
                "Add 2D layer",
                action,
                Some((Icon::Plane, "Add 3D plane", sub(AssetAction::Plane))),
            ),
            ("video", _) => (
                Icon::Clips,
                "Append",
                sub(AssetAction::Append),
                Some((Icon::Layers, "At playhead", sub(AssetAction::AtPlayhead))),
            ),
            ("image", _) | (_, "2d") if is_set => {
                (Icon::Plane, "Add 3D plane", sub(AssetAction::Plane), None)
            }
            ("material", _) => (Icon::Link, "Assign to slot…", action, None),
            ("audio", _) => (Icon::Music, "Add audio clip", action, None),
            ("font", _) => (
                Icon::Type,
                if active.is_some_and(|l| l.kind == "text") {
                    "Apply to selected text"
                } else {
                    "Add text with font"
                },
                action,
                None,
            ),
            (_, "transition") => (Icon::Transition, "Apply at nearest cut", action, None),
            (_, "world") => (Icon::World, "Use as environment", action, None),
            (_, "surface" | "unity") => (Icon::Plus, "Apply to selection", action, None),
            ("lut", _) | (_, "effect") => (
                Icon::Sparkles,
                if destination {
                    "Add to selection"
                } else {
                    "Add to Scene Output"
                },
                action,
                None,
            ),
            _ => (
                Icon::Plus,
                if is_set { "Add to Set" } else { "Add to scene" },
                action,
                None,
            ),
        };
        let valid = match (kind, code) {
            ("audio" | "lut", _) | (_, "transition" | "effect" | "world") => !is_set,
            (_, "surface" | "unity") => active.is_some_and(|a| a.world() && !a.locked),
            _ => true,
        };
        Self {
            primary: Offer {
                icon,
                title,
                action: first,
            },
            secondary: second.map(Offer::new),
            enabled: valid,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn choices(kind: &str, code: &str, is_set: bool) -> Placement {
        Placement::resolve(&json!({"id":"a","kind":kind,"scriptType":code}), is_set, None)
    }
    #[test]
    fn image_uses_canvas_or_plane_in_scene_and_only_a_plane_in_set() {
        let scene = choices("image", "", false);
        assert!(matches!(scene.primary.action, Action::Asset(id,AssetAction::Place) if id=="a"));
        assert!(matches!(
            scene.secondary,
            Some(Offer {
                action: Action::Asset(_, AssetAction::Plane),
                ..
            })
        ));
        for (kind, code) in [("image", ""), ("script", "2d")] {
            let set = choices(kind, code, true);
            assert!(matches!(set.primary.action, Action::Asset(_, AssetAction::Plane)));
            assert!(set.enabled && set.secondary.is_none());
        }
    }
    #[test]
    fn video_defaults_to_append_while_dragging_keeps_the_target_time() {
        let video = choices("video", "", false);
        assert!(matches!(
            video.primary.action,
            Action::Asset(_, AssetAction::Append)
        ));
        assert!(matches!(
            video.secondary,
            Some(Offer {
                action: Action::Asset(_, AssetAction::AtPlayhead),
                ..
            })
        ));
        assert!(matches!(
            Placement::drop_action(&json!({"kind":"video","id":"a"})),
            Action::Asset(_, AssetAction::Place)
        ));
    }
    #[test]
    fn scene_only_actions_are_disabled_in_sets() {
        for (kind, code) in [
            ("audio", ""),
            ("lut", ""),
            ("script", "effect"),
            ("script", "transition"),
            ("script", "world"),
        ] {
            assert!(choices(kind, code, false).enabled);
            assert!(!choices(kind, code, true).enabled);
        }
        assert!(!choices("script", "surface", false).enabled);
    }
}
