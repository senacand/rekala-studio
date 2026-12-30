# Verification and delivery

Use Windows PowerShell from the [workspace root](../README.md). The `studio.ps1` wrapper selects the checkout's Rust tools, forwards Cargo arguments and restores the environment. Use the checked-in lockfile. Keep `.tools`, `Runtime`, `target`, `work` and `dist` out of source edits. Edit generators, manifests and source assets. Verify the regenerated outputs separately.

## Choose tests by risk

| Change | First check | Then verify |
| --- | --- | --- |
| Documentation or instructions | Run `.\tools\check_contributor_docs.ps1` and check identifiers, flags and defaults against code. | Run any changed examples on a disposable project. Rust snippets in the design system run with the kit tests. |
| UI control or layout | UI package tests and both themes in the gallery | The feature in the desktop, narrow panels, focus, shortcuts, input and a visual comparison |
| Commands, selection or timing | The most specific Rust tests and a failing-case regression | One UI gesture and the equivalent programmatic operation, cancel, undo, redo and save/reopen |
| Shared core, dependencies or MCP | Architecture check with the bridge | Real stdio from the packaged client. Check inspection, guarded writes, review and stale revisions. |
| Rendering, shader, font, encoder or caching | Focused tests and shared architecture checks | GPU readback on supported backends, preview, comparison frames and exported audio/video |
| Runtime, trust or packaging | A fresh staged build with verified inputs | Isolated release checks, manifest and installer verification, then a separate release review for public distribution |

## Desktop and controls

```powershell
.\studio.ps1 test --locked -p rekala-ui
.\studio.ps1 clippy --locked --all-targets --features shader-tools '--' '-Dwarnings'
.\studio.ps1 run --locked -p rekala-ui --example gallery
```

The gallery opens a window. Pass `'--' --light --settings`, `'--' --narrow` or `'--' --picker` to check variants. For a local screenshot, append `--capture` and a new PNG path after the separator. Use fresh paths under `work`. See [the gallery guide](../docs/design-system.md#verify-a-change).

```powershell
.\studio.ps1 build --locked --features shader-tools --bin rekala-studio --example validate_shader
New-Item -ItemType Directory -Force -Path work | Out-Null
$trial = Join-Path $PWD ('work\layout-' + [guid]::NewGuid().ToString('N'))
$p = Start-Process -FilePath '.\target\debug\rekala-studio.exe' -ArgumentList "--check-layout `"$trial`"" -PassThru -WindowStyle Hidden -Wait
if ($p.ExitCode -ne 0 -or !(Test-Path -LiteralPath "$trial\passed.txt")) { throw "Inspect $trial" }
.\Runtime\python.exe -I -B -X utf8 tools\native_window.py
```

Only the debug app accepts exercise and capture switches. Inspect `passed.txt`, any `failed.txt` and relevant screenshots. Some tests intentionally trigger an interrupted gesture and verify recovery. A failure or timeout needs investigation even if another check passed. The native test uses its own windows. Run it on an interactive desktop and avoid other native dialog tests at the same time. `tools\native_window.py folders resize` runs only those two cases. Never point automated input at a user's editing session.

For a drag, move, menu, material or clip change use the corresponding [desktop exercise](../docs/parity.md#reproduce-the-desktop-checks). Put scoped environment overrides back afterward. Verify hover before press, behavior while held and the result after release. For performance, record the project complexity, hardware, backend, measurement endpoints and median or percentile. Preview texture latency excludes display latency.

## Linux packages

Follow [the Linux build and package checks](../tools/linux/README.md). Use fresh build and project directories. Check the real AppImage and installed Flatpak on an isolated profile. For Omarchy, build the generated PKGBUILD on Arch as a regular user, install it in a disposable system, check the desktop entry and open a `.rekala` project from the file manager. Test the local MCP launcher, visual and audio reviews, saving, reopening and export in each format. Verify the actual render adapter and video encoder separately. Software Vulkan can validate output without measuring native GPU performance. Use `verify` for hosted tests. Keep unsigned test packages local unless distribution was requested.

## Shared checks

```powershell
.\studio.ps1 fmt --all '--' --check
.\tools\check_architecture.ps1 -WithBridge
```

The [contributor check](../tools/check_contributor_docs.ps1) verifies local links and headings and parses PowerShell examples without running them. It covers `AGENTS.md`, `.agents/*.md`, the root README, architecture, design system, icon guide and parity notes. It also covers the licensing, build and release notes and the developer media setup. Keep repository links valid in a clean clone.

The [architecture script](../tools/check_architecture.ps1) includes that check and verifies the UI dependency boundary, headless core and MCP feature sets, desktop, release linting and the stdio contract. Use `-WithBridge` when verifying a change across modules. The kit is a separate workspace member. A plain `cargo test` from the root does not cover it.

Run the [GPU checks](../docs/parity.md#verify-gpu-rendering) on DirectX 12 and Vulkan when available. The full suite requires FFmpeg and FFprobe on PATH for development and `REKALA_STUDIO_FBX_TEST` pointing to a local rigged FBX. Prefer a known test fixture that can deform. Record unavailable paths rather than reporting them as passed. Use [the original editor comparisons](../docs/parity.md#compare-with-the-original-editor) for visual parity and migration-sensitive work. Check meaningful differences by eye on identical frames. An image error threshold alone cannot catch every interaction or spacing problem.

## Delivering a build

For hosted builds, see [Windows and Linux builds and releases](../docs/releases.md). Use the manual `verify` task to test without uploading a package. Never push a version bump, create a tag or draft a release without an explicit request. Keep [the version fields](../tools/release_version.py) and [workflow tests](../tools/ci/test_release.py) in sync with any release changes.

1. Follow the [build instructions](../README.md#build-from-this-checkout) and use new staging directories. Inspect the actual version, dependency pins, runtime and third-party notices. Never make an installer depend on a developer's PATH, local Python, game editor, personal project or identity.
2. Build an optimized executable and validator before bundling. Use the paired FFmpeg and FFprobe binaries and corresponding source and build scripts. Preserve the portable runtime, templates, Daybreak example, skill and SDK. Keep the product's installer name, upgrade identity and default `Rekala Studio` directory. The runtime builder and installer share [the retired module list](../tools/setup/RetiredPython.txt). Review it when updating Python packages. Take hashes from verified, archived releases. Mark files that were never shipped with a dash. Test a clean payload and a disposable copy of the previous release. Check rollback, a locked file, a modified file and a repeat upgrade. Never delete user content to pass an upgrade check.
3. Run [release checks](../docs/parity.md#verify-the-distributed-folder) on the staged directory with its own runtime. Inspect at least one review image and the export probe. A successful debug build does not verify the installed toolchain.
4. Verify the setup payload and hashes against the archive. Record the tested artifact and checksum. Distinguish extraction verification from a genuine install, upgrade and uninstall. After signing or rebuilding, verify the exact final files again. Never claim signing, publication, installation or external testing without evidence.
5. For a requested local update, preserve the previous verified build and confirm the target path and any untracked files. Check the open project first. Respect a request to let the user close it. Use normal close, keep unsaved work and project files safe, replace only intended build outputs, reopen the same project when appropriate and check the window. Reconnect stdio if needed.
6. Before a public release, include a defensive review of shared project handling, tool access classes, Python approval, process launches, package paths and bundled components. Surface remaining risks. Do not distribute or send anything without authorization.
