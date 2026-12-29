# Visual review in Rekala Studio

For a whole edit, use [the overview workflow](editor.md#understand-an-edit-in-a-small-context) to choose representative frames. Check a contact sheet before spending context on a long series of renders. For a specific gesture, inspect its beginning, fastest part, settling frame and the handoff to the next clip.

Read `get_context` and verify the project, scene, playhead, revision and pending take. Native workspaces expose `supportsSceneReview`. Each call renders only the requested ticks in a separate wgpu renderer. The artist can keep working. Pass the reviewed `revision` on a new request if you want Rekala Studio to reject a changed edit.

For a musical cue, [listen with `review_audio`](audio.md#listen-to-a-cue) over the same range and on the same timeline. Compare what you hear with the sampled poses. A storyboard only shows the picture.

## Choose a viewpoint

Check `supportsSetReview` and `supports3DReview` in `get_context`. Also check the tool list if the connection predates a player update. Reconnect a stale client to load the current schemas.

Use the `reviewTool` returned by an overview or proposal with the matching `review` arguments.

- `review_scene(source=sceneId, frame=0)` shows the composed image through the authored cameras. Use this for framing, titles, overlays, transitions and effects.
- `review_scene(source=sceneId, view="3d", eye=[0,6,0], aim=[0,0,0], fov=42, frame=0)` looks down at the origin. 3D planes remain, flat canvas overlays disappear. For a nested shot inspect the child that owns the geometry.
- `review_set(source=setId, eye=[0,1.1,-4.2], aim=[0,1.1,0], fov=38, frames=[0,30,59])` inspects a one-second Set from the front. Change the example coordinates to suit the objects.

The last two calls use a temporary viewpoint. `eye` and `aim` are two different XYZ points in the source world, +Y up. At a straight-down angle, +Z points up the image. Vertical `fov` defaults to 44° and accepts 1–170°. `roll` rotates the view in degrees. Omit all four parameters to fit all sampled positions together. Every tick in a comparison uses the same view. To reuse it copy the returned `eye`, `aim`, `fov` and `roll`. A `baseline` supplies these automatically. The artist's navigation and authored cameras stay untouched. Inspect the parent Scene output to judge the final image.

With `scripts/author.py` use `studio.inspect(result)` to follow the recommendation, `studio.inspect(result,source=sceneId,view="3d",eye=[0,6,0],aim=[0,0,0])` for a Scene or `studio.inspect_set(result,source=setId,frames=[0,30,59])` for a shared world.

## Check framing with guides

Use `review_scene` directly for a shot. Check `get_context.reviewGuides` and the tool schema. The default is a clean image, even when the artist has Guides on. `guide="current"` uses the last layout they picked, including when it is hidden. `canvasGuide` gives that ID and `canvasGuides` says whether the viewer is showing it.

- Ask for the same frames twice when checking a layout. For example, call `review_scene(source=sceneId,frames=[0,12,25],guide="shorts")`, then omit `guide` for the clean picture. Check the title at rest and throughout its motion.
- For a staged edit use `studio.inspect(plan,source=sceneId,frames=[0,12,25],guide="thirds")`. Add `compare=True` when there is an existing shot to compare. With a saved `baseline` or a polling `reviewId`, omit the guide. The original choice is frozen.
- Use `safe` for the 5% action and 10% title margins, `action` for 5% alone, or `thirds`, `center`, `golden` and `grid` for alignment. Try `square`, `portrait` (4:5), `vertical` (9:16) or `cinema` (2.39:1) to check a crop.
- Use `tiktok`, `reels`, `shorts` or `combined` for **estimated** caption and control areas. They fit a 9:16 frame inside the shot. Leave room for device and caption differences.

Read the resolved `guide` in the response. For guides with an inner boundary, `guidePolygon` is a clockwise array of normalized [x,y] pairs in the source frame. The top left is [0,0]. For safe margins it outlines the inner 10% inset. Follow the notch around the action buttons on social guides. `guideEstimated` flags those estimates. A grid has no polygon.

Use `review_set` or `review_scene(view="3d")` with a guide for a temporary 16:9 inspection angle. Verify the composed parent Scene in its own aspect ratio. For a PNG, refresh context and call `preview_frame(revision=r,source=sceneId,frame=t,guide="safe")`, then poll `job_status`. Only that PNG includes the guide. `render_range` always produces clean video.

## Inspect a proposed scene

For a [scene document](documents.md), use the exact `review` object from `propose_scene`. Include its `proposal` on further requests. Without it you see the editor's current take. For an existing scene with the same frame shape, add `take="compare"`. Use `source` for another placement or the containing edit and supply its own ticks. When the proposal changes, switch to the new ID. After applying, remove `proposal` and recheck the live output. Poll an unfinished review with `reviewId` alone.

## Choose the picture

Call `review_scene` with one of these argument objects. All ticks are at 60 Hz, even for a 24 or 29.97 fps delivery. Ranges include both ends. The sheet reads left to right across each row. The last field of the timecode counts ticks within the second. The label `t180` means exactly three seconds.

| Question | Arguments |
| --- | --- |
| What happens across this shot? | `{}` starts with the bookends and favors pins, edit points, transitions, visibility changes and key poses. |
| Does it hold up between keys? | `{"mode":"storyboard","first":60,"last":239,"count":6}` distributes samples evenly. |
| Does the landing pop? | `{"mode":"motion","frame":120,"count":7,"spacing":1}` shows adjacent ticks around the landing. Spacing defaults to two. Near an edge, the strip shifts to keep the requested pose in view. |
| Is the word legible? | `{"frame":172}` gives a larger view. For small type, inspect the delivery-size PNG from `preview_frame` as well when allowed. |
| Can I compare the same poses? | `{"frames":[118,120,122]}` shows exact ticks in time order. Use up to 12 unique ticks. |
| Do the shots match across cuts? | `{"mode":"cuts","count":4}` checks both sides of four changes, including shots inside nested scenes. |
| Do the sections join cleanly? | `{"source":"main","mode":"cuts","cutScope":"clips"}` focuses on the direct scene and video clips in the main edit. |
| Does a lyric flash for one tick? | `{"mode":"cuts","cutScope":"layers","first":90,"last":210}` includes object trims and visibility switches. |

An automatic overview of the original can try one nearby picture in the same shot when a selection is flat or repeats an earlier composition. Read `samples[].frame` for the actual picture. The label and `adjustment` flag the substitution, and `cueFrame` gives the initial suggestion. If a flash, hold or fade matters, inspect that exact cue and its neighbors. Pins, explicit ticks, storyboards, motion, cut pairs and draft checks stay put. A baseline reuses the pictures you saw.

The default target is the **open scene or placement**. To see a whole source, pass `source` equal to its ID from `list_scene_sources`. Ticks start at zero. A placement path shows that child during its visible trim, in its parent's time. Check `samples[].frame` against the clock and `local` against the source. To judge how the child fits under titles or inside a phone, review the outer scene itself at those ticks. Use `source="main"` for the starting scene.

For cuts, read across each pair from the previous tick to the edit tick. Request one to six pairs per page. Repeat the request with `offset` set to the returned `next`, keeping the same source, range, scope, take and revision. Stop at `-1`. In a long edit, check the section joins first. Use the default `cutScope="shots"` inside the sections you changed, then switch to `layers` if the problem involves an overlay.

The timeline supplies the candidates. Shot review looks for clip edges, camera switches, abrupt changes in framing and transition joints. Judge them by the pictures. A covered layer can change without affecting the shot. A cut inside an imported video or a shader may have no timeline event. If `state="empty"`, review a motion strip around the suspected change. For a dissolve, check the whole blend including its lead-in and exit.

## Compare and revise

For an existing edit, inspect a few frames on both sides of the problem. Suppose an object covers a caption on the last beat. Read the transform and timing of the covering layer. Try the smallest change that preserves the performance.

1. For your own proposed text or keys, request `{"take":"compare","frames":[148,154,160]}`. A is the original and B is the pending draft, even if the editor still shows A. Use `"draft"` or `"original"` to inspect just one side. The default `"shown"` follows the editor. Review does not accept, switch or discard the take.
2. Read the words in both columns. Is the final letter still covered at 154? Does the new position collide with something else at 160? If so, replace your own unsuccessful draft using the normal draft tools and inspect the corrected take at the same ticks. Keep it pending if the artist asked to choose.
3. For a direct edit, first request `{"frames":[148,154,160],"take":"original"}`. Keep its `reviewId`. Make the authorized change through MCP. Request `{"baseline":"ID_FROM_BEFORE"}` to compare the earlier pixels with the current composition at the same ticks. Only a completed single take can be a baseline. It already supplies the source and timing. After a slip, compare `beforeLocal` with `samples[].local` to see which source frames now play at those ticks. A changed aspect ratio or shorter trim may require separate sheets.
4. After committing, inspect the resulting shot in context. If timing matters, check the [actual movie and audio](video.md#scrubbing-and-delivery) at delivery cadence. Stop when the shot works and the surrounding beats still read. In the handoff, explain what you saw and where the artist can adjust it.

### Example from the Daybreak scene

Replacing “Daybreak” with “Sunrise Sessions” made the headline shrink to fit. At ticks 32, 180 and 276 it looked too close in size to the caption. Widening the box also moved its left edge. In this left-aligned layout, increasing the width from 1.28 to 1.50 and shifting both X keys right by 0.11 kept the start aligned with the orange rule. A second comparison showed enough room before the sun even at 276. A motion strip over ticks 10 to 42 checked the entrance. Use the same reasoning on the actual image, with values from the current composition.

## Read the result

The first MCP content block is JSON text. A completed sheet also has an `image/jpeg` block. Look at the pixels. A terminal call via [studio.py](connection.md#one-call-from-a-terminal) prints metadata, including a temporary `output` path. Open that file using the host's image tool. Never print base64 into the conversation. The editor keeps up to eight reviews for the current link, shared by pictures and sound. Handoff files stay in the local account profile. Rekala Studio tries to remove them when a review expires or the link closes. An interrupted session may leave a file behind. Copy a requested handoff image to a normal review folder before sharing a local link.

- For `starting` or `rendering`, call the same tool with only the returned `resume` object, such as `{"reviewId":"…"}`. An ID retrieves existing work. `baseline` starts a new comparison. `job_status` follows the artist's export separately.
- If `stale` is true or the artist changed the scene, read fresh context and review the new state. A comparison can legitimately use an older baseline. Check the right-hand revision and take before judging it.
- If review fails, check `workspace`, the scene path, the script approval state and whether a gesture or export is in progress. Leave script decisions to the artist. Avoid retrying a failed change until you know what took effect.
- Use the [adapter](connection.md) bundled with the editor. If visual review is unavailable, open actual stills or inspect the appropriate excerpt. For a pending take, use the current workspace capture with the artist's view preserved. Respect restrictions on rendering and disclose any gap in visual or audio checks.
