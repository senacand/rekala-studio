// SPDX-License-Identifier: MPL-2.0
//! Stable layer identifiers and their creation rules. A layer's actual space
//! can change later, e.g. an image projected onto a 3D surface. Use Layer's
//! predicates when editing or rendering an existing instance.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Family {
    Artwork,
    Video,
    Audio,
    Camera,
    CameraFeed,
    Mesh,
    Plane,
    Light,
    Model,
    Scene,
    Set,
    SceneOutput,
    Effect,
    ScriptedObject,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Kind {
    pub id: &'static str,
    pub title: &'static str,
    pub family: Family,
}

pub const TEXT: Kind = Kind::new("text", "Text", Family::Artwork);
pub const SOLID: Kind = Kind::new("solid", "Rectangle", Family::Artwork);
pub const ELLIPSE: Kind = Kind::new("ellipse", "Ellipse", Family::Artwork);
pub const IMAGE: Kind = Kind::new("image", "Image", Family::Artwork);
pub const VIDEO: Kind = Kind::new("video", "Video", Family::Video);
pub const AUDIO: Kind = Kind::new("audio", "Audio", Family::Audio);
pub const CAMERA: Kind = Kind::new("camera", "Camera", Family::Camera);
pub const FEED: Kind = Kind::new("feed", "Camera feed", Family::CameraFeed);
pub const CUBE: Kind = Kind::new("cube", "Cube", Family::Mesh);
pub const SPHERE: Kind = Kind::new("sphere", "Sphere", Family::Mesh);
pub const CYLINDER: Kind = Kind::new("cylinder", "Cylinder", Family::Mesh);
pub const FLOOR: Kind = Kind::new("floor", "Floor", Family::Mesh);
pub const PLANE: Kind = Kind::new("plane", "Plane", Family::Plane);
pub const DIRECTIONAL: Kind = Kind::new("directional", "Directional light", Family::Light);
pub const POINT: Kind = Kind::new("point", "Point light", Family::Light);
pub const SPOT: Kind = Kind::new("spot", "Spot light", Family::Light);
pub const MODEL: Kind = Kind::new("model", "3D model", Family::Model);
pub const SCENE: Kind = Kind::new("scene", "Scene", Family::Scene);
pub const SET: Kind = Kind::new("set", "Set", Family::Set);
pub const OUTPUT: Kind = Kind::new("output", "Scene Output", Family::SceneOutput);
pub const EFFECT: Kind = Kind::new("effect", "Effect", Family::Effect);
pub const SCRIPT: Kind = Kind::new("script", "Scripted Object", Family::ScriptedObject);

/// Order is visible in the declarative project description.
pub const ALL: &[Kind] = &[
    TEXT,
    SOLID,
    ELLIPSE,
    IMAGE,
    VIDEO,
    AUDIO,
    CAMERA,
    FEED,
    CUBE,
    SPHERE,
    CYLINDER,
    FLOOR,
    PLANE,
    DIRECTIONAL,
    POINT,
    SPOT,
    MODEL,
    SCENE,
    SET,
    OUTPUT,
    EFFECT,
    SCRIPT,
];

pub fn find(id: &str) -> Option<Kind> {
    ALL.iter().copied().find(|kind| kind.id == id)
}

/// Sets contain 3D placements, including projected artwork. The internal
/// Set preview output is created by add_source, never by placing a layer.
pub fn accepts_placement(is_set: bool, id: &str) -> bool {
    if !is_set {
        return true;
    }
    // Also handle project-defined layers, such as pack meshes.
    find(id).is_none_or(|kind| kind.can_place_in_set())
}

impl Kind {
    const fn new(id: &'static str, title: &'static str, family: Family) -> Self {
        Self { id, title, family }
    }
    pub fn can_place_in_set(self) -> bool {
        use Family::*;
        !matches!(self.family, Camera | CameraFeed | Audio | SceneOutput | Effect)
    }
    /// Effects use the owner's effect stack and have their own control catalogue.
    pub fn is_layer(self) -> bool {
        self.family != Family::Effect
    }

    pub(super) fn defaults(self) -> Option<Defaults> {
        use Family::*;
        let id = self.id;
        let (ty, space, component, art, controls, prefix) = match self.family {
            SceneOutput => ("SceneOutput", "effect", id, "", id, "out"),
            Camera => ("Camera", "effect", id, "", id, "cam"),
            CameraFeed => ("CameraFeed", "screen", id, "", id, "feed"),
            Artwork => ("Artwork", "screen", "", id, id, "art"),
            Video => ("Artwork", "screen", id, id, id, "art"),
            Audio => ("Audio", "audio", id, "", id, "obj"),
            Scene => ("Artwork", "screen", "composition", id, IMAGE.id, "art"),
            Set => ("Set", "world", id, "", CUBE.id, "set"),
            Light => ("Light", "world", id, "", id, "obj"),
            Mesh => ("Mesh", "world", id, "", id, "obj"),
            Plane => ("Mesh", "world", id, "", CUBE.id, "obj"),
            Model => ("Model", "world", id, "", CUBE.id, "obj"),
            ScriptedObject => ("ScriptedObject", "world", id, "", CUBE.id, "obj"),
            Effect => return None,
        };
        Some(Defaults {
            ty,
            space,
            component,
            art,
            controls,
            prefix,
        })
    }
}

/// Project-format fields shared by all members of one family.
pub(super) struct Defaults {
    pub ty: &'static str,
    pub space: &'static str,
    pub component: &'static str,
    pub art: &'static str,
    pub controls: &'static str,
    pub prefix: &'static str,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry_round_trips_and_set_placements_exclude_scene_only_layers() {
        for kind in ALL {
            assert_eq!(find(kind.id), Some(*kind));
            assert_eq!(kind.is_layer(), kind.defaults().is_some());
            assert_eq!(
                accepts_placement(true, kind.id),
                !matches!(kind.id, "feed" | "output" | "audio" | "camera" | "effect")
            );
        }
        assert_eq!(
            ALL.iter()
                .map(|k| k.id)
                .collect::<std::collections::HashSet<_>>()
                .len(),
            ALL.len()
        );
    }
}
