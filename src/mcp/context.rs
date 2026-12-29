// SPDX-License-Identifier: MPL-2.0
//! Information for get_context. The bridge refreshes the brief form before
//! writes, so avoid scanning assets, sorting clips or building full object data
//! there. The full form deliberately includes everything from the brief form.
use super::*;
use scope::Scope;

fn extend(info: &mut Value, fields: Value) -> Result<()> {
    let Value::Object(extra) = fields else {
        bail!("Invalid context fields")
    };
    info.as_object_mut().context("Invalid context")?.extend(extra);
    Ok(())
}

pub(super) fn snapshot(e: &Editor, full: bool, gpu: &Gpu) -> Result<Value> {
    let sc = e.scene()?;
    let t = e.focus.time;
    let mut info = e.details();
    let [sw, sh] = sc.dimensions(&e.project);
    info["sceneWidth"] = json!(sw);
    info["sceneHeight"] = json!(sh);
    info["autoDuration"] = json!(e.focus.parents.is_empty() && b(&sc.meta, "autoDuration"));
    info["undoAvailable"] = json!(e.can_undo());
    info["redoAvailable"] = json!(e.can_redo());
    let rate = Rate::from_code(e.project.rate)?;
    info["outputFps"] = json!(rate.fps());
    info["outputRate"] = json!(format!("{}/{}", rate.num, rate.den));
    info["timelineFps"] = json!(60);
    let q = scope::Scope::current(e)?;
    let now = q.origin.saturating_add(t);
    let channel = if e.focus.channel.is_empty() {
        String::new()
    } else {
        format!("{}.{}", e.focus.primary(), e.focus.channel)
    };

    let controls = if crate::documents::pristine(&e.project) {
        0
    } else {
        e.project.sources.iter().map(|u| u.layers.len()).sum::<usize>()
    };
    extend(
        &mut info,
        json!({
            "version":env!("CARGO_PKG_VERSION"),
            "projectPath":e.file.as_deref().map(display_path),
            "projectFolder":display_path(&e.root),
            "projectDocumentVersion":2,
            "sceneDocumentVersion":2,
            "supportsSurfaceMaterials":true,
            "surfaceMaterialVersion":1,
            "workspace":true,
            "gpu":gpu.name,
            "supportsAudioReview":true,
            "supportsSceneReview":true,
            "supportsSetReview":true,
            "supports3DReview":true,
            "canvasGuides":!e.guides.is_empty(),
            "canvasGuide":crate::viewport::guide_code(&e.last_guide),
            "reviewGuides":crate::viewport::GUIDE_NAMES.map(|(id,_)|id),
            "controls":controls,
            "showDraft":false
        }),
    )?;
    extend(
        &mut info,
        json!({
            "scene":q.path,
            "source":sc.id,
            "sceneName":sc.name,
            "sceneFirst":q.first,
            "sceneLast":q.last,
            "sceneSource":sc.id,
            "sceneFrame":t,
            "clipFrame":now.saturating_sub(q.first),
            "frame":now,
            "frames":e.project.source(&q.clock).map_or(sc.ticks,|c|c.ticks),
            "clockSource":e.focus.parents.first().map_or(&e.focus.source,|a|&a.source),
            "editingScene":q.path,
            "parentScene":e.focus.parents.last().map(|x|&x.source),
            "editingSet":sc.is_set,
            "isSet":sc.is_set,
            "view":e.focus.workspace.view_name(),
            "group":e.focus.primary(),
            "channel":channel,
            "playing":e.focus.playing
        }),
    )?;
    if full {
        describe_timeline(&mut info, e, sc, &q, now)?;
        describe_playback(&mut info, e, sc)?;
        workspace::describe_focus(e, sc, &q, &mut info);
    }
    if let Some((id, proposal)) = proposals::pending(e) {
        if s(&proposal.report, "proposalScope") == "draft" {
            info["showDraft"] = json!(b(&proposal.report, "showDraft"));
            if full {
                info["hasDraft"] = json!(true);
                info["draftName"] = json!(proposal.label);
            }
        } else {
            info["sceneProposal"] = json!(id);
            info["proposalScope"] = proposal.report["proposalScope"].clone();
            info["proposalReviewTool"] = proposal.report["reviewTool"].clone();
        }
    }
    Ok(info)
}

fn describe_timeline(info: &mut Value, e: &Editor, sc: &Source, q: &Scope, now: i32) -> Result<()> {
    let mut picture = sc.layers.iter().filter(|l| l.picture_clip()).collect::<Vec<_>>();
    picture.sort_by_key(|l| l.start);
    let [sw, sh] = sc.dimensions(&e.project);
    info["pictureClips"] = json!(picture.iter().map(|l| &l.id).collect::<Vec<_>>());

    let selected_keys = e
        .focus
        .keys
        .iter()
        .take(200)
        .map(|k| {
            json!({
                "channel":format!("{}.{}",k.layer,k.property),
                "frame":k.time.saturating_add(q.origin)
            })
        })
        .collect::<Vec<_>>();
    extend(
        info,
        json!({
            "frameWidth":sw,"frameHeight":sh,
            "objects":sc.layers.iter().map(|l|describe(l,e.focus.time)).collect::<Vec<_>>(),
            "selectedKeys":selected_keys,
            "selectedObjects":e.focus.selected,
            "selected":e.focus.primary(),
            "selection":e.focus.selected,
            "timecode":timecode(now),
            "sourceIn":q.local(q.first),
            "placement":q.path,
            "rootClip":q.clock,
            "musicGuide":crate::audio::guide(&e.project,&e.focus).map(|(l,_)|&l.id),
            "marks":e.marks(),
            "loop":e.focus.looping,
            "playRange":e.focus.range,
            "dragging":e.in_gesture(),
            "projectFrames":e.project.source("main").map_or(0,|s|s.ticks),
            "hasDraft":false
        }),
    )
}

fn describe_playback(info: &mut Value, e: &Editor, sc: &Source) -> Result<()> {
    let cams = sc
        .layers
        .iter()
        .filter(|l| l.kind == "camera")
        .map(|l| &l.id)
        .collect::<Vec<_>>();
    let mut feeds = sc.output().map(|l| l.id.clone()).into_iter().collect::<Vec<_>>();
    feeds.extend(cams.iter().map(|k| k.to_string()));
    let targets = sc
        .layers
        .iter()
        .filter(|l| l.receives_fx())
        .map(|l| &l.id)
        .collect::<Vec<_>>();

    extend(
        info,
        json!({
            "editorEye":e.focus.inspect.eye,
            "editorAim":e.focus.inspect.target,
            "editorRoll":e.focus.inspect.roll,
            "editorFov":e.focus.inspect.fov,
            "previewBackend":"wgpu",
            "theme":if e.theme_light{"light"}else{"dark"},
            "previewVolume":(e.volume*100.).round() as i32,
            "previewRestoreVolume":(e.restore_volume*100.).round() as i32,
            "previewMuted":e.volume<=0.,
            "viewportTools":crate::viewport::shortcuts(e),
            "previewQuality":e.quality,
            "live":e.live,
            "reviewEnabled":e.auto_review
        }),
    )?;
    extend(
        info,
        json!({
            "supportsMoveRow":true,
            "supportsCameraFeeds":!sc.is_set,
            "supportsArtwork":true,
            "cameraSources":cams,
            "feeds":feeds,
            "targets":targets,
            "effectTypes":e.lib.all("effects").iter().map(|x|s(x,"id")).chain(e.project.assets.iter().filter(|a|s(a,"kind")=="lut"||s(a,"scriptType")=="effect").map(|a|s(a,"id"))).collect::<Vec<_>>(),
            "pythonScripts":e.project.assets.iter().filter(|a|crate::extensions::scripted(a)).count(),
            "pythonEnabled":e.project.assets.iter().filter(|a|e.project.grants.allowed(&e.root,a)).count(),

            "pythonReviewPending":false,
            "sceneCount":e.project.sources.len(),
            "layers":sc.layers.len()
        }),
    )
}
