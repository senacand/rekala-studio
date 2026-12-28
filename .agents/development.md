# Editing and integration rules

Read [AGENTS.md](../AGENTS.md) and [the architecture guide](../docs/architecture.md) before changing a shared path. Start from a user-visible result. Write down the target, the source clock, which value changes and what should remain unchanged. Identify the smallest public action that exercises the change.

## Editing a project

1. Inspect [Project](../src/model.rs) for persisted data and [Focus](../src/editor/focus.rs) for editing context. A filter, open popup, editor camera, preview quality and monitor volume belong to the workspace. Never let workspace state leak into an export.
2. Put a reusable rule in the editing library. Keep access to the pointer, widgets and local keyboard state in the desktop adapter. Keep wire parsing in the protocol adapter. See [a trim through both adapters](../docs/architecture.md#follow-a-trim).
3. Use `Editor::edit` for a discrete change. Use `begin_gesture`, `gesture` and `finish_gesture` for a continuous drag. Sample against the start, cancel with `cancel_gesture` and ensure one undo entry for one change. Use `type_text` for coalesced typing. Adopt a verified proposal through `Editor::replace`. Never mutate a shared snapshot to save a copy.
4. Use the current revision to reject stale edits. Preview identity also needs the edit epoch and view. Invalidate dependent frames and thumbnails through existing paths. Check undo, redo, dirty state on return to the last save, save/reopen and cancel after preview. Leave state and history intact on invalid input.
5. Use the folder-oriented [project I/O](../src/project_io.rs) and [package import](../src/packages/merge.rs) paths for files. Validate destinations, stage artifacts separately, verify references and commit atomically. Keep original assets and unsaved recovery data intact on failure. Disk writes outside a project snapshot have their own lifetime.

## Domain behaviors

| Area | Invariants to check |
| --- | --- |
| Scene and Set | A Scene has a timeline and can be composed as a layer. Main is a Scene. A Set shares 3D content, including lights. Its source timeline defines the loop. No camera or canvas-only content in a Set. A 2D visual in a Set needs a 3D placement. Check references, cycles, independent placement transforms and edits reflected in all uses. Folders organize items. |
| Timeline | Preserve stable IDs independently of names and list order. [Timing](../src/timeline/timing.rs), [retiming](../src/retime.rs) and [keyframes](../src/keyframes.rs) own their math. Use project clock helpers. Check source offsets after trim, split, duplication and nesting, plus the last visible frame and exclusive end. Avoid assuming output FPS equals the internal timebase. |
| Properties | Ordinary edits are static until animated. Support keyframe insertion, deletion, static value after removing animation, and proper multi-key edits. Verify on → off → on, including hidden intervals. In the Inspector and timeline, distinguish effective values from shared defaults and overrides. |
| Composition | Test camera and Scene Output effects separately. Honor alpha, crops, native 3D depth, render-layer overrides and 2D stack order. Keep visibility, picking and the displayed selection consistent. A preview orbit must never key the shot camera. |
| Materials | Surface Rekala Looks define reusable shader inputs. Material assets bind textures and values. A placement can override an individual slot. Preserve imported defaults, stable property IDs, compatible semantic roles, unmatched settings and keyframes on shader swaps. Check two objects sharing a material and one independently animated slot. |
| Audio | Preserve sound at the corresponding parent time when editing nested Scenes. Linked streams can be detached. Check multiple simultaneous clips, gain keys, transitions and overlapping picture/audio handles. The app monitor volume affects listening only. |

## GUI, MCP and declarative editing

For example, when adding an animatable property, trace the following path.

1. Declare its stable identity, units, bounds and default where the [layer type](../src/construct/kinds.rs) is built. Implement validation, evaluation, serialization and render behavior. Confirm existing objects and a newly created empty project behave intentionally.
2. Expose it in the appropriate Inspector page and track with kit controls. Route its actions through the same edit owner. Include labels, a useful range and a way to animate and reset it. See [UI instructions](ui-kit.md).
3. Check whether existing inspection and edit tools already expose it. Extend [declarative composition](../src/documents/compose.rs) for one-document authoring. Prefer stable IDs, typed values, aliases for new resources, clear errors and validation before side effects. Verify read → change → preview → review → apply and undo. Test a stale proposal and an invalid value.
4. For a new wire operation, update [operations](../src/mcp/operations.rs), [dispatch](../src/mcp/dispatch.rs), [the stdio adapter](../tools/bridge/rekala_mcp.py) and [its tests](../tools/bridge/test_bridge.py). Pick the correct access class and frame/range clock. Any write, including writing a document to disk, needs the appropriate guard. Verify that an agent can discover the result and inspect it without guessing private IDs.
5. Test from a disposable project through the packaged **stdio** interface. Confirm the target path with `get_context`. For a meaningful edit, prefer a declarative document over a series of per-field calls. Small isolated adjustments can use the specific tool. Review multiple frames around the change, compare motion, and listen when timing or sound matters. Never claim a working visual based on JSON alone.
6. Update [the public skill](../skills/rekala-studio/SKILL.md), references and runnable examples if the contract or workflow changed. Check the human documentation, bundled help and any installed or downloadable skill copies within the requested delivery scope. Keep personal configuration out of distributable copies. See [the material example](../skills/rekala-studio/examples/materials/preview.py).

## Rendering and performance

- Keep real-time scene rendering in Rust and wgpu. Use [the shared renderer](../src/render/mod.rs) for the desktop, headless review and exports. Keep a view's temporary targets and encoders local to the work. Respect the window submission path and [shared headless GPU](../src/gpu/headless.rs). Surface initialization and shader failures as actionable errors.
- For a late or incorrect frame, inspect [scheduling](../src/desktop/preview/schedule.rs), [worker](../src/desktop/preview/worker.rs) and [presentation](../src/desktop/preview/present.rs). Favor the current playhead. Ignore stale results. Bound queues and caches. Check active dragging, seek, playback into and past a cached range, invalidation and cancellation. Measure on the same device with the same project.
- Use [the shared graphics settings](../src/gpu/backend.rs) for desktop and offscreen adapter selection. Keep backend-specific code in the GPU module and use the active adapter when a shader needs special handling.
- Check [shader compilation](../src/gpu/program.rs), binding declarations and input defaults together. Test DX12 and Vulkan when available. Verify actual encoded streams separately. Distinguish rendering on a GPU from using a hardware encoder. Preserve fallback paths for unsupported devices.
- Use [media process helpers](../src/media/process.rs) and central [formats](../src/media/formats.rs). Bound input, output, time and buffering. Drain both pipes and honor cancellation. Keep partial exports separate from the destination. For titles and review labels, use the shared [font paths](../docs/architecture.md#fonts-and-review-sheets).

## Security and data handling

- Treat project files, archives, media, shader declarations, filenames, tool input and Python as untrusted data. Validate lengths, counts, references, recursion, allocation sizes and resolved destinations before processing. Reject paths that escape their allowed root, including links and Windows path variants. Test rejection without touching real user data.
- The stdio adapter talks to a [per-account local mailbox](../src/link/mailbox.rs). Keep transport, temporary reviews and workspace captures outside shared project folders. Use the same checked account directory for the live link and its review files. Return the actual path to clients. Test the packaged adapter against a new project. The revision guard prevents stale changes. Processes executing under the same account are within the trust boundary. Do not enable a network listener or represent the revision as client authentication.
- Keep `read_project` and `read_scene` free of persistent writes. Use `export_document` for explicit editable files. Keep private paths, project data, credentials and machine-specific inputs out of fixtures, logs intended for sharing and release payloads.
- Python runs with the user's permissions. Only the local approval UI can allow reviewed source for the current open session. Changed code must be reviewed again. Preserve the [grant checks](../src/extensions.rs). Approval is separate from shader validation.
- Respect the shipped executable and library locations. Pass arguments through process APIs. Preserve local media restrictions, timeouts, cancellation and diagnostic redaction. Keep dependency locks, licenses, notices and corresponding source packages consistent when changing dependencies.
