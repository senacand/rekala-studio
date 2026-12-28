// SPDX-License-Identifier: MPL-2.0
//! One registry owns wire names, revision guards and placement clocks. Adding an
//! operation here also requires an arm in the exhaustive session dispatcher.
use anyhow::{Result, bail};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Clock {
    /// The handler resolves its own scope, or accepts source-local time.
    Handler,
    /// Translate frame and key timestamps. Clip start and duration stay local.
    Frame,
    /// Also translate first/last (inclusive) from the placement clock.
    Range,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Access {
    Read,
    Guarded,
}

macro_rules! operations {
    ($( $variant:ident => ($wire:literal, $access:ident, $clock:ident), )*) => {
        #[derive(Clone,Copy,Debug,PartialEq,Eq)]
        pub(super) enum Operation { $( $variant, )* }

        impl Operation {
            pub fn parse(name:&str) -> Result<Self> {
                match name {
                    $( $wire => Ok(Self::$variant), )*
                    "" => bail!("Missing operation"),
                    _ => bail!("Unknown operation {name}"),
                }
            }
            pub fn name(self) -> &'static str {
                match self { $( Self::$variant => $wire, )* }
            }
            pub fn requires_context(self) -> bool {
                match self { $( Self::$variant => Access::$access == Access::Guarded, )* }
            }
            pub fn clock(self) -> Clock {
                match self { $( Self::$variant => Clock::$clock, )* }
            }
            #[cfg(test)]
            const ALL:&[Self] = &[$( Self::$variant, )*];
        }
    }
}

operations! {
    ImportPackage => ("import_package", Guarded, Frame),
    ExportPackage => ("export_package", Guarded, Frame),
    PackageStatus => ("package_status", Read, Frame),
    CancelPackage => ("cancel_package", Guarded, Frame),
    ListPacks => ("list_packs", Read, Frame),
    ApplyPackItem => ("apply_pack_item", Guarded, Frame),
    TrackVideo => ("track_video", Read, Frame),
    ApplyMotion => ("apply_motion", Guarded, Frame),
    ImportTimeline => ("import_timeline", Guarded, Frame),
    ImportComposition => ("import_composition", Guarded, Frame),
    EditPin => ("edit_pin", Guarded, Frame),
    PreviewCache => ("preview_cache", Guarded, Frame),
    NavigateTimeline => ("navigate_timeline", Guarded, Range),
    EditPuppet => ("edit_puppet", Guarded, Handler),
    GetContext => ("get_context", Read, Handler),
    InspectMaterials => ("inspect_materials", Read, Handler),
    EditMaterial => ("edit_material", Guarded, Frame),
    ProjectInfo => ("project_info", Read, Frame),
    SetProjectFormat => ("set_project_format", Guarded, Frame),
    SetFraming => ("set_framing", Guarded, Frame),
    EditSceneSource => ("edit_scene_source", Guarded, Frame),
    EditScene => ("edit_scene", Guarded, Frame),
    EditSceneLayer => ("edit_scene_layer", Guarded, Frame),
    EditObject => ("edit_object", Guarded, Frame),
    EditFolder => ("edit_folder", Guarded, Frame),
    CopyObjects => ("copy_objects", Guarded, Frame),
    DeleteObjects => ("delete_objects", Guarded, Frame),
    PlaceLayer => ("place_layer", Guarded, Frame),
    TransformObjects => ("transform_objects", Guarded, Frame),
    ArrangeLayer => ("arrange_layer", Guarded, Frame),
    MoveRow => ("move_row", Guarded, Frame),
    SetLayer => ("set_layer", Guarded, Frame),
    AnalyzeAudio => ("analyze_audio", Read, Frame),
    ListBeats => ("list_beats", Read, Handler),
    EditBeats => ("edit_beats", Guarded, Handler),
    EditAudio => ("edit_audio", Guarded, Frame),
    ListCaptions => ("list_captions", Read, Frame),
    EditCaptions => ("edit_captions", Guarded, Frame),
    ExportCaptions => ("export_captions", Guarded, Frame),
    ImportCaptions => ("import_captions", Guarded, Frame),
    ListAudio => ("list_audio", Read, Frame),
    EditVideo => ("edit_video", Guarded, Frame),
    SetSoundtrack => ("set_soundtrack", Guarded, Frame),
    SetAudioTransition => ("set_audio_transition", Guarded, Frame),
    EditClips => ("edit_clips", Guarded, Frame),
    ReviewAudio => ("review_audio", Read, Handler),
    ReviewScene => ("review_scene", Read, Handler),
    ReviewSet => ("review_set", Read, Handler),
    ReadProject => ("read_project", Read, Handler),
    ReadScene => ("read_scene", Read, Handler),
    ExportDocument => ("export_document", Guarded, Handler),
    ComposeProject => ("compose_project", Guarded, Frame),
    ProposeScene => ("propose_scene", Guarded, Frame),
    ApplyScene => ("apply_scene", Guarded, Frame),
    ProposeKeys => ("propose_keys", Guarded, Frame),
    ProposeText => ("propose_text", Guarded, Frame),
    ApplyDraft => ("apply_draft", Guarded, Frame),
    SceneOverview => ("scene_overview", Read, Handler),
    ListScenes => ("list_scenes", Read, Frame),
    ListSceneSources => ("list_scene_sources", Read, Frame),
    ListLayers => ("list_layers", Read, Frame),
    ListProperties => ("list_properties", Read, Frame),
    ListChannels => ("list_channels", Read, Frame),
    ListControls => ("list_controls", Read, Frame),
    ReadControl => ("read_control", Read, Frame),
    FindControls => ("find_controls", Read, Handler),
    EditTrack => ("edit_track", Guarded, Range),
    EditKeys => ("edit_keys", Guarded, Frame),
    ListInstances => ("list_instances", Read, Handler),
    InspectControl => ("inspect_control", Guarded, Frame),
    FrameSelection => ("frame_selection", Guarded, Frame),
    ListAssets => ("list_assets", Read, Frame),
    ImportAsset => ("import_asset", Guarded, Frame),
    CreateScript => ("create_script", Guarded, Frame),
    EditAsset => ("edit_asset", Guarded, Frame),
    CancelImport => ("cancel_import", Guarded, Frame),
    ListTransitions => ("list_transitions", Read, Frame),
    SetTransition => ("set_transition", Guarded, Frame),
    SetLayerTransition => ("set_layer_transition", Guarded, Frame),
    ListFonts => ("list_fonts", Read, Frame),
    ListTextStyles => ("list_text_styles", Read, Frame),
    SetMaterial => ("set_material", Guarded, Frame),
    SetFont => ("set_font", Guarded, Frame),
    ApplyGrade => ("apply_grade", Guarded, Frame),
    EditTextStyle => ("edit_text_style", Guarded, Frame),
    ListCurves => ("list_curves", Read, Frame),
    ListEffects => ("list_effects", Read, Frame),
    History => ("history", Guarded, Frame),
    SaveProject => ("save_project", Guarded, Frame),
    OpenScene => ("open_scene", Guarded, Frame),
    OpenView => ("open_view", Guarded, Frame),
    SelectObjects => ("select_objects", Guarded, Frame),
    SetEditorTheme => ("set_editor_theme", Guarded, Frame),
    SetEditorView => ("set_editor_view", Guarded, Frame),
    SetPreviewVolume => ("set_preview_volume", Guarded, Frame),
    SetPreview => ("set_preview", Guarded, Frame),
    SetVisibility => ("set_visibility", Guarded, Frame),
    CreateObject => ("create_object", Guarded, Frame),
    AddEffect => ("add_effect", Guarded, Frame),
    AddCameraFeed => ("add_camera_feed", Guarded, Frame),
    AddArtwork => ("add_artwork", Guarded, Frame),
    RemoveEffect => ("remove_effect", Guarded, Frame),
    RemoveCameraFeed => ("remove_camera_feed", Guarded, Frame),
    RemoveArtwork => ("remove_artwork", Guarded, Frame),
    EditLayerRange => ("edit_layer_range", Guarded, Frame),
    JobStatus => ("job_status", Read, Frame),
    RenderRange => ("render_range", Guarded, Handler),
    PreviewFrame => ("preview_frame", Guarded, Handler),
    CaptureWorkspace => ("capture_workspace", Guarded, Frame),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::media::formats;
    use anyhow::{Context, ensure};
    use serde_json::{Value, json};
    use std::{
        collections::{BTreeMap, BTreeSet},
        path::Path,
        process::Command,
    };

    #[test]
    fn wire_names_round_trip() -> Result<()> {
        for op in Operation::ALL {
            assert_eq!(*op, Operation::parse(op.name())?);
        }
        assert!(Operation::parse("").is_err());
        assert!(Operation::parse("unsupported").is_err());
        Ok(())
    }

    fn extensions(groups: &[&[&str]]) -> BTreeSet<String> {
        groups
            .iter()
            .flat_map(|group| group.iter().map(|ext| format!(".{ext}")))
            .collect()
    }

    #[test]
    #[ignore = "Requires the packaged Python runtime or REKALA_STUDIO_TEST_PYTHON"]
    fn stdio_matches_app() -> Result<()> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let runtime = std::env::var_os("REKALA_STUDIO_TEST_PYTHON")
            .unwrap_or_else(|| crate::runtime::python(&root.join("Runtime")).into_os_string());
        let check = Command::new(runtime)
            .current_dir(root)
            .args([
                "-I",
                "-B",
                "-X",
                "utf8",
                "tools/bridge/test_bridge.py",
                "--contract",
            ])
            .output()
            .context("Run stdio contract check with packaged Python")?;
        ensure!(
            check.status.success(),
            "Could not read bridge contract. {}",
            String::from_utf8_lossy(&check.stderr)
        );
        let schema: Value = serde_json::from_slice(&check.stdout)?;
        let tools: BTreeMap<_, _> = Operation::ALL
            .iter()
            .map(|op| (op.name(), !op.requires_context()))
            .collect();
        assert_eq!(schema["version"], env!("CARGO_PKG_VERSION"));
        assert_eq!(schema["tools"], json!(tools));
        assert_eq!(schema["audio"], json!(extensions(&[formats::AUDIO])));
        assert_eq!(schema["video"], json!(extensions(&[formats::VIDEO])));
        assert_eq!(
            schema["media"],
            json!(extensions(&[
                formats::AUDIO,
                formats::VIDEO,
                formats::IMAGE,
                formats::MODEL,
                formats::FONT,
                &[formats::BITMAP_SOURCE],
                &[formats::SCRIPT, formats::LUT],
                &formats::LOOK.extensions(),
                &formats::MATERIAL.extensions(),
            ]))
        );
        Ok(())
    }
}
