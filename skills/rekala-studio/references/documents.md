# Build and revise an editable scene

For a whole film, use the [project workflow](project.md). `read_scene` and `read_project` return inline JSON without saving a copy. For a large document, first get the current `revision` from `get_context`. Use `export_document` if writing files in the project is appropriate. The copy includes unsaved edits or the requested proposal. Read the relative `path` and `metadataPath` separately. Only send editable data back.

Use a [declarative document](declarative.md) by default for one Scene or Set. Check `get_context.sceneDocumentVersion` before submitting a document. These examples use schema 2. Put related changes in one proposal, even when they all affect a single layer. Reserve direct edits for a small, isolated adjustment or an operation the document cannot express. Read the source again after any separate write.

For an existing production, first read `get_context(mode="brief")` and confirm the project, revision, open placement, playhead, locks, pending work and artist's request. Check `sceneProposal` as well as `hasDraft`. Preserve another person's pending work. If the artist asked to review first, stop before applying and show where to review.

For a new film, a batch of shots or a direct edit with no pending preview, use [whole-project authoring](project.md). Both tools use the fields below. In a project document, a scene row uses `new` or `source` and inherits `version` and `base` from the document.

## Shared materials and mesh slots

Check `get_context.supportsSurfaceMaterials`. For a model's slots, read [the material workflow](surfaces.md) and use `inspect_materials` to discover the actual slots, maps and shader inputs. Include the `materials` definitions, assets, Scenes and Sets together in `compose_project`. Most texture swaps need only a slot override. For custom shading, author a Surface Rekala Look with named inputs and keep the artist's values in a material. The [working project body](../examples/materials/pair.json) uses both a shared material and per-slot keys.

## Find the shot without flooding the context

| Goal | Request |
| --- | --- |
| Find the chorus | `scene_overview(source="main", mode="outline")`, then follow the placement path and listen to the relevant `review_audio` excerpt. |
| Understand the stack | `read_scene(source=placement, mode="structure")` returns objects, connections and the names of animated controls in `notes`. |
| Edit values and curves | `read_scene(source=sceneId)` returns a compact document, including keys. Add `group` for one object. |
| Check ranges, choices and units | `read_scene(group=id, mode="schema")` returns the controls in `notes`. Use the ID of the layer, camera or effect. |
| Work in a local file | `export_document(scope="scene", revision=revision, source=id, mode="full")` writes a fresh UTF-8 document under `Scene Edits/`. Modify that copy and pass the returned relative `path` to `propose_scene`. Use up to 16 MiB. |
| Edit a [3D Set](sets.md) | Read the Set's source ID. Its document has `isSet=true` and `preview` for the work light. Create a Set with `source="new"` and `isSet=true`. Supply a `kind="set"` layer and the source ID in each parent. |
| Make a new source | `read_scene(source="new")` returns a template. Applying the first source starts the project. Further sources appear in Scenes. To show one, add a `scene` layer in the parent. |

The document covers **one full source**. Read a referenced child separately. `uses` tells you how many placements share the definition. If only one repeat should change, edit the parent layer's timing or transform, or make its source independent first. The child keys use **60 ticks per second from the start of that source**, even inside a trim. For a placement at tick 120 with `sourceIn=15`, parent tick 140 is source tick 35. To listen to the parent mix, pass the placement path and **parent ticks** to `review_audio`. A source ID alone isolates its mix.

## Try a two-second camera move

1. Request `read_scene(source="new")`. Keep the returned `revision` outside the document.
2. Copy `version`, `base` and `source` from `document`. Add the fields below to that copy. In the tool call use `propose_scene(revision=read.revision, document=copy)`. The live scene stays untouched.

```json
{
  "name": "Midnight orbit",
  "duration": 120,
  "width": 1280,
  "height": 720,
  "output": {"values": {"r": 0.045, "g": 0.071, "b": 0.154, "ambient": 0.46}},
  "layers": [
    {"new": "title", "kind": "text", "name": "Title", "text": "MIDNIGHT",
     "values": {"y": 0.24, "width": 1.81, "height": 0.34, "weight": 900, "align": "Left"},
     "keys": {"x": [[0, -1.25, "back"], [30, -0.69], [119, -0.69]]}},
    {"new": "lens", "kind": "camera", "name": "Portrait",
     "values": {"y": 1.4, "aimY": 0.6},
     "keys": {"fov": [[0, 48, [0.25, 0.1, 0.25, 1]], [119, 38]]}},
    {"new": "key", "kind": "directional", "name": "Key light",
     "values": {"ry": -28, "rx": 36}},
    {"new": "orb", "kind": "cube", "name": "Satellite",
     "values": {"x": 1.18, "y": 0.6, "scale": 1.25, "rx": 22, "rz": -15, "r": 0.95, "g": 0.26, "b": 0.12},
     "keys": {"ry": [[0, -14], [119, 82]]}, "curves": {"ry": "linear"}}
  ],
  "effects": [
    {"new": "wash", "kind": "mono", "values": {"scope": "@lens", "enabled": false}}
  ]
}
```

3. Inspect `created`, `diff` and `uses`. Save the real IDs in `created["@title"]` and `created["@orb"]`. The short aliases work inside that one document.
4. Send the returned `review` object to `reviewTool`. This example uses `review_scene`. For a Set the reply names `review_set`. **Look at the image.** Also inspect `frames=[5,34,102]` with the same `proposal` and `revision`. The first letter starts close to the left edge and the cube crowds the right edge as the lens narrows. Check the motion between poses.
5. Read `read_scene(proposal=first.proposal)`. Build a small correction using **that** document's `version`, `base` and `source`. For each layer below, replace the example ID with the real one you saved. Use `propose_scene(proposal=first.proposal, revision=staged.revision, document=correction)`.

```json
{
  "layers": [
    {"id": "TITLE_ID", "values": {"width": 1.58},
     "keys": {"x": [[0, -0.77, "back"], [28, -0.63], [119, -0.63]]}},
    {"id": "ORB_ID", "values": {"scale": 1.05, "x": 1.06}}
  ]
}
```

6. Use the **new** proposal ID. Review the same ticks again. Check both margins and the space between the word and cube. For an existing scene, add `take="compare"` to see live and proposed pictures side by side. For a new source or different aspect ratio, inspect the proposed frames on their own. To check a sound change, give `review_audio` the same proposal and a short range. Use `scene_overview(proposal=id)` to inspect timing. Its `review` arguments retain the proposal ID.
7. When the picture and sound are right and the edit is authorized, use `apply_scene(revision=last.revision, proposal=last.proposal)`. This is one undo step. Inspect the applied frames by source ID without `proposal`. Use `save_project` for an authorized save. If the artist wants to decide, leave the proposal pending and point them to **Edit → Review scene proposal**. Closing the dialog leaves the proposal in place. To abandon your own draft use `apply_scene(..., action="discard")`.

## Change only what you mean to change

- Every document needs the exact `version`, `base` and `source` from the read. Pass the live revision separately. For a small patch send just those fields and the affected IDs and properties. Omitted objects and properties stay put. A round trip with no changes returns `unchanged`.
- `new` creates an editable instance. `id` edits the same instance. IDs survive renaming. New layers form one block in front of existing layers, in submitted order. To reorder, supply `order` with each remaining layer ID exactly once, front to back. Exclude effects and Scene Output. Use `remove` with specific IDs. A supplied `folders` or `transitions` array replaces that whole list for this source. Omit both for ordinary edits.
- `values` holds named static controls. Numeric choices also accept the exact option label. Set multi-line type with `text`, a project font with `font` or an installed family with `family`. Discover the exact controls for a new kind by staging an instance and calling `read_scene(proposal=id,group=createdId,mode="schema")`. Omit unsupported properties. Leave recorded data and locked tracks alone.
- New motion tracks start with Linear interpolation. Inspect an existing track’s `curves` and per-key easing before changing its timing. Switches use Hold.
- Each supplied `keys` array replaces **one entire track**. Merge with existing keys first. Ticks increase strictly. The easing on a key shapes the interval to the next key. Use a name from `list_curves` or four Bézier coordinates. Cubic rows can include in/out slopes before the easing. `curves` sets the track default to `linear`, `smooth`, `hold` or `cubic`. Switches step. To make an animated channel static, send both `"keys":{"x":[]}` and `"values":{"x":0.25}`.
- `start` and `duration` specify local placement. Duration is a count. The clip ends just before `start + duration`. `sourceIn` chooses the first media tick. Video and audio can also use `speed`, `loop` and `ramp`. Set `audio.stream`, `fadeIn`, `fadeOut`, `inCurve` and `outCurve` on a layer with audio. Put `gainDb` and `pan` under `values` or `keys`. Use `beats` for source-local tick markers, BPM and anchor.
- Use library IDs for `asset` on `image`, `video`, `audio`, `script` or `model`. A nested layer takes `kind="scene"` and the child `source`. Set `plane=true` for a world surface. A `feed` takes `values.source` naming a camera. Flat layers use `values.inCamera` for an insert or `"canvas"` for normal compositing. An effect's `kind` is the native type or registered effect ID. Its `values.scope` targets a camera, a 2D layer or `"@output"`. Effects run from low to high `order`. Use `material` for a registered look on a mesh or Scene Output.
- To join two touching or overlapping flat layers use `"transitions":[{"from":"@a","to":"@b","kind":"mix","duration":16}]`. Omit one side for an edge fade. Keep other joins in the list. Use `list_transitions` for types. Use audio controls for sound fades.
- The scene document describes editable controls. Import assets, author a new [Rekala Look](materials.md), set up a reusable custom object or run motion analysis with the existing tools. Then read fresh IDs. When the brief needs a new visual idea, create that ingredient and expose its controls in Studio. Keep the composition itself editable.

## Correct a proposal without losing work

Studio keeps one pending proposal per project. A live read can return its ID in `pending`. Check whose change it is before you continue. To amend your proposal, read it by ID and send `proposal` on the next edit too. Keep the original if the artist asked to review it.

- `diff` compares the latest version with the live scene. An added object gets one entry. For animation, the entry reports the first different key. Inspect the staged track for the complete curve. At most 60 entries are shown. Check `truncated`.
- If `unchanged` is true with a `proposal`, the existing draft is still pending. If `reverted` is true, the correction restored the live scene. The old ID has expired and there’s nothing to apply.
- To replace a camera, add the new one with `new`, update `values.source` on its feeds, `values.scope` on its effects and `values.inCamera` on inserts, then include the old ID in `remove`. Submit all of this in one document. Replace any keyed references too. Preview the result in the parent if this camera feeds another shot.
- For a short clip, review a few ticks inside the visible range as well as the edit points. If you set `sourceIn` on a new clip and omit `duration`, Studio fits the remaining media to the space in the scene. Give an explicit duration when timing a transition or speed ramp.

## When a proposal fails

An invalid value such as `scale=-1` produces an error like `layers[1].values.scale` with the permitted range. Fix the named field and submit against the same basis. The last valid candidate stays available. Inspect `notes` for locked or sampled controls. Use `read_scene(mode="schema",group=id)` to check a spelling or range.

A changed revision, stale base, expired proposal or `stale=true` review is different. Re-read the live scene, identify what the artist changed and reapply only your intent. Never transplant a fresh revision or stamp onto an old document. If a call times out, check the current revision and scene before retrying. Proposals are temporary and one project keeps one at a time. They do not become recovery or saved project data until applied.
