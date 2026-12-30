# Verifying the editor

The optional comparison tests use a local Unity prototype as a reference. Compare the same project, open Scene or Set, local frame, editor view, active property, theme and window size. A different selection changes the controls even when the output picture stays the same.

[Architecture and development checks](architecture.md#verification) cover the dependency boundaries and the tool contract. Run them before comparing the application on a GPU.

## What the checks cover

| Area | How to check it |
| --- | --- |
| App shell | Compare the logo, menus, history, title, save control, MCP status and Export button. Repeat at small and large window sizes. |
| Selection | Inspect a point light, a directional light, a model, a camera and a text layer. Check the changing toolbar, tab spacing, property list and timeline together. |
| Desktop editing | Use the pointer and keyboard exercise below. The script sends input to the real editor and checks the document after each operation. |
| Rendering | Run the GPU tests on both backends. Compare matching frames, including the editor camera, output camera, mixed 2D and 3D layers and exported video. |
| Agent editing | Use the packaged skill to build and review a project over stdio. Check edits, preview, apply, undo, audio review and export. |
| Existing projects | Compare disposable copies in separate editors. Check the project library, nested timing, linked Sets, camera outputs, lights, custom materials and script permissions. |

User projects, their media and the comparison gallery stay outside the distributed application.

## Reproduce the desktop checks

Run from the project root in PowerShell on Windows. Use a fresh output directory for each run. Debug-only exercises require the debug binary.

```powershell
.\studio.ps1 build --locked --features shader-tools --bin rekala-studio --example validate_shader
New-Item -ItemType Directory -Path work -Force | Out-Null
.\target\debug\rekala-studio.exe --check-layout work\desktop-first
.\Runtime\python.exe -I -B tools\native_window.py
```

The layout run saves its screenshots and a final `passed.txt`. Use the same window size when comparing menus. The Rust header deliberately leaves 10 pixels between MCP and Export and gives both controls the same height. The reference had a 5-pixel gap and a shorter MCP button. On failure, inspect `failed.txt`, the last captured frame and the player log. The window test uses independent temporary projects for closing a clean window, saving, discarding, cancelling and picking folders.

The media exercise uses a known test movie with two different audio streams. Supply that fixture to the debug build with `--check-desktop work/film-first --check-film PATH`. A random movie may have different frame counts, streams and waveforms.

### Object dragging and menus

Run the pointer exercise with an empty output folder. It sends 64 moves on consecutive editor updates for each drag. The checks cover moving and resizing a title, moving a 3D object, scrubbing its scale, cancelling a drag and releasing the button at a new position.

```powershell
$env:REKALA_STUDIO_TEST_INTERACTION = "1"
.\target\debug\rekala-studio.exe --check-layout work\input-first
$env:REKALA_STUDIO_TEST_INTERACTION = $null
```

Read the four `interaction *.txt` files in the output folder. Each reports the number of changed values, the number of previews shown before release and the delay from each sampled edit to the corresponding preview texture. The measurement ends before the monitor displays the picture. The final preview must match the committed edit. Undo must restore its original position.

Repeat the check in a new folder with any of these options. Clear each variable after the run.

| Environment variable | What it tests |
| --- | --- |
| `REKALA_STUDIO_TEST_FULL_FX=1` | Six output effects at Full preview quality. |
| `REKALA_STUDIO_TEST_SLOW_PREVIEW=1` | A 32 ms delay per render. The editor should keep showing completed frames while the pointer moves. |
| `REKALA_STUDIO_TEST_DRAG_PROJECT` | Set this to the absolute path of a disposable project copy. The test adds its layers in a temporary Scene unless you also set `REKALA_STUDIO_TEST_DRAG_SCENE` to a source ID. It skips the menu checks that rely on a fixed timeline layout. |

For the menu checks, compare the following screenshots from the same run.

| Sequence | Expected result |
| --- | --- |
| `ruler.png` and `ruler-right.png` | The menu follows the click on the ruler. The playhead stays put. |
| `add-3d.png` → `back-to-parent.png` → `add-2d.png` | A diagonal move across other rows reaches the 3D submenu. Returning to **Studio packs** highlights it immediately. A different branch opens after the Windows menu delay. |
| `three-levels.png` → `back-one-level.png` → `back-two-levels.png` | Hovering a different command in an ancestor closes only the menus below that level. |
| `storage-left.png` → `left-return.png` and `left-pause.png` | A left-opening submenu stays open during diagonal travel. Pausing over a row on the way there selects that row after 220 ms without further movement. |
| `layer-timing.png` → `layer-parent.png` | The pointer can return from **Layer timing** to **Split at playhead**. Hovering leaves the clip intact. A deliberate click inside the triangle still trims the clip and Undo restores it. |

The exercise reads egui’s cursor output on the canvas and timeline. Hover over the selected object's interior and expect the normal arrow. A resize handle or trim edge still changes the cursor. Check dragging and the cursor after release separately.

The exercise also checks search focus on return, Esc, clicking the toolbar button again and switching menus with the keyboard.

### Puppet and 3D placement

Set `REKALA_STUDIO_TEST_PINS` to the local Petals illustration from the desktop test fixture. Run `--check-layout` again in a new folder. The test poses the drawing, checks its keyframes, opens the mesh, removes and restores the pins, places the drawing in 3D, then crops and resets its source. Clear the variable before returning to the general layout test. Pass the capture folder name to `tools/ui_review.py --pins` to include these states in the comparison.

### Transitions

Use a video with audio for the media exercise. The pointer test right-clicks the fade on the waveform and switches its curve, then changes the duration of the picture transition using the same clip. It checks the other transition and the playhead after each edit and undo. After splitting the video, the test selects its two edges by clip name, adds a dissolve and changes the alignment while the crossfade stays in place. Inspect `sound-context.png`, `transition-context.png`, `transition-targets.png` and `picture-pair.png`.

### Material slots

Run `tools/check_release.ps1` with `-Check surface_check` as described below. Use the printed test folder from a successful run. The desktop check drives the real controls, including creation, assignment, texture drag, color picker, numeric edits, independent copies, undo, keyframing and shader changes.

```powershell
$env:REKALA_STUDIO_TEST_SURFACES = Join-Path (Read-Host "Surface test run folder") "Test Cut 東京"
.\target\debug\rekala-studio.exe --check-layout work\ui-materials
.\target\debug\rekala-studio.exe --check-layout work\ui-materials-light --light
Remove-Item Env:REKALA_STUDIO_TEST_SURFACES
```

Both tests expect a disposable copy of the example. They leave the saved files unchanged. Inspect `instance.png`, `shared.png` and `keyed.png` together.

The same run opens **Find 2 uses** from the layer menu and again from a property. Check `uses.png` and `property-found.png`. The first search changes performers. The second selects **Position X** on the original performer at the same frame. `cargo test --lib find_uses_intersects` checks separate trims, a hidden layer and the return path through two nested Scenes.

### Linked footage, replacements and motion

Run the desktop check with `--check-film` and a short video containing two audio streams. The linked footage exercise works on a disposable copy. It moves the source during editing, compares a different video in its place, cancels, accepts and collects the replacement. Check `media-issues.png`, `media-long.png` and `media-indicator.png`. The fields and rows must share both outer edges, with the thumb outside the rows. Check that reopening from the count, searching by path and repairing a subset leave the unresolved files on the list.

Run `tests/linked_video.rs` with the ignored tests enabled for FFmpeg, export and package checks. Use a moved copy of an older project to verify that a relative video path survives without the original folder. Only the local picker may relink to an external file. Replacing or restoring a Python file must never authorize new code.

Check the quarter points of a new position change from 0 to 1. Expect 0.25 and 0.75. Existing Smooth tracks keep their original values. The desktop exercise drags the first Linear handle, applies a custom curve and undoes the change.

### Long recordings and timeline snapping

Use an hour of synthetic video with continuous audible audio, a local scratch folder and a working default audio output. Run the timing example on the same drive for each comparison. It reports probe time, first copy progress, registration-ready metadata and the first frame decode. It does not include waveform generation. The opt-in [device test](../src/desktop/sound/probe.rs) compares the mix with samples requested by the device and silences the probe before playback.

```powershell
$movie = Read-Host "Absolute path to a one-hour video with a continuous test tone"
$scratch = Read-Host "Existing scratch directory with room for the footage"
.\studio.ps1 run --locked --features shader-tools --example import_timing '--' $movie $scratch
$env:REKALA_STUDIO_AUDIO_TEST = $movie
try {
    .\studio.ps1 test --locked --features shader-tools --bin rekala-studio '--' desktop::sound --nocapture
} finally {
    Remove-Item Env:REKALA_STUDIO_AUDIO_TEST
}
```

In the pointer exercise check `marker-snap.png`. Drag the ruler near a marker, a beat and a clip edge. Hold Alt to pass through. Toggle snapping with N and repeat. Direct project ticks and keyboard frame steps should stay exact.

## Verify GPU rendering

The full test run needs a driver, FFmpeg and a skinned FBX with movable bones. Supply a local test asset. The file does not ship with the editor.

```powershell
$env:REKALA_STUDIO_FBX_TEST = Read-Host "Absolute path to a rigged FBX test file"
$env:WGPU_BACKEND = "vulkan"
.\studio.ps1 test --locked --features shader-tools --lib --bins --tests '--' --include-ignored
$env:WGPU_BACKEND = "dx12"
.\studio.ps1 test --locked --features shader-tools --lib --bins --tests '--' --include-ignored
```

The tests read pixels back from wgpu. They check layer order, camera alpha, model deformation, 2D pins, live material edits, GPU text, shadows, script permission changes and LUT output. Hardware video encoding is a separate path. Check the actual encoder reported by the packaged export test. A Vulkan render can use a CPU encoder.

The [gallery check](../examples/catalog.rs) renders all built-in effects, transitions and packs. It detects a blank poster and checks that each transition changes as it runs. Output goes to `work/card-check`. Keep the first run in a separate folder before comparing the second backend.

```powershell
.\studio.ps1 run --locked --features shader-tools --example catalog
```

[The Look tests](../tests/looks.rs) also compare selected live previews with the bundled images at a reduced resolution. This catches missing smoke and noise without requiring identical subpixel sampling on every GPU. If you change the timing of a still, update its image in `assets/gallery` and check the animation in the library.

### Check motion blur

Run the [offscreen tests](../tests/motion_blur.rs) with both `dx12` and `vulkan` on Windows. The tests hold the source clock constant while varying project nesting, then compare a translation and a zoom against known linear-light exposures. Watch for changes to stationary detail, cut frames, alpha and repeated seeks.

```powershell
$env:WGPU_BACKEND = 'vulkan'
.\studio.ps1 test --locked --test motion_blur '--' --ignored --nocapture --test-threads=1
```

For a visual check, choose a 16:9 movie with movement and a cut, then render the same 60 timeline ticks twice. Choose fresh output folders. In this example the video sits inside a nested Scene, so the effect belongs to its placement.

```powershell
.\studio.ps1 run --locked --example motion_review '--' $movie work/clear 120 60 960 1 0
.\studio.ps1 run --locked --example motion_review '--' $movie work/blur 120 60 960 1 180 0
```

The [review tool](../examples/motion_review.rs) takes a movie, output directory, first tick, number of ticks, preview width, nesting depth (0–4), shutter angle in degrees and optional direction (0 centered, 1 backward, 2 forward). It uses a 30 fps project and one PNG per 60 Hz tick. Compare identical tick numbers. Check text over moving footage, a stationary background, and the first picture after a cut. Timings cover rendering and GPU readback and exclude saving the PNG. Keep the backend, input, resolution and requested range fixed for comparisons.

## Verify the distributed folder

The [skill check](../tools/skill_check.py) compares a clean PNG with another clean PNG after a guided still, checks the framing polygon on a baseline pair, and verifies the editor view and selection. Inspect `motion-guides.jpg`, `shorts.jpg`, `guide-pair.jpg` and the 60-frame clip. No guide should reach the clip.

Use a local build assembled with [the packaging steps](../README.md). The checks launch only the named executable, limit PATH to system folders, use the bundled Python and skill, and create a project in a new folder with spaces and non-ASCII characters. The log and captures remain under `work`.

```powershell
.\tools\check_release.ps1 -Build ".\dist\My local build" -Backend vulkan -Check skill_check
.\tools\check_release.ps1 -Build ".\dist\My local build" -Backend dx12 -Check looks_check
.\tools\check_release.ps1 -Build ".\dist\My local build" -Backend vulkan -Check surface_check
```

The first check uses an agent’s normal tools to build a project with three Scenes and a Set. It reviews frames, compares alternative edits, verifies audio and exports a video. The second creates a template for each type of Rekala Look, changes the shader and tests error handling and retained keyframes.

### Check a material package in another project

Run `tools/sound_check.py` using the packaged Python interpreter. The first project must be new, empty and connected to MCP. The script uses the public skill to generate the example assets, review a single `compose_project` proposal and compare it with the applied Scene. It saves the project and exports the Scene, its Set and the materials used by both models.

```powershell
$build = Resolve-Path '.\dist\My local build'
$project = Read-Host 'Folder of a new empty project connected to MCP'
& "$build\Runtime\python.exe" -I -B -X utf8 tools\sound_check.py $project $build
```

Close that project, open another new project, connect MCP and run the second check. It imports only the archive and verifies that the new project has a Scene, a Set and five editable materials.

```powershell
$second = Read-Host 'Folder of the second empty project connected to MCP'
& "$build\Runtime\python.exe" -I -B -X utf8 tools\sound_check.py $second $build --import-package "$project\Exports\Sound check.rekalapackage"
```

Reopen each project. Compare the canvas at ticks 0, 22, 60 and 96. Only the orange jacket should light up. In **Sets → Performers**, select **Left performer**. Check the **Clothing** slot in **Materials**. The fabric and emission have local overrides. The other model still uses the turquoise shared fabric.

## Compare with the original editor

The compatibility suite uses the `-batchmode` interface in the debug executable. Run `cargo build --locked` first. For a packaged app use `tools/check_release.ps1`, which connects through the public MCP interface.

The compatibility suite needs the prototype checkout and its verification scripts. Some checks also use the original documentation assets, downloaded skill and a local production project. These are optional development inputs. They are not installation requirements.

```powershell
$unity = Read-Host "Path to the reference checkout"
$referenceBuild = Read-Host "Path to the reference Windows build folder"
$build = ".\dist\My local build"
.\Runtime\python.exe -I -B tools\stage_checks.py $build --name comparison
$player = ".\work\comparison"
$python = "$player\Runtime\python.exe"
$overview = Read-Host "Path to a large .rekala test project"
& $python -B tools\parity.py $unity --build $player --suite --overview-project $overview
```

The staging command copies `ReviewSans.ttf` from the bundled Plus Jakarta Sans source. It also looks for `Dusk-FM.rekalascene` and `Wildflowers.rekalapackage` in the sibling `rekala-studio-docs` downloads. Only the tests that use those files require them.

For a smaller test, use `tools/parity.py $unity audio_links wgpu_camera_alpha --build $player`. Cases prefixed with `wgpu_` wait for a live wgpu frame instead of requiring Unity’s renderer label. The original project and image assertions still run. The large overview uses the file passed in `--overview-project`. The documentation cases use a sibling checkout. See `tools/parity.py` for their inputs.

The comparison launcher uses the executable name expected by the original harness in a fresh staging folder. It never replaces the installed Unity player. Recreate the staging folder with a new name after rebuilding.

The [fixture adapter](../tools/legacy_launcher.py) reads a trusted copy of the original `check_workspace.py`. In a scratch folder, it replaces the old connection test with a retry of `get_context` and routes explicit document file requests through `export_document`. It leaves the project, image, revision and tool result checks intact. The app keeps live MCP messages in a folder belonging to the Windows account.

Use a full FFmpeg on your development PATH to **generate** test media. The `soundtrack` fixture needs encoders for formats such as MP3 and Vorbis. The bundled FFmpeg only needs to decode these inputs. Keep the packaged tools beside the staged executable so the app exercises the same readers as a release build.

### Match screenshots

```powershell
$site = Read-Host "Path to the landing page checkout containing the demo"
& $python -B tools\compare_workspaces.py $unity $site $referenceBuild unity-check --controls --plane
& $python -B tools\compare_workspaces.py $unity $site $player rust-check --controls --plane
& $python -I -B tools\layout_audit.py work\offsets.json work\unity-check work\rust-check
```

The two workspaces use independent project copies. Use `--size 1024 640`, `--size 1280 720` and `--size 1920 1080` with new folder names to check responsive layout. Below 1248 × 710 logical pixels the entire workspace scales to fit. Run `tools/native_window.py resize` to verify both size limits and the return to normal size with real window messages. This test resizes and clicks only its own hidden editor. The audit searches a four-pixel neighborhood and reports the best offset and mean absolute RGB error per region. The threshold is one pixel per axis and 12 levels per color channel. A passing measurement does not establish pixel identity. Check glyphs, occluded controls, tooltips and animation by eye.

### Compare the canvas controls

Run both captures with `--themes dark --guides` in new folders. The check uses the same layer and frame for the eight original guides, the unobstructed canvas and a view at 165% zoom. It confirms the reported pan and zoom after changing views. The layout audit can compare the guide folders as another pair. Compare the canvas in the viewer without scaling the screenshots.

Check wheel zoom after panning away from the center. The content under the pointer should stay still unless the pan limit is reached. In the desktop exercise, check the scale and rotation of a text layer, then the video crop. The input sequence moves the crop, adjusts one edge at quarter speed, exits with Enter and undoes each change.

To check the media controls, capture the same two-stream clip in both editors. The script creates its own temporary media and project.

```powershell
& $python -B tools\compare_media.py "$unity\Tools\verify" $referenceBuild work\unity-media
& $python -B tools\compare_media.py "$unity\Tools\verify" $player work\rust-media
```

Use `--media-pair unity-media rust-media` in the gallery command to include both the picture and sound Inspectors. For private projects, `tools/compare_project.py` checks the playhead and rendered frame before capturing the workspace. Run it once per editor with the same project, views and frame numbers. Use `--sequence-pair "My shots" folder-a folder-b` for each pair. The gallery copies the images into its output directory. Keep that directory separate from release packages.

Use `tools/ui_review.py --help` to assemble a local comparison gallery when the original dialog and animation captures are available. Hold Space in the gallery to see the original editor.

### Check Preview and nested timing

Use `--preview --themes dark` with `tools/compare_workspaces.py` on each editor. The check scales a Scene clip to half size and opens the same source through that clip. The local canvas should fill the frame. Preview should show the smaller picture inside the parent. Back should restore the canvas.

Add `--review` on the Rust run to verify the MCP monitor. The check renders a 1280-pixel still, moves one frame forward, moves back, changes the monitor mode and edits the placement. Only a matching frame from the current project can replace the live monitor image. The test also verifies that a request for a new monitor mode leaves the active view alone.

For a small display use `--size 1024 640 --themes dark --extended --controls` on each editor. The layout audit measures the actual scaled screenshots. A difference of one pixel can result from font rasterization.

## Compatibility boundaries

* The native renderer reads geometry, skins, morphs and supported material settings. Existing Unity-only AssetBundles require the original source or an export through the [Creator SDK](../sdk/unity/README.md). A Unity shader that depends on C# callbacks or a custom Unity render pass needs a compatible implementation.
* New Rekala Looks use WGSL. Source conversion supports a subset of single-pass HLSL. Verify the output of every nonstandard material. The renderer validates imported shaders during conversion and when building a GPU pipeline.
* Python approval is per session. A disabled extension can change the output of a project that uses it. Compare with the same permission state.
* UI text, antialiasing and preview sampling can vary between the engines. Driver and codec support depend on the machine. The Windows tests do not establish compatibility with macOS or Linux.
* These checks cover individual workflows and selected frames. They do not compare every combination of settings or every frame of a production project.
