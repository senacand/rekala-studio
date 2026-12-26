# Editing musical cues

Inspect live controls, labels, values, ranges and locks. IDs below are illustrative. Replace them and the revision with the ones reviewed in the open project. [Tools](tools.md) covers reads, writes and review.

## Locate a note, pin or beat

- The active mark records `id`, `frame`, `selection`, `note`, `revision` and optionally `x`, `y`. Negative coordinates mean there is no point. Use mark coordinates as a visual clue. Do not substitute them for world coordinates. A mark may predate a revision.
- Suppose a short demo starts at `01:54:00`. With `offset=6840` and `fps=60` the source time `02:02:15` is `7335 - 6840 = 495`. In the full song with `offset=0` the same time is frame `7335`. Check that the target belongs to the open clip. `00:06.5` means 6½ seconds, while `00:06:05` means 6 seconds and 5 frames.
- For a constant tempo use `round((beatZeroSeconds + beat * 60 / bpm) * fps) - offset` with a song-relative downbeat and zero-based beat count. At 132 BPM and 60 fps a beat spans about 27.27 frames. Round each absolute cue independently so rounding errors do not accumulate. Check waveform transients and sung syllables, especially pickups and sustained notes. Verify the active mix before relying on an older time sheet.
- To hit the first frame of a cut at `f`, inspect `f-1`, `f` and `f+1` within bounds. Avoid a second change on the preceding connecting word. An adjoining hard change in a smooth track needs the old value at `f-1` and new at `f`. A named shot boundary alone may be a navigation marker.

## Copy objects between scenes

Use `list_scene_sources` and `list_properties` to identify the source and object IDs. Open the destination, read `get_context` again and pass its current tick and revision. For example, to place two timed layers together at tick 120, send `copy_objects` with the actual IDs and reviewed revision in place of these examples.

```json
{"source":"source_intro","members":["art_title","art_band"],"frame":120,"revision":18,"mode":"playhead"}
```

The earliest timed layer starts on the playhead. Other timed layers keep their spacing. Use `mode="original"` for their original source times. Scene-wide objects keep local key times in both modes. The returned `members` correspond to the requested IDs in order. Check attached effects and sound with `list_properties` and `list_audio`. A copied feed can bring its camera. The artist's clipboard is unchanged.

Keyframes and effects on the copies are editable independently. Assets and nested scene sources remain linked. Use `edit_scene_layer(action="independent",group=layer,frame=f)` if the artist needs a separate nested source. If a placement would contain itself, choose another destination. If a fixed duration is too short, check the intended timing before extending it. Verify the placement with `review_scene` and listen to any linked sound.

## Keep the change local

1. Read `get_context` and `list_scenes`. Locate a visible phrase with `find_controls`, check `list_controls` at that frame, then use `read_control` on the chosen ID. A control may be present yet hidden by its own visibility, a parent clip, its material, a category or a shot matte.
2. Read `ranges`, `locked`, `kind`, `curve`, `keys` and `fromTake`. For a fresh shot pick its own camera, light or character. Linked shots can share source controls. A text property belongs to its instance. For text that changes halfway through a shot, create two timed instances.
3. Use a hold key for discrete values. For linear interpolation use the position fraction between keys. For smooth use `u*u*(3-2*u)` with normalized time `u`. Cubics also use endpoint slopes. For imported samples, a fitted curve alone does not establish the exact original value between handles. Seek and read it with the user's workflow in mind.
4. Empty tracks use their initial value. Outside the first and last keys the nearest key holds. A single new point can therefore affect an entire object range. Preserve surrounding motion using guard points and check intervening keys. When replacing sampled animation, verify both adjoining spans. Check both sides. A reset of the whole row is a broader action.
5. Propose a small edit and switch A/B at the same frames. Verify `hasDraft`, `draftName`, `showDraft` and the revision before applying a draft action. Seek a point before and after the intended change. Keep a review draft pending when requested. An accepted proposal is one undoable edit. Explicitly save the accepted version if delivery requires it.

## A camera push

Suppose the FOV was measured at 48.265 degrees, with no intermediate changes. Find the intended camera by name and scope. Bracket the push inside its shot. Submit this form to `propose_keys` after a fresh context read.

```json
{"revision":17,"title":"Approach the stairs","keys":[
  {"channel":"stairsCamera.fov","frame":8240,"value":48.265},
  {"channel":"stairsCamera.fov","frame":8295,"value":42.0},
  {"channel":"stairsCamera.fov","frame":8315,"value":42.0},
  {"channel":"stairsCamera.fov","frame":8365,"value":48.265}
]}
```

Check how the steps, trees and railing move around the subject. A dolly affects parallax, while a FOV change magnifies the picture from one position. Inspect both the lens and character keys. Move the 3D root and camera on the same beats to change perspective while holding the figure near a fixed screen position. Review the near plane throughout.

## A sustained vowel

Find the visible model and use `list_properties` with the actual blendshape labels. At 02:02 inspect the phrase around project tick 7320. Identify the consonant and end of the vowel in the active mix. Check weights for rounded lips, jaw and competing shapes including silence. Verify the rig's scale and motion on a small sample. Place the held vowel at both ends and correct any intervening dips, preserving the release. Scrub the face close up, including one frame on either side of the camera cut. Avoid stacking incompatible visemes on a large smile.

## One paper note

Search for “Selalu di sini”. There can be a caption, a cut and an effect with similar names. Read the text property, its font and its wrapping before proposing an alternate line break. Send this form to `propose_text`.

```json
{"revision":17,"title":"Try a wider first line","channel":"note3.text","content":"Selalu di|sini"}
```

Compare `apply_draft(action="show")` with `original`. Check `currentContent`, wrapping and edge clearance through the entrance, hold and exit. Only the chosen instance should change. Reuse the effect or lettering design on other notes.

## A handoff to the artist

- For a camera, reveal its lens or output channel with `inspect_control`. Use Layout to position the camera rectangle and Reframe to change its crop. Use a feed to repeat a view. Use [a nested scene](scenes.md) to show a different location.
- For a fully illustrated scene, open its 2D canvas. An empty 3D view can be correct. Wheel zooms at the pointer, middle-drag pans. Inspect visibility, trimmed ranges, camera placement and layer order. In a phone shot look for an editable nested screen mapped onto a 3D surface. Open that source to adjust the messages.
- For source questions use the asset's actual source path. Native tracks have no Python file. Compiled GPU materials need the owner's shader source for rebuilding. Explain whether changes affect one instance or the shared asset. Reload externally edited assets. Ask the artist to review changed Python files before running them. Prefer instance controls for local adjustments.

If a move feels discontinuous, inspect the last frame before and first frame after the change, sampled tangents, previous or next action poses, visibility and camera assignment. For a handset inspect the message at the first readable instant and again during the gaze back to the door. For overlapping lyrics check the complete phrase remains legible until its cut.
