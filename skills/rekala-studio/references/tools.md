# Rekala Studio MCP operations

The default for authoring is [declarative editing](declarative.md). Send related changes in one Scene, Set or project document. Use individual editing commands only for small, isolated adjustments or specific operations a document cannot express.

Use the connected adapter's `tools/list` for exact JSON signatures. The recipes below omit `revision` for readability. Use [the local stdio bridge](connection.md) and [native workspace recipes](workspace.md).

For [a rigged drawing](puppet.md), define `pins` on the layer. Use `edit_puppet` for a single adjustment. To show the handles use `set_editor_view` with `mode="puppet"`. For [cross-project copies](packages.md), use `export_package` and `import_package`. Both offer `action="inspect"`. Follow the transfer with `package_status` or stop it with `cancel_package`.

For 0.10, see [native editing recipes](editor.md). They cover `scene_overview`, `list_beats`, `edit_beats`, `analyze_audio`, `list_captions`, `edit_captions`, `import_captions`, `export_captions`, `list_text_styles`, `edit_text_style`, `list_curves`, `apply_grade` and `track_video`. Use `arrange_layer` for crop, `edit_keys` for easing and `apply_motion` for tracked centers, position and word highlights.

Use [declarative editing](declarative.md) for a complete agent workflow and runnable example.

## Make a whole project

Use [project documents](project.md). `read_project` gives the edit index. Use `mode="compact"` for animation data or `kind="camera"` to inspect the fields on a new camera. To save JSON files, call `export_document` with `scope="project"` or `scope="scene"` and a fresh revision. The files persist in the project under `Scene Edits/`. `compose_project(action="apply")` validates and installs a generated project or sparse edits as one undo step. `action="preview"` stages it instead. Follow `reviewTool` with the returned `review`. For Scenes listen with `review_audio` too. To finish an existing project proposal pass its ID and revision to `compose_project` with `action="apply"` or `action="discard"`. Read `get_context.proposalScope` before working with a pending change. Finish `project` with `compose_project` and `scene` or `set` with `apply_scene`. `proposalReviewTool` identifies the suggested picture.

## Shared materials and mesh slots

Check `get_context.supportsSurfaceMaterials`. For a model's slots, read [the material workflow](surfaces.md) and use `inspect_materials` to discover the actual slots, maps and shader inputs. Include the `materials` definitions, assets, Scenes and Sets together in `compose_project`. Most texture swaps need only a slot override. For custom shading, author a Surface Rekala Look with named inputs and keep the artist's values in a material. The [working project body](../examples/materials/pair.json) uses both a shared material and per-slot keys.

`edit_material` is for one small adjustment. Its actions are `create`, `edit_shared`, `assign`, `independent`, `override` and `reset`. `preview:true` returns a project proposal. Finish with `compose_project`. Inspect the live schema to confirm the connected build supports it.

## Edit several layers together

Use [scene documents](documents.md) with `read_scene`, `propose_scene` and `apply_scene`. Pass a `proposal` to `read_scene`, `scene_overview`, `review_scene`, `review_set` or `review_audio` to inspect a staged version. The adapter checks context for each proposal and apply. Verify project identity, changes and authorization first. `apply_scene(action="discard")` drops a scene proposal. `apply_draft` belongs to the separate key and text tools.

## Establish the current edit

- **Inspect a Set** with `review_set`. Supply `eye` and `aim` points, optional `fov` and `roll`. The same pose works in `review_scene(view="3d")` to inspect a Scene's 3D world. Omit the pose to fit.
- **See the result** with [`review_scene`](review.md). It returns a timecoded JPEG for the current scene, a selected source or a placement. Inspect its pixels after visual edits, compare a pending draft or a previous review and recheck any correction.
- **Listen to a phrase** with [`review_audio`](audio.md#listen-to-a-cue). Request 1–480 inclusive ticks at a time. Play the audio block or use the temporary WAV. Supply a placement path for parent audio. Match the same ticks in the picture.

- **Read** `get_context` and `project_info`. Check folder, project ID, revision, artist activity, dirty state, draft, open placement path, playhead and export. For writes, read context immediately beforehand on the **same** connection. Compare it with the state you reviewed and pass that revision where required. A write attempt can consume context even when rejected. Read again after reconnecting or waiting. Never reuse old context to drive a newly opened project.
- **Python permissions** come from the artist in the editor. If `get_context.pythonReviewPending` is true, let the artist choose before issuing edits. Compare the counts `pythonEnabled` and `pythonScripts`, then check the specific file's `enabled` flag in `list_assets`. Recheck after a reload or reopen. A GPU material needs no permission. If its image is missing, check the path, file version and preview error.
- **Find** `find_controls(content=words,frame=f)` searches names, lyrics, templates and parameters without moving the artist. `list_controls(frame=f,mode="summary")` is a compact frame inventory. Use `read_control(group=id)` for keys, current values, channel domains, options, locks and effects. For large rigs use `list_properties(group=id,query="Blink",offset=0,limit=50)` and follow `next` until -1. `list_instances(channel=c,first=0)` follows related instances. Check each before editing. `list_channels` covers the older global channel list.
- **Navigate** `open_scene(scene=path)` enters the clip with parent audio. Use a source ID to open the complete scene on its own. `list_scenes` follows `clockSource`. `list_scene_sources` includes other edits, with timing for every placement. `parent` steps out, `main` returns to the editable project scene. `open_view(view="canvas",frame=f)` seeks in project ticks. Use `scene` for 3D, `shot` for clean preview and `timeline` to center time. `navigate_timeline` fits, sets a range or filters rows. Use `action="pin"` with a channel to keep a property in the compact view. `unpin` removes one, `clear_pins` clears all pinned properties. Neither changes Puppet pins, review notes or keyframes. `inspect_control(channel=c)` selects and reveals. Use `frame_selection(channel=c)` on the current selection only to deliberately reframe the editor. The artist can double-click a row.
- **Inspect a view** `set_editor_view(frame=f,mode="camera",group=id)` looks once from a camera in the current scene using the editor lens. **Align camera to view** in the GUI changes the actual shot. Use `mode="pose",eye=[0,1,-4],aim=[0,1,0],roll=0` for a free view, `mode="home"` for the 3D reset, or `mode="canvas",zoom=2,panX=.1,panY=-.1` for closer canvas inspection. Requires the current frame while paused. Zoom ranges from 0.25× to 12×. Pan offsets are fractions of the frame within ±0.5, positive right/down. Fit is zoom 1 and zero offsets. Save `view`, `editorEye`, `editorAim`, `editorRoll`, `canvasZoom`, `canvasPanX`, `canvasPanY` and the selected channel first. Restore any changed views and finish in the artist's original mode unless leaving a review. Never overwrite a view they have since moved.
- **Review** `edit_pin` adds, renames and deletes feedback. Read `activeMark.frame` when responding to a pin. `capture_workspace` returns the player UI including a pending take. Wait for the matching shot tick and revision. `set_preview` changes monitor mode and quality. `set_editor_theme(mode="light")` or `"dark"` mirrors View, changes a workstation preference and leaves the production untouched. Change artist preferences on request.

## From gesture to command

| Artist action | Agent command |
|---|---|
| Pick through objects | In the same view, at the same frame and revision, click within 6 px and 1.35 seconds to cycle an unchanged stack. A context click keeps the selected hit behind another object. Locked objects are skipped. Use `select_objects(frame=f,members=[a,b])` for exact IDs. |
| Move, rotate or scale a selection | `transform_objects(frame=f,members=[a,b],mode="scene",pivot="center",dx=0.2,ry=15,factor=1.1)` moves in meters and rotates in degrees about the group center. Use `individual` to turn or scale in place. In `canvas` use half-frame heights, positive Y up and `rz`. Use separate transactions for different spaces. |
| Edit a field without creating animation | `edit_track(channel=c,action="static",value=v)` on an unanimated control. In the UI change a value to edit its constant, use the diamond to start animation. A keyed property auto-keys edits at the playhead. |
| Choose a color | `edit_track(action="color",channel=c,frame=f,content="#71C3BD")` edits the RGB triplet from any member. The corresponding GUI swatch can sample the displayed frame. Only channels with keys receive new keys. |
| Separate and mix sound | [Audio tools](audio.md) cover `list_audio`, `edit_audio` and `set_audio_transition`. `navigate_timeline(action="audio")` shows recordings and the sound inside videos and placed scenes. Animate `.gainDb`, `.pan` and `.mute` with ordinary keys. |
| Animate from soundtrack | `edit_track(action="sound",channel=c,first=a,last=b,low=0.92,high=1.05,spacing=6)` maps the music guide’s energy to a continuous property over inclusive project ticks. Review linked uses before passing `enabled=true` to overwrite existing keys. |
| Click or marquee key diamonds | `edit_keys(action="select",keys=[{"channel":c,"frame":f}])` in an open placement. Up to 4096 pairs. Use `move` or `copy` with signed `offset`, or `delete` for those points. Inspect destination collisions. For one channel pass the pairs with `offset_value` (drag delta) or `set_value` (absolute) and `value`. |
| Select a property and press Delete | Seek to the desired pose. `edit_track(action="freeze",channel=c)` holds its evaluated value and removes all keys for the source, including linked uses. `reset` restores the default. |
| Edit timing or locking | `edit_track` can `move` one key from `frame` to `last`, `delete` a key at `frame`, set `curve` with `mode` smooth, linear, cubic or hold, and `lock` or `unlock` the whole object. Respect locks. |
| Keep the current pose | `edit_track(action="freeze",channel=c)` is **Remove all keyframes**. Check the playhead first. It holds the evaluated value for the whole source, including linked uses. Use `action="static"` for later constant changes. |
| Copy across scenes | [`copy_objects`](editing.md#copy-objects-between-scenes) copies from `source` into the open destination in one undo. Check the returned member IDs before editing the copies. |
| Click Visible or Camera output | `set_visibility(group=id,frame=f,action="off")` inserts an explicit switch, preserving preceding visibility and opacity. Seek to the return point and use `on`. Check `visibilityTrack`, `visibility`, effective range, opacity, camera and parent. A hidden, cropped or trimmed parent still hides its contents. |
| Delete selected objects | `delete_objects(frame=f,members=[…])` or `edit_object(action="delete",group=id)`. Inspect dependencies, pins, keys and linked uses first. Delete acts on what is selected. `history(action="undo")` or `redo` works for committed edits. Avoid undoing another person's work. |

## Layering

Each scene has a 3D world. [Sets](sets.md) contribute shared objects and lights to it. Use `edit_scene_source(action="create_set")` for a new Set, `edit_scene_layer(action="extract_set")` to group existing objects or `edit_scene_layer(action="place_set")` for a placement. Nest a scene when you want a separate camera image. [Scenes](scenes.md) explains `list_scenes`, `list_scene_sources`, `edit_scene`, `edit_scene_source` and `edit_scene_layer`. `set_project_format` controls project dimensions and output rate. `set_framing` selects a common aspect ratio.

- The top row appears in front for 2D and direct camera images. `move_row(group=id,content=targetId,mode="before")` moves above, `after` below. A row joins the target object's folder. A folder moves as a block. Scene Output is pinned. `edit_folder` creates, renames, adds members, ungroups or returns members to root. Folders organize and carry no transforms.
- Meshes in the same render layer use physical depth. Adjust a mesh's `renderLayer` integer from -32 to 32 to force higher layers in front in camera output. Ordinary 3D editing retains depth. Check the result in the canvas or clean preview.
- Use `edit_clips(action="move",members=ids,offset=24,frame=f)` to shift a group by 24 ticks, keeping its relative offsets and linked sound. Reorder rows separately. See [scene navigation](scenes.md) to distinguish layer IDs from placement paths.
- For a **physical screen** use `place_layer(group=id,frame=f,mode="plane")` to move a live image, movie, scene, text, shape or 2D script into the world. Return with `mode="canvas"`. Camera placement and a world plane serve different purposes. [Placement examples](scenes.md#put-a-scene-or-picture-into-a-world)
- For an insert **inside one camera** use `place_layer(group=title,frame=f,source=cam,offset=-33)` behind all geometry or `offset=0` between layers 0 and 1. To place just behind one subject use `anchor=subjectId` instead. This can promote that mesh above the others. Check the mesh in other views and the insert's `inCamera` and `afterLayer` controls. Omit `source` to return the insert to canvas order.

## Library and viewing aids

- `edit_folder` without `area` organizes timeline layers. For library folders, choose `area="assets"` or `area="scenes"`. Read `folders` from `list_assets` or `list_scene_sources` first. To create a subfolder with existing items, use `edit_folder(area="assets",action="create",name="Type",parent=folderId,members=[fontId])`. `action="ungroup"` with `group=folderId` lifts contents up one level. A library move changes neither files nor layer order.
- `get_context.canvasGuide` and `canvasGuides` report the visible overlay and toggle. To help the artist check a short, use `set_editor_view(mode="guides",guide="shorts",enabled=true,frame=f)`. Other choices are `safe`, `thirds`, `center`, `golden`, `tiktok`, `reels` and `combined`. Restore the previous state when done. This is a temporary viewer aid. Use `capture_workspace` to inspect guides. Clean reviews and final video exclude them. Phone overlays are estimates that vary with device, app and description length.
- [Group timing examples](video.md#keep-a-selection-in-sync) cover `edit_clips`, signed starts, source handles, linked audio and camera cuts. [Type](lettering.md) covers `list_fonts`, `set_font` and multiline `propose_text`.

## Artwork

Use `create_object` for cameras, lights and primitives. `edit_object` renames or duplicates an instance. Add text via `add_artwork(kind="text",content="First|Second")`, PNG via `image`, solid or ellipse via an empty string. Inspect the created group. `remove_artwork` targets user-added artwork. Use `set_font` and [lettering](lettering.md) for font assets. `arrange_layer` covers fit, crop reset, centering, flip and editable type styles. `edit_layer_range` trims, splits, moves and resets timing. `apply_motion` writes ordinary animation keys. For an original move propose the keys directly.

`list_assets` and `import_asset` handle media, meshes and project source files. `edit_asset` places in canvas or 3D, reloads or forgets. `create_script` creates editable source. `set_material` assigns a [look](materials.md). `import_composition` brings in a [native composition](compositions.md). `import_timeline` is a separate timeline package operation. `list_layers` and `set_layer` are for exact published layer IDs. Use owner switches for workspace objects.

## Camera outputs, feeds and effects

The 3D Camera controls lens position, aim, roll and FOV. The 2D Output controls placement, scale, rotation, opacity and source crop. Check `domain` and actual channel IDs. Camera output switches the direct picture. A feed may keep using that camera. Use a second camera for a different angle.

**Background** is a shared field on both tabs of that camera. Use `backgroundMode=1` for transparent gaps over footage. This removes the camera sky, keeps surface lighting and affects every feed of that camera. Different cameras can use different modes. Read the returned options and existing keys first. The separate Scene Output `backgroundAlpha` controls the whole scene base, useful for a nested scene. Check a clean preview with any post effects enabled.

For preview-only sound use the [listening controls](audio.md#listening-volume-on-this-computer) when explicitly requested. Keep the artist’s level for routine work.

1. `add_camera_feed(group=cam)` uses an ID in `cameraSources`. Inspect the returned group for independent layout, crop and visibility. For a source change use the channel's actual option index. Verify `sourceCamera`. `remove_camera_feed` removes a user-created feed, retaining the source.
2. `list_effects` discovers effect IDs. Query `kind` for controls, units and limits. Use `add_effect(group=owner,content=kind)` on an eligible 2D layer, camera, feed or Scene Output. Select where the effect belongs. A camera effect follows its views, a feed effect changes just that placement, and Scene Output processes the whole mix. Inspect the new group and owner stack. `remove_effect` takes the assigned effect ID.
3. `list_transitions` discovers joins. Use `set_layer_transition` for touching or overlapping 2D clips, `set_transition` for a boundary index reported for the active scene. See [transitions and handles](scenes.md). [Video editing](video.md) covers `edit_clips`, `preview_cache`, `edit_video`, `cancel_import`, `set_soundtrack`, `import_captions`, `preview_frame`, `render_range` and `job_status`.

4. `list_packs` discovers collections, example scenes and items. Inspect with `kind=exactItemID`, then use `apply_pack_item(kind=id,frame=f)` with the appropriate target. See [Studio packs](packs.md) for single ingredients, effect stacks, 3D props and sound.

## Draft or commit

Structural and track edits commit immediately with undo. `propose_text` stages one text control, up to 512 characters. `propose_keys` stages 1–256 unique (channel, project tick) pairs with finite values, within range, under a printable title up to 120 characters. The first key holds backwards. Include an initial pose when preserving earlier frames. To compare a take, use `apply_draft` with `show` or `original`. The original view retains the pending take. Use `keep` to commit or `discard` to reject it. Check `hasDraft`, `showDraft` and `draftName` first. `save_project` saves **all** committed work. Verify `dirty` clears. Resolve the pending take before export.

## Recovery

| Symptom | Next step |
| --- | --- |
| Stale revision, project switched or expired context | Read context, compare project ID, review current keys or layers, recompute and send one new request only if the edit remains appropriate. |
| Busy, dragging, scrubbing or exporting | Continue reading while the artist works. Wait for idle. Never interrupt an unrelated export. |
| Another writer holds the lease | Use the connection that started the change. Readers can coexist. The writer releases on disconnect or roughly 120 seconds without writes. Leave live lock files alone. |
| Unexpected response, timeout or lost link | Reconnect to the same project. Check draft, current frame, revision, keys, layers and latest job before deciding whether anything remains. Blind retries can create duplicate renders or commit the wrong take. |
| Proposal rejected | Check duplicate pairs, frame bounds, channel case, group locks, limits, printable title and pending take. Shrink a large request to the relevant section. Never evade a lock by editing underlying files. |
| Command unsupported | Check both the server and player versions. An older build may handle only context, channels and proposals. Use the supported subset or update the matching pair when authorized. |
