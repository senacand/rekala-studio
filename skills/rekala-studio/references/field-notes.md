# Lessons from real projects

## Direction

- Review repeated lines side by side. In one test, the first chorus showed the word for “ordinary” and the last replaced it with a celebratory casino slogan on the very same vocal. The animation and sound were aligned, yet the implied meaning inverted. A useful review log pairs each caption with a timestamp, the meaning of the line and its purpose on screen.
- Large transparent expression sheets can keep a common registration point. Preserve the full-size source when animating a stack and switch expressions with held visibility keys. The wgpu renderer reuses decoded images. When export slows, compare a cold cut with several warm frames before resampling art. Check visibility, file reloads and the number of simultaneously visible layers.
- A useful framing check for cards and other flying geometry is to inspect the near plane on either side of every fast camera move. Keep foreground arches clear of the subject. Check the projected title against the face at the most extreme puppet pose.

## Independent editing

- A new blank folder has no tracks, cameras, art or template audio. The first recording starts a timeline. Opening an earlier project with a song creates a native guide clip from the project file. Check frame count before assuming anything.
- Use `list_audio` to inspect a mix. A music pin controls the reference and sound-driven keys. All the recordings in the project mix remain audible inside a nested shot. Solo selection also affects export. See [audio editing](audio.md).
- Test a cutaway by placing a linked scene at project tick 180 for 60 ticks on an untrimmed root. The footage below continues and reappears at tick 240. The two audio streams sum. Check both boundary frames and use `list_audio` for an unintended double soundtrack.
- Visibility, direct camera output and opacity are separate. Visibility keys are held. A first numeric key can propagate backwards, so include the starting pose.
- Source keys shared by linked clips can project into several project ranges. Inspect placements before editing one chorus. Use Make independent if only this occurrence should change.
- Session approval of a Python script is tied to its content. New project assets can change independently from the timeline revision. Reload changes and inspect affected instances.
- Large FBX and VRM rigs have many channels. Query one joint or expression per page. Verify axis sign with a small gesture. 3D image planes and fixed 2D overlays have different transform domains.
- A client can show the old inventory after a server upgrade. Use the correct project's bundled stdio adapter and check its schemas. A different project can have a live writer at the same time.
- Verify the final video directly. A live scene view can include manipulators. Inspect clean preview and a delivered frame.

## Session selection

The editor, a demo and the production build may all show the same song title. Use the live project ID and absolute manifest path. Never send a mutation solely on the strength of a matching window title. Check the live revision immediately before a write. If a shell can read the project yet the bridge throws Permission denied on a .client or .writer file, the adapter needs permission for the local handshake even for queries. Run the configured adapter as the same user as Rekala Studio. The MCP handshake uses the local user profile. The project folder alone cannot provide a connection. Do not create a second mailbox or manually clear owner files.

After a timeout, check the editor window, `get_context` and `job_status` before retrying. An operation can finish after the client stops waiting. Verify the active revision, then review an actual frame.

## Checks worth repeating

- An apparent missing object can be a child of a trimmed scene, off in the active camera, behind another output or awaiting an imported asset. Test it on a still frame. Check `read_control` against the evaluated image and show the owner switch or timing range to the artist.
- A one-second movie cut can use source material minutes into a recording. The scene's source clock and the media clock can both exceed the project duration. Seek with project time, then supply local trim or slip values separately.
- For an audio-synced project, review the frame **before** each repeat as well as the start, middle and release. Check that a hidden expression has not become the front layer. A held reaction may require only two visibility changes across the entire phrase.
- A 3D model can reuse mesh, texture and shader data while its pose and public inputs differ in every shot. Test one change to an individual instance and inspect another at its own playhead. Leave shared assets alone when the request is local.
- A newly opened song can be slower while Studio uploads model, texture and glyph data. Compare cold seeks, repeated seeks, playback across a cut and paused 3D navigation separately. Monitor quality and the artist's final export settings are independent. Check `editorP95Ms` alongside `shotFrame`, `shotRevision`, `assetLoads`, `extensionCalls` and the displayed frame.
- In a compositing test, moving an insert behind a single subject promoted that subject to a higher render layer. Check all cameras using that model. Returning the insert to the canvas alone leaves the promoted model's own render-layer value in place.
- A clean export can differ from the editing overlay. Compare equal times and output sizes. If timing is suspect, inspect the actual audio and decoded frame count. If a change shows up across a project, check its shared font, asset, material or reused source before trying to fix dozens of instances.
