# How Rekala Studio fits together

Rekala Studio uses an **immediate-mode desktop UI over a shared editing library**. The desktop and the MCP adapter both call the library. A project can be edited, validated and rendered without starting a window.

If you are fixing an edit, start with the [worked example](#follow-a-trim). For a new control, start with the [design system and gallery](design-system.md). For a new screen or command, see [extending the editor](#extending-the-editor).

## Where state lives

| State | Owner | Lifetime |
| --- | --- | --- |
| Sources, layers, animation, media references and project settings | [Project](../src/model.rs) | Saved to the project. Snapshots can also belong to history, a proposal, a render or an export. |
| Active source, selection, channel, playhead and playback range | [Focus](../src/editor/focus.rs) | The current editing session. Undo restores the matching focus and pauses playback. |
| Current snapshot, undo, redo, active gesture, revision and pending proposal | [Editor](../src/editor.rs) and [history](../src/editor/history.rs) | One open project. |
| Selected tab, filter text, pressed handles and open menus | [Desktop App](../src/desktop/mod.rs) and the relevant panel | The window or the active interaction. |
| Requested panel sizes, theme and local playback preferences | [Preferences](../src/desktop/preferences.rs) | Local to the user. |
| Decoded media, GPU resources and prepared frames | [Media](../src/media.rs), [renderer](../src/render/mod.rs) and [preview](../src/desktop/preview.rs) | Derived from a snapshot and view. An old worker may finish after the user has moved on. |

### How this relates to MVC and MVVM

The project plays the part of a model. The desktop and MCP each translate input into edits, a controller responsibility in MVC. With [egui's immediate-mode UI](https://docs.rs/egui/0.37.0/egui/#understanding-immediate-mode), widgets read current state and return responses each frame. There is no long-lived view model synchronizing copies of every field.

Keep that design. A video editor already has several useful copies of a value, including the original key, an in-progress drag and a frame that is still being rendered. A separate observable copy for each widget would give the editor another value to reconcile on seek, undo and external edits. For a complex panel, borrow the data needed for this frame, as the [material slot Inspector](../src/desktop/inspector/surfaces/instance.rs) does.

Explicit actions borrow an idea from the [model, update and view pattern](https://book.iced.rs/architecture.html). Rekala Studio applies many edits synchronously. During a drag the UI can sample the pointer and request a new preview in the same frame. There is no global event queue that every pointer movement needs to pass through.

## Follow a trim

The three paths below share the rules for moving the cut, preserving source time and adjusting linked sound.

1. **Keyboard or menu.** In the canvas, `Q` resolves to `Action::Trim(Edge::Left)`. The [desktop router](../src/desktop/actions.rs) calls [Editor::trim_selection](../src/editor/commands.rs). It reads the selection and the playhead once, then requests `TimingEdit::TrimTo`.
2. **Pointer.** The [timeline hit test](../src/desktop/timeline/geometry.rs) distinguishes a handle, key and clip body. [Gesture handling](../src/desktop/timeline/gestures.rs) converts the drag to a time delta, including snapping. Each sample is relative to pointer-down.
3. **MCP.** [edit_layer_range](../src/mcp/commands.rs) accepts a target layer, start and duration. It requests `TimingEdit::Span`. Agents have no dependency on the current panel widths, tool or pointer position.

[Timeline timing](../src/timeline/timing.rs) owns the edit. Change a linked-clip rule there and exercise both a drag and an explicit edit. Change the width of a resize handle in the desktop hit test. The cursor and press must use the same geometry.

### Committing a change

* **Single action.** Use `Editor::edit` for a discrete project edit. It runs a fallible closure on a candidate project and focus. The editor updates automatic durations and camera links, validates the result, then commits it. A failed edit leaves the original document and history available.
* **Continuous input.** Call `begin_gesture` once, `gesture` for each sample and `finish_gesture` on release. Escape calls `cancel_gesture`. The gesture takes one undo slot if it changes the document. For typing into the same text field, use `type_text` to coalesce the burst.
* **Prepared snapshot.** Use `Editor::replace` for a reviewed proposal, import or recovery. This preserves the prepared result when the current selection has changed. A proposal that depends on an old revision must be rejected.
* **Side effects.** Project history covers in-memory state. Stage files separately before adopting a new snapshot. For an example, follow [package import](../src/packages/merge.rs). An undo cannot retract a file sent to an external destination.

`revision` identifies a committed project state for the agent. `epoch` also changes during a drag so a frame can update while the revision stays fixed. An independent committed edit invalidates a pending proposal. Keep those two counters separate.

## The desktop component boundary

The [component library](../crates/rekala-ui/src/lib.rs) is a separate Cargo package. The desktop and the standalone gallery depend on it. Components receive values, draw with egui and return a response or a typed choice. They have no access to the open project, filesystem, MCP server or application renderer. A desktop adapter in [kit.rs](../src/desktop/kit.rs) supplies domain-specific colors and icons.

Use the kit for all desktop UI. If a control could work in a different screen, put it in the kit from the start. Keep feature-specific behavior with its domain owner. [Clippy checks](../clippy.toml) catch direct construction of standard controls in application code. The [review checklist](../.agents/ui-kit.md) covers the design decisions a lint cannot make.

The [asset Inspector](../src/desktop/inspector/asset.rs) shows the division of work. The host reads the asset and prepares its preview. A borrowed view draws the fields and reports the chosen action. [Placement rules](../src/desktop/library/placement.rs) determine what the user can do with the asset in a Scene or a Set. The library menu and double-click handler use those same rules. The [asset dispatcher](../src/desktop/actions/assets.rs) resolves the current selection and calls the editor.

Use a typed ID for a control or group. Captions and icons can change during a press. A [property group](../src/viewport/inspector/groups.rs) keeps its identity when the caption changes, so an expanded section stays open and a timeline reveal still reaches the right row.

## Extending the editor

### Add a command, shortcut or menu item

1. Add an [Action](../src/desktop/command.rs) variant and an arm in [dispatch](../src/desktop/actions.rs). Put the behavior in the corresponding module under `desktop/actions/` or in the editing library if an agent should use it too. Decide whether it can run with no project open.
2. Add an [Entry](../src/desktop/menus.rs) with its icon, label and action. Use `help` for a description and `badge` for information such as an aspect ratio. [Heading](../src/desktop/menus/bar.rs) owns the order of top-level menus and which ones can open.
3. Register the key in the [keyboard catalog](../src/desktop/keyboard/catalog.rs). For example, the redo entry gives `Ctrl+Y` priority and accepts `Ctrl+Shift+Z` as an alias. Use `.when(...)` for a context restriction and `.repeating()` only for an action that should repeat while held. The catalog supplies the keys for dispatch, menu hints and F1. A toolbar can request `keyboard::tip` for a fixed action.
4. Test conflicting contexts in the [keymap tests](../src/desktop/keyboard/tests.rs). For example, `W` trims the end on the canvas and selects a transform tool in 3D. An active text field, dialog or popup should retain its own keys. Right-drag navigation needs its movement keys.

A submenu keeps its parent entries, search and scroll position. Use the [popup code](../src/desktop/menus/popup.rs) for placement and routing. Opening a child should allow diagonal travel toward that child and preserve access to the parent's other rows.

### Add a panel or property

| Change | Start here | Checks |
| --- | --- | --- |
| Library tab | [LibraryTab](../src/viewport/workspace.rs) for the public ID and order, [header](../src/desktop/library/header.rs) for the icon and label, [library](../src/desktop/library.rs) for the body | Open it from the UI and by ID. Test the narrowest panel. The object tree has its own command. |
| Inspector page | [InspectorPage and channel](../src/viewport/inspector.rs), then [Inspector pages](../src/desktop/inspector/pages.rs) | Reveal the property from a track. Check search, selection changes and any differences between a 2D and 3D placement. |
| Property editor | [Row](../src/desktop/inspector/rows.rs) and [Control](../src/desktop/inspector/rows/controls.rs) | Try typing, dragging, keyframing and undo. Preserve stored choice IDs even if some choices are missing. |
| New resizable region | [Panel layout](../src/desktop/panels.rs) and [shell](../src/desktop/shell.rs) | Test hidden and maximized states, fractional scaling, the smallest window, double-click reset and restoration of the requested size. |
| Viewport tool | [Transform and layout](../src/viewport.rs) and [tool keys](../src/viewport/workspace.rs) | Compare toolbar order, keyboard selection and MCP for a camera, a light and a mesh. |
| New layer type | [Kind and Family](../src/construct/kinds.rs) and [Add menu](../src/desktop/menus/add.rs) | Include its stable ID in `ALL`. Verify creation, serialization, rendering, picking and whether the type is legal in a Set. |

Draw a tab strip with [segments](../crates/rekala-ui/src/segments.rs). Use [ToolRow](../crates/rekala-ui/src/tool_row.rs) when a toolbar needs space reserved on the right. Use [Kit](../crates/rekala-ui/src/lib.rs) for colors, icons and common controls. If you add a row with a variable height, have [sections](../src/desktop/inspector/sections.rs) measure and draw from the same list. Otherwise the last row can become unreachable after a resize.

Keep transient state beside the panel that owns it. A selection or a shader input can change while a picker is open. Store IDs for commands that survive the frame and recheck that their targets still exist when invoked. [Target](../src/desktop/inspector/surfaces.rs) captures a source, layer and material slot. The current pointer position and current selection can both change without retargeting that command.

### Expose an operation to an agent

1. Decide whether an existing operation or a field in [declarative composition](../src/documents/compose.rs) already expresses the change. A new button rarely requires a new wire operation.
2. For a new operation, add its wire name, access class and clock to [the registry](../src/mcp/operations.rs). `Guarded` requires a fresh project context and matching revision. [Session::call](../src/mcp/mod.rs) rejects guarded writes during a drag and consumes the context after a successful guarded operation.
3. Select the clock deliberately. `Handler` leaves timing with the handler, `Frame` translates frame and key times, and `Range` also translates inclusive first and last frames. Test a trimmed placement of a nested Scene with a nonzero offset.
4. Add the handler to [dispatch](../src/mcp/dispatch.rs). Validate arguments before changing state. Use the same project operation as the desktop. Keep details of egui widgets and keyboard focus out of the wire protocol.
5. Update the [stdio bridge](../tools/bridge/rekala_mcp.py), [bridge tests](../tools/bridge/test_bridge.py) and [agent skill](../skills/rekala-studio/SKILL.md). The contract check compares the version, operation names, access policy and supported import formats. It cannot establish that every argument does what the client expects. Exercise the public call on a disposable project and review the resulting frames.

### MCP files and user decisions

The [private mailbox](../src/link/mailbox.rs) and [stdio adapter](../tools/bridge/rekala_mcp.py) derive the same folder name from the canonical project path. On Windows it lives under `%LOCALAPPDATA%\Rekala Studio MCP`. A lease prevents two editors on the same account from owning that connection. Other processes running as that account are inside the trust boundary. A revision check protects the user from stale edits. It cannot authenticate a client.

Review images, requested WAV files and workspace captures use a checked `reviews` subfolder in that account. This keeps drafts out of a shared project. [Temporary files](../src/mcp/review/files.rs) belong to review records. Closing the link or evicting the review triggers best-effort cleanup. [Workspace captures](../src/desktop/connect.rs) are explicit saves. They remain available at the returned path.

* Keep `read_project` and `read_scene` free of persistent output. For a large or reusable JSON file use [export_document](../src/mcp/proposals.rs), a guarded operation. It writes both the editable document and its metadata into **Scene Edits**. Those files can be shared or synced with the project, including copies of proposals.
* The [Python review dialog](../src/desktop/scripts/review.rs) reads a specific version of a file. [Grants](../src/extensions.rs) check that version again before approval. New files start unchecked. Keep approval in the local UI and limit it to the current session. A Python child process runs with the user's permissions.
* To test a wire change, run the [architecture check](../tools/check_architecture.ps1) and [packaged skill exercise](../tools/skill_check.py). The former compares the schemas. The latter checks what the public client can actually do with a project.

## Preview and export

The [frame loop](../src/desktop/shell.rs) routes input, polls services, lays out the visible panels and paints the active workspace. When a gesture changes the epoch, the viewer and the visible shot preview get a chance to update before release. Menus and dialogs handle their input separately so one click cannot also activate the row it just opened.

The [preview scheduler](../src/desktop/preview/schedule.rs) prioritizes the playhead and finds the first missing frame ahead. The [worker](../src/desktop/preview/worker.rs) renders in bounded batches. [Presentation](../src/desktop/preview/present.rs) decides which result can reach the screen. Check the view, signature and epoch when investigating a stale preview. A frame number alone cannot identify a rendered picture.

For a difference between the preview and the exported picture, check the selected source, time mapping and framing first. Then follow the shared [renderer](../src/render/mod.rs). The [3D pass](../src/render/world.rs) separates camera setup, object collection, materials and GPU submission. [Export](../src/export.rs) and [encoding](../src/encode.rs) have separate responsibilities. Changing a codec cannot fix a missing object in the preview.

### Native graphics backends

The [Linux packaging notes](../tools/linux/README.md) cover the runtime layout, system libraries and verification. The platform entry point owns process paths. The renderer receives a wgpu device and queue without needing to know how the app was installed.

The [desktop](../src/desktop/startup.rs) and [offscreen renderer](../src/gpu/headless.rs) use [the same adapter settings](../src/gpu/backend.rs). wgpu selects among its primary backends compiled for the target. With the current features those are Vulkan and DirectX 12 on Windows, Vulkan on Linux and Metal on macOS. A backend still needs a working driver. The window also needs an adapter that can present to its surface.

Use `WGPU_BACKEND` to narrow selection during testing and `WGPU_POWER_PREF` to change the power preference. Both entry points default to high performance. Keep platform selection here, shader workarounds in the GPU module and render passes in WGSL. FFmpeg handles hardware decoding and encoding separately. A working Vulkan or Metal render alone says nothing about which codecs the machine can accelerate.

### Change a GPU pass

The [desktop](../src/desktop/preview.rs) uses the window's device and a submission callback that coordinates with window resizing. [Headless jobs](../src/gpu/headless.rs) share a device and queue in the process. Acquire a handle at startup and keep frame targets, caches and command encoders local to the job. A device loss invalidates the shared handle for the next acquisition. Never destroy a device borrowed by another job.

Use [the shader helpers](../src/gpu/program.rs) to report validation, compiler and memory errors to the caller. Keep user-facing names on pipelines. The DirectX backend can treat a shader module label as a source filename. Both startup paths use the same [compiler selection](../src/gpu/compiler.rs). On Windows the release loads DXC from the app's own directory by absolute path and falls back to FXC when the file is absent.

When a generated shader looks different on DirectX, check [loop translation](../src/gpu/loops.rs) before retuning its parameters. Some shaders use a WGSL `continuing` block to update several variables from the previous iteration. The DirectX path keeps those reads in the original scope for one specific loop shape. Both the original WGSL and the result go through validation. Recheck this workaround when upgrading Naga. [The preset tests](../tests/looks.rs) exercise Smoke, Fog and Melt, where a change in update order can remove most of the effect.

Choose the [lighting pass](../src/render/pipeline/lighting.rs) from the material's coverage. An opaque surface replaces each covered sample. Cutouts keep depth writes and can have partially covered edges. Translucent surfaces blend from back to front. Check a Scene used as a texture with both opaque and transparent backgrounds. The [screen tests](../tests/screen.rs) check that repeated frames match and that the background shows through the transparent parts.

### Preview audio after a seek

[Preview sound](../src/desktop/sound.rs) owns the playhead clock and sends the [output worker](../src/desktop/sound/driver.rs) the latest requested position. A new cue cancels pending decode work and gets its own clock and meters. The worker keeps the device for a short idle period. Reuse decoded audio only for the same project and edit epoch. The meter reflects samples consumed by the output callback before the listener’s volume control. A stalled device can release the playhead to elapsed time, then resume from the current tick. Keep [export mixing](../src/audio.rs) independent of monitor volume.

### Motion blur

[Motion blur](../src/render/motion.rs) evaluates the same project snapshot at nearby times. Preview, MCP review and export share this renderer. Seeking backward should reproduce exactly the same shutter as playing forward.

1. The [reference clock](../src/render/motion/clock.rs) maps through trims, retiming, nested Scenes and Sets. It compares **source pictures** so repeated 60 Hz ticks use the same exposure. It stops at visibility changes, holds and loop boundaries. The search is bounded to 12 ticks, 32 levels and 512 source visits. Mixed or irregular video rates use an estimate.
2. A flat image, shape or title with a known transform uses the actual pose on each side of a centered exposure. For footage, deformation, a camera or Scene Output, re-evaluate the effect stack up to the blur. The reference pass cannot add pick targets, change the selection or trigger a recursive exposure.
3. The [GPU estimator](../src/render/motion/estimation.rs) compares overlapping patches in a pyramid, filters suspect directions and carries edge motion into the area it crosses. The motion search tops out at 1280 pixels on the long edge. The output stays at the requested size. A one-pixel continuity texture gates likely cuts inside a video. Signed half-float vectors retain subpixel movement. A centered shutter also stores the stroke orientation modulo 180° to prevent opposite motions from canceling when filtered.
4. The [exposure shader](../src/render/motion_expose.wgsl) integrates premultiplied color in linear light. A centered video exposure estimates both halves from one reference picture. Backward uses a past picture and Forward uses a future one. Missing references, zero Blend and zero Blur leave the image unchanged.
5. At an edge, the shader checks whether the sample matches a fixed point or a moving point. It estimates foreground coverage and mixes it with the local background. When two surfaces move at different speeds, it checks both velocities before using a highlight from the slower surface. Fast occlusions can still confuse the estimate.

The Inspector converts Blur and Blend to percentages. The [effect catalog](../catalog/effects.json) and automation keep `shutter` in degrees, `strength` in 0–1, `samples` in 2–32 and `direction` as Both (0), Backward (1) or Forward (2). A project created before Direction existed loads the earlier trailing shutter. See [verification examples](parity.md#check-motion-blur).

### Fonts and review sheets

Project titles and review images share text layout. Buttons and menus belong to the desktop [design system](design-system.md). Keep editor chrome out of exported frames.

* For a missing family in the font picker, start at [device_fonts](../src/appearance.rs). The catalog indexes system fonts and the bundled face. A project font goes through [media import](../src/media.rs) and the renderer's [face reader](../src/render/typography/faces.rs). Import and reopen enforce the same size limit of 64 MiB per outline font. The [bitmap font reader](../src/render/typography/bitmap.rs) handles `.rekalafont` separately.
* For spacing, wrapping or a reveal that splits a glyph cluster, check [layout](../src/render/typography/layout.rs) and the shaped runs from the face reader. For a weight or outline that looks wrong, compare the variation coordinates with [coverage](../src/render/typography/coverage.rs). The atlas can reuse a glyph mask when only the fill changes.
* For missing characters in an agent review, check [review labels](../src/mcp/review/labels.rs). They use the renderer's fallback fonts and fit the heading and timestamps into the sheet margins. Test a long name on the narrowest tile. The sampled image must be unchanged.

The [guide layout](../src/viewport/guides.rs) supplies line positions, masks and snap targets to the canvas and the [image overlay](../src/viewport/guide_image.rs). Resolve a requested guide once before scheduling work. A comparison inherits the baseline’s guide. Compute the inner polygon against the full source aspect ratio so contact sheet rounding cannot shift the coordinates. Choose sample ticks using the clean picture. Draw guides on the review copy after readback. The cached texture and the encoder always receive a clean frame.

### Source files and recovery

[Video links](../src/media/links.rs) use paths relative to the project wherever possible. A video selected outside the project stores a file name and a random key. Its real path lives in a [local record](../src/media/locations.rs) bound to the account, canonical project folder, project ID, asset ID and key. Keep that path out of saved documents, MCP responses and packages. The MCP adapter accepts project files and already registered library IDs. Only a local file picker can grant access to a new external path.

Use `Project::asset_file` for playback and export. Use `asset_location` only when looking up a file for inspection or replacement. `expected_file` may identify a missing file and is useful for protecting sources from an export. Linked video import samples up to 192 KiB and records size and modification time. This is a change hint. Use full digests for copies, archive entries and Python approvals. [The watcher](../src/desktop/watch.rs) keeps disk checks off the UI thread. The editor and render snapshots share a transient media cache that never marks a project dirty.

[The media worker](../src/library.rs) handles import, collection and [replacement](../src/media/changes.rs). A different file requires a ticket-specific decision before publication. The folder search declines every uncertain match. Keep the asset ID and validate the old binding again when applying the edit. Python approval always belongs to the person using the editor. A file repair cannot grant it. [Packages](../src/packages/archive.rs) stream linked footage into the archive and verify the resulting copy.

### Add a media reader or encoder

[Media ingest](../src/media/ingest.rs) holds the input open from probing through publication. For a fresh destination it hashes the buffers it writes and checks the input again before committing the temporary file without replacement. A same-size name collision first compares bytes. Windows excludes writers while the handle is open. Linux also watches for writes that share a timestamp. Keep cancellation active through the last check. [The library worker](../src/library.rs) registers completed imports on the editor thread.

Keep accepted [file types](../src/media/formats.rs) and [decoder formats](../src/media/tools.rs) aligned. The release looks for the shipped tools beside the executable. Imported media uses a local file input and an explicit list of container formats. Generated input and raw video output use separate arguments.

| Operation | Implementation | Limit |
| --- | --- | --- |
| Probe or read a fixed response | [capture](../src/media/process.rs) | Bound stdout for the specific result and drain both pipes concurrently. Poll cancellation while waiting. |
| Decode frames or waveform blocks | [DecoderPipe](../src/media/process.rs) | Reuse the caller's buffer. A request times out after 20 seconds. A paused stream can remain idle. |
| Write an export | [Encoder settings](../src/export/encoder.rs) and [pipe monitor](../src/media/process/output.rs) | Interrupt a blocked write on cancellation or after 60 seconds. Allow 15 minutes for finalization. The time spent rendering a frame is separate. |

Use an explicit temporary destination until the export is complete. The [destination checks](../src/export/destination.rs) run before work starts and again before delivery. Preserve the original target during cancellation, failures and encoder fallback.

## Windows updates

The [desktop controller](../src/desktop/updates.rs) owns scheduling, notification and restart consent. [Worker jobs](../src/updates.rs) perform HTTPS, signature checks, file I/O and hashing off the render thread. Only the Windows desktop build links this client. Project data, MCP tools and scripts cannot set a feed URL or request an install through the editor.

The [stable feed](https://www.rekala.app/updates/v1/stable.json) is the only discovery endpoint. The [verifier](../src/updates/feed.rs) checks the embedded Ed25519 key, schema, stable channel and exact GitHub release URLs. The [local cache](../src/updates/cache.rs) serializes writers and remembers the latest accepted version. A modification time schedules the daily refresh. It never authenticates a file. Checks retry with backoff after failures.

The [transfer](../src/updates/transfer.rs) writes a bounded temporary file. A matching length and SHA-256 digest are required before replacement. A restart request rechecks the signed metadata and verifies the installer from an open file that denies writes and deletion. The UI rechecks the current project and jobs before launching [per-user setup](../src/updates/install.rs). Setup checks the registered location and previous version and waits for the old process to exit. Portable copies have no install path.

See [release signing and website publication](releases.md#windows-update-signing) for the other end of this contract. The ignored Windows test `public_stable_download` verifies the deployed feed and installer in a temporary file. It never starts setup.

## Verification

From the checkout root on Windows, run the following before proposing a change across modules.

```powershell
.\tools\check_architecture.ps1 -WithBridge
```

The [check script](../tools/check_architecture.ps1) runs formatting, Clippy and tests. It tests the component library, including its documentation examples, and verifies its dependency boundary. It builds the core alone, adds MCP and then checks the desktop with shader tools. The two headless configurations reject desktop dependencies in their normal dependency trees. `-WithBridge` adds the Python adapter tests and wire contract. Set `REKALA_STUDIO_TEST_PYTHON` to the full path of a compatible interpreter if the local runtime is elsewhere.

This command skips hardware-dependent tests. [Parity checks](parity.md) cover GPU readback, real window interactions, rendering comparisons and packaged MCP workflows. For a desktop regression, register input in [Exercise::begin](../src/desktop/exercise.rs). Put the steps and their checks in the module for that workflow. Use [interaction](../src/desktop/exercise/interaction.rs) for continuous input and hover behavior. A test should check the actual cursor, selection, value or resulting frame.

## Where to draw the next boundary

Keep a single editing library while the compiler can check the feature split. There are two places to watch as features grow.

* Many desktop modules still have access to the entire `App`. If a panel needs only a few fields, pass a smaller borrowed view. Move logic that requires no window into the library, where a test can call it directly.
* Project extensions and protocol arguments still carry JSON. Validate at the boundary and give shared editing rules a typed input. The package inspector is one example. [Contents](../src/packages/contents.rs) supplies the desktop with borrowed data and serializes the same fields for agents.

The component library already has two consumers. Revisit a further split of the editing core when a second consumer needs an independently versioned API or when compile times justify a separate dependency boundary.
