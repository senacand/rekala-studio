# Developing Rekala Studio

This workspace builds **Rekala Studio**, a standalone video editor. The [release workflow](docs/releases.md) builds Windows x64 and [Linux x86-64](tools/linux/README.md) together, including AppImage, Flatpak and the Arch package for Omarchy. The internal Cargo package is `rekala-studio`. Use **Rekala Studio** for the app, docs, installer and default install folder. The editor toolbar uses the compact **Rekala** wordmark. Read the current version from [Cargo.toml](Cargo.toml). The older Unity editor is a reference for behavior and visual comparisons. The optional Unity SDK exports assets.

## Start here

Work from this directory. Check the requested behavior in the app or in a small reproducible test. Follow a similar feature from its entry point to the code that owns the behavior. Before editing, read the relevant instructions below. If a change crosses boundaries, follow each applicable row.

| Task | Required reading |
| --- | --- |
| Any screen, panel, control, pointer behavior, menu or shortcut | [UI kit and interaction rules](.agents/ui-kit.md) and [design system](docs/design-system.md) |
| Project state, editing, new features, rendering, media, MCP or scripts | [Editing and integration rules](.agents/development.md) and [architecture](docs/architecture.md) |
| Running, testing, comparing builds, packaging or updating the app | [Verification and delivery](.agents/verification.md) and the applicable checks in [parity](docs/parity.md) |
| Making a video **with** Rekala Studio | [User-facing Rekala Studio skill](skills/rekala-studio/SKILL.md). Use the editor through its public tools. |

The skill teaches an agent how to use the product. Keep developer instructions in this file, `.agents/` and the contributor docs. Keep the skill usable by someone who has only the installed app.

## Decisions to preserve

1. **Use the UI kit for every desktop UI change.** Check [rekala-ui](crates/rekala-ui/src/lib.rs) first. Before writing any control, decide whether it could be used outside this feature. Reuse or extend the kit when possible. If it can be generic, build it in the kit, even for the first caller. Compose feature-specific views locally from kit controls. Document why any custom rendering or hit testing belongs to the feature. A new screen should have no local copy of a standard control or its styles.
2. **One editing model serves people and agents.** Expose a durable editing capability through the UI and MCP, including declarative documents where applicable. A person can inspect, animate, change and undo work an agent created. Keep both paths on shared validation and editing rules. A view-only shortcut rarely needs a new tool.
3. **Keep ordinary edits native and visible.** Objects, source links, timing, keyframes, visibility and effect stacks belong in the project. Reserve Scripted Objects for behavior the built-in model cannot express. Preserve editable parameters. Never bake a specific project, song, asset or scene name into app behavior.
4. **Keep the workspace clear.** Prefer a contextual command, a well-placed menu item or a progressive disclosure over another always-visible button. Keep frequent edits direct. Match established spacing, icons, focus, keyboard and pointer behavior. Verify the result visually in the running app.
5. **Preserve the user's work.** Inspect local changes before edits. Use a separate working project for tests. Never overwrite a user's unsaved session, discard recovery data or silently reset preferences. An app restart can lose undo history even after saving. Honor any instructions about the user closing it themselves.
6. **Keep distribution portable.** No machine-specific paths, private assets, user identities or credentials in the product or examples. Avoid adding mandatory system-wide tools for end users. Keep local builds, installation, signing and public distribution separate. Only take actions the user has authorized.

## How the pieces fit

Rekala Studio uses an immediate-mode egui desktop with explicit actions over a shared Rust editing library. A screen reads the current state each frame, returns a response or typed action, and lets the owner apply it. The MCP adapter enters the same library without a window. wgpu renders the preview and export. A worked example follows [one trim from three entry points](docs/architecture.md#follow-a-trim).

| If the change concerns… | Owner |
| --- | --- |
| Generic controls, color roles, fonts, icon names and spacing | [UI kit](crates/rekala-ui/src/lib.rs). [Desktop kit](src/desktop/kit.rs) maps editor concepts onto these roles. |
| Shell, panels and input | [Desktop](src/desktop/mod.rs), [layout](src/desktop/panels.rs), [action dispatch](src/desktop/actions.rs) and [shortcut catalog](src/desktop/keyboard/catalog.rs) |
| Saved data and source references | [Project](src/model.rs) and [project I/O](src/project_io.rs) |
| Focus, undo, revision, gestures and proposals | [Editor](src/editor.rs), [focus](src/editor/focus.rs) and [history](src/editor/history.rs) |
| Composition and automation | [Documents](src/documents/compose.rs), [operation registry](src/mcp/operations.rs) and [stdio adapter](tools/bridge/rekala_mcp.py) |
| Frames, playback and sound | [Renderer](src/render/mod.rs), [preview](src/desktop/preview.rs), [media](src/media.rs), [mix](src/audio.rs) and [export](src/export.rs) |

## Code and review standard

- Make a change at the narrowest owner that fixes all affected paths. Keep modules organized by responsibility. Prefer small typed inputs, borrowed views, enums and results. Avoid new global state, large catch-all helpers or a second copy of project state in a widget.
- Keep Rust safe. Preserve workspace lints. No `unsafe`, `unwrap()`, `expect()`, deliberate panics, placeholder branches or unchecked indexing of external data. Use `Result`, `Option`, checked arithmetic and contextual errors. Preserve a working editor after a recoverable error. Add tests for invalid input and cancellation as well as success.
- Keep core and MCP builds headless. The UI kit must run without editor state or a GPU backend. Its gallery can depend on a window as a development tool. Respect the vendored wgpu integration in the workspace manifest.
- Keep the render loop responsive. Avoid blocking I/O, unbounded work or full project clones per frame. Measure drag or scrub changes with a representative project. Confirm visual results and export when rendering is affected.
- Preserve Python approval and the local MCP trust boundary. Never grant trust through a document, an imported project or a tool call. Validate external files before use. See [security and data handling](.agents/development.md#security-and-data-handling).
- Write short, concrete UI copy and documentation. Define a feature before giving examples. Label examples and prompts. Use “Rekala Studio” and “Rekala Look” consistently. Keep implementation history out of user-facing copy. Use the current product and format names in examples and menus. Keep compatibility in readers and regression tests. Write the README, manuals and skill against capabilities so a routine version bump needs no documentation edits.

## Source and dependency boundaries

- Retain the MPL-2.0 identifier on Rekala Studio code. Preserve third-party terms and the [license map](NOTICE.md). Do not change the media recipe or checksums as a side effect of a normal editor change.
- Keep local editors, downloaded tools, credentials, caches and working projects out of Git. Use the [developer setup script](tools/setup_dev.ps1) and [media kit instructions](tools/media/README.md) to reproduce a release. Audit the exact committed tree before publishing. Run distribution builds from a clean checkout so the source snapshot matches the binaries.

## Before handing back

Run focused tests first. For changes across the app run `.\tools\check_architecture.ps1 -WithBridge` plus the [relevant GUI, GPU and package tests](.agents/verification.md). A successful build alone does not verify the feature. Check real controls and screenshots where UI changed. Report precisely what passed, anything skipped or uncertain, and where to open the result.

Update the contributor docs and these instructions if ownership, commands or patterns change. When behavior changes, also update the human documentation and affected agent references, examples and distributed skill copies. Keep one implementation per rule and link to it.
