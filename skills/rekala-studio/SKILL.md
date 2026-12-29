---
name: rekala-studio
description: Generate entire editable projects from a blank timeline or revise music videos, animation, explainers and shorts in the standalone Rekala Studio app via its local MCP server. Use for .rekala projects, .rekalapackage transfers, Puppet pin animation, original .rekalalook shaders and GPU effects, mesh slots, .rekalamat materials and model import, creative direction with editable 3D and 2D shots, Python authoring, declarative JSON for Scenes and reusable 3D Sets, free-angle inspection, staged edits, scene assembly, rigging, scripted objects, keyframes, pins, live review, export and MCP troubleshooting.
---

# Rekala Studio

Check `get_context` and `tools/list` on the active project before editing. For new shaders use the [WGSL templates](assets/looks) or `create_script(language="wgsl", ...)`.

Let Rekala Studio create and save project files (`.rekala`) and materials (`.rekalamat`). Use the paths the editor returns. Use `.rekalascene` for a scene document, `.rekalapackage` to transfer scenes with their assets, `.rekalalook` for a shader and `.rekalafont` for a bitmap font. Start Look declarations with `// rekala:` and Scripted Object declarations with `# rekala:`.

Collaborate in the artist's visible editor. Leave the work easy to explore, scrub and change. Keep media and project code local unless the user requests sharing.

When someone is watching Rekala Studio, a temporary `review_scene` or `review_set` image is visible to you alone. Tell them what you are testing and share a useful frame while you work. For a commissioned new project, put the first usable shot on the timeline once it works. If the editor is still idle on the blank opening frame, show that shot in the canvas. Respect an artist's current selection and playback. Read the [visible editing workflow](references/project.md#keep-the-artist-in-the-loop).

## Prefer declarative editing

**Always prefer [declarative editing](references/declarative.md) when it can express the request.** Reserve individual editing commands for a small, isolated adjustment, such as correcting one typo or nudging one existing keyframe. Judge the whole request. Retiming a chorus or animating a single camera belongs in a document. Never split that work into a series of MCP writes per layer, property or keyframe.

Read the current state, then describe the intended changes in version 2 JSON. Generate the document in any language and group related edits into one pass.

- **One Scene or Set** — `read_scene` → `propose_scene` → review → `apply_scene`. Keep the document header and change only the affected fields. When replacing a track, preserve all existing keyframes outside the requested edit.
- **New project, new media or changes across sources** — `read_project` → `compose_project`. One document can define Sets, place them in Scenes, animate cameras and assemble the cut. See the [two-shot example](examples/duet/duet.json).
- **Model materials** — When `get_context.supportsSurfaceMaterials` is true, use [material slots and Surface Rekala Looks](references/surfaces.md). Discover slots, original maps and shader inputs with `inspect_materials`. Define the images, shader, shared `.rekalamat` assets, slot assignments and local keys in **one** `compose_project` document. Check usage before a shared edit. For one object's change use a slot override or an independent copy. Review the changed slot and a second user at several ticks. See the [runnable example](examples/materials/preview.py).

If validation fails, check the reported field against the live schema, fix the document and retry. If a specific operation has no document equivalent, use its MCP tool for that step, reread the affected state and continue declaratively. Continue to inspect the result, listen to the audio and use `save_project` or export tools when authorized.

## Inspection and special operations

- To bend a drawing or animate a cutout, define [Puppet pins](references/puppet.md) and their keys directly on the layer. Use `edit_puppet` for a single adjustment. Check the rest pose, peak bend and in-between.
- To move a Scene, Set or assets across projects, [inspect and transfer a .rekalapackage](references/packages.md). Check which dependencies the selection will include before exporting. Keep imported Python disabled for human review.
- For the audience's picture use `review_scene`. For the geometry inside that Scene use `review_scene(view="3d", eye=[0,6,0], aim=[0,0,0], fov=42)`. This example looks down at the origin. Choose the actual angle from the objects and the question you need to answer.
- For a Set on its own use `review_set` with a Set source ID. Both 3D views support eye, aim, vertical fov and roll. Omit the pose to fit. Inspect the parent Scene output as well. Preserve the artist's viewport. [Inspection and comparisons](references/review.md).
- Proposals and overviews return `reviewTool` and `review`. Call the named tool with those arguments. Inspect the returned image before judging the edit.

## When the artist commissions a whole video

Take the brief through a complete first cut. The artist can give feedback once they see it. **Use code to direct the film.** Read the [whole-project workflow](references/project.md) first. With `get_context.projectDocumentVersion=2`, the fastest route is `read_project` → generate the project with your own Python modules → `compose_project(action="apply")` → watch, listen and revise. One change can create the main timeline, all linked scenes, generated assets, lighting, typography, effects, audio and keyed performances. Use as many passes as the work needs. Keep a draft for the artist only when they ask to decide before application.

- Work from a shared cue sheet. Let a beat, syllable or physical contact drive different parts of the shot. Write reusable generators for a location, character performance or graphic idea. Use a script to evaluate the motion, reduce it to useful keys and check the result in Rekala Studio. Keep the source with the project.
- Build what the idea calls for, even when the catalog has no matching item. You can generate geometry and textures, design typography, synthesize a cue, solve a pose, compile an original Rekala Look or create a new reusable object. If an attempt fails, use Studio's field path and live schema to fix it. Do not simplify the artistic brief to make the API easier to call.
- The [worked production](examples/side_a/direct.py) demonstrates one method. It creates its own 3D set and soundtrack. Invent the visual language for each commission. The example’s art, length and structure are specific to that example.

## Direct the shot

For a new piece with a supplied track, listen to the actual track and inspect the supplied art. Decide what the viewer should notice and how that changes on a musical or narrative cue. Explore a distinctive image, motion and rhythm before browsing presets. Try a representative beat in the player and evaluate it in motion. For a small revision, go straight to the issue.

- For a vocal piece, verify the meaning and speaker of the lines you feature. Check the words on screen against the actual recording, including repeated choruses. A viewer can read large, beat-synced lettering as a translation. Let the art carry a metaphor if its wording would change the lyric. Keep fictional signage visually distinct from lyric captions.
- Aim for the best idea, even if it needs new art, geometry, typography, a new object type or a new transition. The palette is a starting point. Follow the artist's constraints on generation and source assets.
- Use Studio objects and keys for placement, staging, pose, framing, text, timing, visibility, lighting and layer order wherever these realize the idea. Use [score.py](scripts/score.py) or your own tools to generate readable tracks. Keep artistic timing on the timeline.
- If the appearance or behavior needs something new, build just that reusable primitive. Give instances named controls, sensible defaults, units, and separate native transforms and visibility. Let a human retime or restyle it in the editor. Avoid rendering a whole precomposed sequence as a single layer, duplicating a layer just for each entrance, or hiding the song clock in code.
- **You can make original `.rekalalook` files.** Design the shot first. When a built-in cannot express the intended look, use the [bundled shader kit](references/materials.md) to write and test an effect, animated 2D graphic, sky or material. You do not need the app repository. Reuse the smallest useful look, expose named controls and key its instances in Rekala Studio. If a normal camera, prop, light, mask or key can do the job, keep it on the timeline. A swinging door belongs on a hinge when you need parallax. A light leak across the lens can be a shader.
- Rekala Studio uses the same wgpu renderer for preview and export. A Python object can return local geometry or a single drawing. Set `"timeDependent":false` for 2D/3D generators driven entirely by parameters, text and dimensions. Use a full-frame script only when the result genuinely depends on incoming pixels. Check live frames and counters before changing the artist's work to address a performance problem.
- Native projects load GPU materials automatically after integrity checks. Leave Python approval to the artist. Rekala Studio asks once per interactive open if Python extensions are present. Inspect `list_assets` before relying on them. See [workspace extensions](references/workspace.md#extending-the-palette).

## Read the edit at the right scale

For the big picture, use `scene_overview(source="main",mode="outline")`. Follow a relevant placement with `scene_overview(source=placement)`. Inspect the direct layers, timing and sample text. Send its `review` object to the named `reviewTool` and look at the pictures. Drill into `events` or `animation` only where needed. For a single local change, start at the artist's selected layer or pin. Use `get_context(mode="brief")` for repeated checks after confirming the full context. Read [the shot editing recipes](references/editor.md) for exact calls, clocks, limits and common mistakes.

## Build or revise one Scene or Set

When `get_context.sceneDocumentVersion` is 2, use the [scene document workflow](references/documents.md) for edits within a single source, including animations on one layer.

1. `read_scene` gives a source-local document. Use `mode="structure"` first for a large scene. Inspect `uses`, existing keys, locked fields and any pending `sceneProposal`. `source="new"` starts an empty source.
2. Keep the exact `version`, `base` and `source`. Write a sparse edit by ID or generate the layout as data. Call `propose_scene` with the reviewed revision. Read the diff against the live scene. If `unchanged` is true, check whether a proposal still exists before continuing. An error names the field to fix.
3. Pass its `review` to the named `reviewTool`. Inspect the image, compare existing work with `take="compare"` and check the parent mix with `review_audio`. To fix a draft, use its `proposal` on both `read_scene` and `propose_scene`. Recheck the new version at the same ticks. The [worked example](references/documents.md#try-a-two-second-camera-move) shows how to catch and correct a framing problem.
4. When authorized, `apply_scene` commits the exact reviewed proposal in one undo step. If the artist wants to review first, leave it pending under **Edit → Review scene proposal**. A conflicting live edit invalidates the proposal. Reread and reconcile changes. Never update a stale stamp by hand.

## Look at each shot as you make it

After a meaningful visual change, call `review_scene` for a Scene or `review_set` for a Set and **inspect the returned image** before moving on. Batch related edits into a beat. For an existing shot, look first so you can tell what improved. A successful command, a path or a list of keys only confirms what the tool did. If your client only shows text, open the JPEG at `output` with an image viewer while the link is live.

- For a new scene, start with the automatic sheet. Follow the viewer's eye from the entrance through the handoff. Check a problem at its exact tick, then sample its neighbors with `mode="motion"`. Use `mode="cuts"` around edit points. Check nested work in the parent composition too.
- For composition or caption clearance, [request a guide](references/review.md#check-framing-with-guides) directly with `review_scene(frame=t,guide="current")` or a named guide such as `"shorts"`. Inspect the clean shot at the same tick too. Leave the artist’s viewer alone. Reserve `capture_workspace` for questions about the editor UI.
- Review a pending take with `take="compare"` before keeping it. For a change that commits immediately, capture a single take first and pass its `reviewId` as `baseline` afterwards. Both comparisons show the same ticks side by side without moving the artist’s playhead.
- Identify what is visible at a specific tick. Check framing, contact, occlusion and legibility against the brief. If something fails, correct the responsible layer or keys and **look again at those same ticks and surrounding motion**. Repeat until the issue is resolved. Leave a good shot alone. Preserve the artist’s pending work and any review-before-saving or no-render instructions.
- For a lyric, lip movement or musical cut, [listen with `review_audio`](references/audio.md#listen-to-a-cue) before placing keys. Check the same ticks with `review_scene` and listen again after a timing edit. Use a placement path to hear the parent song. A contact sheet is silent and the loudest tick may be a drum. If you cannot hear the excerpt, say what remains unverified. For full-speed sync, play a short `render_range` output when the artist permits rendering.

See [visual review](references/review.md) for sampling, A/B examples, stale results and long jobs.

## Connect and edit

1. Use the project-specific stdio server. Call `get_context` and `project_info`. Check the exact folder, ID, frame count, audio, selection, playback, drag state, pending take, unsaved work, render and revision. If the attached server points elsewhere or lists outdated tools, use [Connecting Studio](references/connection.md). Never silently edit a different project.
2. When `workspace` is true, use [native editing recipes](references/workspace.md) to identify controls for the document. For a new piece, use the first scene like any other. For an existing edit, preserve the artist’s timeline. Check `clockSource`, `sceneSource` and `independentTimeline`. Use [scene workflows](references/scenes.md) for linked shorts, parent audio and live 3D planes. Each layer has its own row and can overlap other layers. Read `get_context.pictureClips` for video and scene IDs sorted by time, `list_scenes` for the placement tree (root first), `list_scene_sources` for reusable definitions and `list_assets` for imports. Check `list_audio` for the song, guide pin, nested mixes and active solos. Placing a recording in an empty project creates its first scene. Use `list_controls(frame, mode="summary")` and `list_properties(group, query)` to discover editable channels. Read the full control for keys, limits and units. For a mixed-media brief, make the 3D staging visible in the camera work. See [depth, motion and effects](references/optics.md) for the editable lens, effect discovery and testing.
3. For an existing shot, locate explicit time, selection or `activeMark.frame` as appropriate. The artist may scrub away from a pin. Preserve playhead, view, locks, pending work and unsaved edits. Stay read-only for advice. Call `get_context` on the same connection immediately before **each write**, including a seek, and use the reviewed revision. Stop on unexpected changes and reconcile. Check the live state before retrying a timeout.
4. Use public MCP calls for all editor mutations. Project-owned source media, meshes and script files are ordinary files. The editor manages manifests, internal transport, history and caches. The individual structural tools and direct project application commit immediately. Scene and project previews stay separate until applied. For a small, isolated key or text adjustment, use a key or text proposal for A/B review. After checking, keep and save authorized work. Leave B pending if the artist wants to review first. A save includes all committed changes in memory.
5. `open_scene(scene=placementPath)` and `inspect_control` reveal an exact property. `open_scene(scene="parent")` moves up one level. `main` returns directly to the project scene. Use `capture_workspace` for the artist's interface once live `shotFrame` and `shotRevision` match. For a clean picture, `review_scene` defaults to the open scene. After resolving drafts, `preview_frame` and inclusive `render_range` default to the starting scene. Specify `source` deliberately. A source ID uses local ticks and its own mix. A placement path uses the trimmed child picture, parent ticks and the outer timeline’s audio. Poll `job_status` for exports through completion. Report the saved project, range, review state and any limitations.

Use `open_view(view="canvas")` to show the editable local picture. Use `open_view(view="shot")` for Preview. When you enter through a placement, Preview includes its scale, surrounding layers and parent effects at the current tick. Check `displayScene` and `displayFrame` in `get_context` to identify the composition on screen. Opening an independent source by ID drops that placement context. Avoid moving the artist's view for an ordinary review request.

`set_preview` controls how still frames are displayed. It does not switch tabs. With `mode="auto"` a completed `preview_frame` can replace the live monitor image when project, Scene and frame match. A requested guide appears only in the PNG. Watch for `shotSource="review"`. With `mode="live"` the monitor stays interactive. If the artist has paused live preview, leave it paused.

## Further reading

- For [timed captions, native type styles and syllables](references/editor.md#text-and-timed-lyrics), use the actual vocal and verify how words read. For [beat accents, easing, ramps, normalization and ducking](references/editor.md#timing-and-dynamics), compare the timing and actual output after applying edits.
- For [output crops, grading, LUTs and motion tracking](references/editor.md#crop-grade-and-track), measure against the correct source and inspect the composited frame. See [3D handles and preview playback](references/editor.md#3d-handles-and-playback) for spotlights, axis sizing and script controls.

- For a single split or trim with `edit_clips`, pass explicit layer IDs. Use `split_selected` to cut only those layers, `trim_start` or `trim_end` to align them to the playhead. Include a signed `offset` to keep their spacing instead. Check [timing and linked sound](references/video.md#keep-a-selection-in-sync) before committing.
- For titles and lyrics, call `list_fonts`. Use project fonts for portability. A real newline in `content` keeps two lines on one text layer. Use separate layers when the entrances differ. Check the longest line on the actual canvas.

- For setup, use [connection and stdio client](references/connection.md) and [workspace recipes](references/workspace.md).
- For the music guide, dB keys, pan, muting, solo, embedded streams, timing links, sound transitions and WAV stems, use [audio editing](references/audio.md). Preview volume is a personal setting across projects. Leave it alone unless the user explicitly requests a listening change.
- To show 3D over footage in the same scene, put the camera above it and set **Camera → Background → Transparent**. This uses the camera’s `backgroundMode` and leaves other cameras alone.
- Check `list_assets` before importing. Reuse the ID of linked footage. If a file is missing or changed, [resolve media issues](references/video.md#resolve-media-issues) with the artist. Confirm a different take only after they approve that specific replacement. See [video editing and delivery](references/video.md) for timing, proxies and export.
- For placement, retiming and compositing, see [the timeline, nested scenes and transitions](references/scenes.md). Start with one timeline. Each scene has one 3D world. Nest only where separate staging or reusable, independently framed layers help the cut.
- For a reusable 3D room, props or shared lights, use [Sets](references/sets.md). Put definitions in `sets` and add a `kind="set"` layer in each scene or Set that uses one. Placements loop independently. Keep cameras and audio in the scene. Review the actual camera after editing a shared Set.
- For a packaged, append-only set of new sources, [import a native composition](references/compositions.md) through MCP. The example includes a camera, an insert between 3D layers, an animated object and a reusable portrait scene.
- For existing techniques, see [Studio packs and sound-driven animation](references/packs.md). Choose the shot first. Reuse an ingredient if it fits, then adjust its controls and timing. Create an editable primitive when the idea needs one.
- To make, attach or update a GPU look, see [authoring .rekalalook files](references/materials.md). Use WGSL directly in a portable `.rekalalook` file. Rekala Studio checks and compiles it locally.
- For models, including Unity prefabs and lilToon characters, read the [model transfer notes](references/unity-export.md). Test material slots and animated joints in the actual scene.
- For credit cards, illustrated lyrics and readable interfaces, use [editable type and lettering](references/lettering.md).
- [Command reference](references/tools.md) covers the current MCP and how to mirror a manual gesture. [Editing recipes](references/editing.md) and [field notes](references/field-notes.md) cover timing and common problems.
