# Rekala Studio

A standalone video editor with a 2D canvas, a 3D workspace and a shared timeline. The editor and renderer run in Rust. The desktop UI uses egui, and wgpu renders both the live view and exported frames.

[Website](https://www.rekala.app/) · [Documentation](https://www.rekala.app/docs/) · [Download for Windows](https://www.rekala.app/docs/installation.html)

[Build from source](#build-from-this-checkout) · [Windows and Linux builds and releases](docs/releases.md) · [Media tools](tools/media/README.md) · [Developer documentation](docs/architecture.md) · [Release notes](https://github.com/senacand/rekala-studio/releases) · [License](#license)

![Rekala Studio with the REWIND title selected on the 2D canvas, the Effects gallery on the left, text controls on the right and animation keyframes below](docs/images/rekala-studio-editor.png)

## Run the app

1. Open Rekala Studio. For a source checkout, start with the [build instructions](#build-from-this-checkout).
2. Run **Rekala Studio.exe**. Choose **New project** for an empty timeline or **Open project** for an existing project folder.
3. Choose **Help → Documentation** to open the [online manual](https://www.rekala.app/docs/). **Help → Add Daybreak example** also works offline. The optional Unity exporter is in `SDK`.

On Windows, choose **Help → Check for updates** or change the daily check in **File → Preferences → App updates**. The installed app verifies the signed release information and downloads updates in the background. Choose **Restart and update** when your work is saved. Portable copies offer a ZIP download. If your copy has no update command, [install a newer build](https://www.rekala.app/docs/installation.html) first.

## Project files

Choose **File → Open project** and select the project folder. To move a project, copy the whole folder so the edit stays with its assets.

| File | Extension |
| --- | --- |
| Project | `.rekala` |
| Look | `.rekalalook` |
| Material | `.rekalamat` |
| Package | `.rekalapackage` |
| Scene | `.rekalascene` |
| Bitmap font | `.rekalafont` |

## Connect an AI agent

Open a project and choose **Help → MCP settings**. Copy the connection details into your AI app so it can edit the open project. If you move Rekala Studio, update those settings.

The [Rekala Studio skill](skills/rekala-studio/SKILL.md) teaches your agent to plan whole scenes, edit individual layers and review the results. Choose one way to install it.

**Skills CLI**

Run this in the folder where you work with your agent.

```sh
npx skills add senacand/rekala-studio
```

**Claude Code plugin**

Run this in your terminal to add the Rekala marketplace and install its skill.

```sh
claude plugin install rekala-studio --marketplace senacand/rekala-studio
```

See [setup instructions](https://www.rekala.app/docs/assistant.html#install-the-rekala-studio-skill) for older Claude Code clients and manual installation. Before editing, ask your agent to run `get_context` and confirm the project path and the `wgpu` backend.

A project may contain executable Python. Only enable scripts you trust. Approval applies to the open session. The worker has the current user’s permissions.

## Reusable materials

Create a material under **Assets → Create → Material**. Select a model and use its **Materials** tab to assign the asset by slot. Edit shared values on the material itself or add keyframes under **This slot only** on a placement.

For an agent, start with `get_context` and `inspect_materials`. Include the Surface Rekala Look, images, material definitions, Sets, Scenes and slot overrides in one `compose_project` document. The [material reference](skills/rekala-studio/references/surfaces.md) includes a [runnable example](skills/rekala-studio/examples/materials/preview.py).

## Contributing

Open the checkout at this folder when using a coding agent. [AGENTS.md](AGENTS.md) lists the development rules and links to the [UI checklist](.agents/ui-kit.md), [integration notes](.agents/development.md) and [test commands](.agents/verification.md).

Start with [How Rekala Studio fits together](docs/architecture.md). It traces a timeline edit through the desktop and MCP, explains which state belongs in the project and shows where to extend panels, commands and tests.

For UI work, start with the [design system](docs/design-system.md). Run the live component gallery independently of the editor. It uses the same theme, widgets and icons as the desktop.

```powershell
.\studio.ps1 run --locked -p rekala-ui --example gallery
```

## Build from this checkout

For **Linux x86-64**, the [release workflow](docs/releases.md) builds an AppImage, a Flatpak and a native Arch package for Omarchy. See [Linux installation and testing](tools/linux/README.md). All three include the Python runtime, MCP adapter, FFmpeg and FFprobe.

### Windows

Use **Windows x64**, PowerShell 7, Git, [Rust](https://rustup.rs/) 1.95 or newer with the MSVC toolchain, Visual Studio C++ Build Tools and a Windows SDK. The desktop needs a Direct3D 12 or Vulkan driver. The build helper uses Cargo on your `PATH` unless you have a local Rust toolchain under `.tools`.

```powershell
git clone https://github.com/senacand/rekala-studio.git
Set-Location rekala-studio
.\studio.ps1 run --locked
```

This starts the editor. The [Cargo lockfile](Cargo.lock) pins the Rust dependencies. The checkout includes the UI assets and generated shaders. You can work on the timeline, canvas and renderer without building FFmpeg or installing Python.

| To use | Set up |
| --- | --- |
| Video and audio import, previews and export | Put a Windows FFmpeg and ffprobe pair on `PATH` for debug builds. See [media setup](tools/media/README.md#local-development). |
| MCP, FBX import and Scripted Objects | Prepare the local Python runtime below. |
| HLSL import and shader conversion | Add `-WithDxc` to the setup command and build the validator. Native WGSL looks work without this step. |
| A standalone Windows release | Follow [Windows packaging](#assemble-a-windows-build). The package includes the media tools and Python. |

### Prepare the Windows Python runtime

Start with a trusted Python 3.12 installation for the initial setup. The [setup script](tools/setup_dev.ps1) downloads the [pinned CPython and wheel archives](tools/runtime_inputs.json) into `.tools`, checks their SHA-256 hashes, creates `Runtime` and verifies the installed modules. It leaves any existing runtime in place. To rebuild it, move the old folder aside first.

```powershell
.\tools\setup_dev.ps1
```

Use `-Python 'C:\path\to\python.exe'` to select the bootstrap interpreter. You can also run `.\tools\setup_dev.ps1 -Offline` with the pinned downloads already in `.tools`. No packages are installed into your system Python.

To enable shader conversion, run these commands.

```powershell
.\tools\setup_dev.ps1 -WithDxc
.\studio.ps1 build --locked --features shader-tools --bin rekala-studio --example validate_shader
```

This adds the verified [Microsoft DirectX Shader Compiler](https://github.com/microsoft/DirectXShaderCompiler/releases/tag/v1.10.2611) under `.tools/dxc`. The editor also accepts an absolute `DXC` environment variable for development. The Windows packager uses the local compiler, libraries and notices.

When updating dependencies, check upstream digests and rerun graphics and packaged MCP tests. The current runtime omits Pillow’s optional [ImageMath module](https://github.com/advisories/GHSA-rr9w-vmjp-9cg9).

### Checks

Run `.\tools\check_architecture.ps1 -WithBridge` to check the component library, editing core, MCP adapter and desktop together. It also compares the Python tool contract with the Rust registry. For a smaller change, run individual checks as needed.

```powershell
.\studio.ps1 test --locked
.\studio.ps1 test --locked -p rekala-ui
.\studio.ps1 fmt --all '--' --check
.\studio.ps1 clippy --locked --all-targets --features shader-tools '--' '-Dwarnings'
```

See [Parity checks](docs/parity.md) for the GPU tests, desktop exercises, visual comparisons and MCP fixtures. [UI framework decision](docs/ui-decision.md) explains how the preview, text input and distribution constraints informed the choice of egui. [Creator SDK](sdk/unity/README.md) covers the optional exporter.

### Assemble a Windows build

Run these commands in the Windows checkout. First [prepare a media kit](tools/media/README.md) at `.tools/media-kit.zip`. You can build it from the scripts here without an older copy of Rekala Studio. Keep Cargo and Git on `PATH`. The optional Creator SDK archive is only needed if you want the importable Unity package.

```powershell
.\tools\setup_dev.ps1 -WithDxc
.\studio.ps1 build --locked --release --features shader-tools --bin rekala-studio --example validate_shader
.\Runtime\python.exe -I -B -X utf8 tools\bundle.py --name "My local build"
```

The result is `dist\My local build`. Use a new name on each run. `--media-kit PATH` selects an alternative verified kit or matching portable ZIP. `--unity-package PATH` adds a reviewed Unity archive after comparing its editor sources. The release includes the optional Unity exporter sources either way.

The packager includes the editor license and a Git source snapshot when the checkout is clean. Commit the source you intend to distribute and rebuild from that commit before creating an installer. Local changes are never silently added to the source ZIP. Keep generated output under `dist`, `work`, `target` or `.tools`. Verify the [packaged application](docs/parity.md#verify-the-distributed-folder) before distribution.

### Windows installer and ZIP

Use the clean folder you just staged. This build step checks the Windows product name and version, the file list and file hashes. It also adds the Inno Setup notice and copies the media tools’ source archive next to the two packages. Use an unused output folder. Both steps run locally.

```powershell
$compiler = Read-Host "Full path to the reviewed Inno Setup 7.1.1 x64 ISCC.exe"
.\Runtime\python.exe -I -B -X utf8 tools\windows_release.py --build "dist\My local build" --compiler $compiler --output dist\Windows-local
.\tools\verify_setup.ps1 -Release dist\Windows-local
```

The default install path is `%LOCALAPPDATA%\Programs\Rekala Studio`. Updates reuse the existing installation folder. The Start menu and desktop shortcuts use **Rekala Studio**.

Run the verification script only on a build you created here. It starts Setup in its extraction check, compares every file with the ZIP manifest and exits before installation. It does not test the installation wizard, shortcuts or uninstall process.

## Source map

| Area | Start here |
| --- | --- |
| [Controls, icons, type and color roles](docs/design-system.md) | `crates/rekala-ui/src`, `crates/rekala-ui/examples/gallery.rs` |
| Desktop screens, commands and selection | `src/desktop` |
| Shared document, edits and undo | `src/model.rs`, `src/editor.rs`, `src/project_io.rs` |
| Declarative Scene and project operations | `src/documents` |
| Local tool dispatch and transport | `src/mcp`, `src/link.rs`, `tools/bridge` |
| Geometry, text, materials and composition | `src/geometry.rs`, `src/render`, `src/material`, `src/surface` |
| Timeline, keys and retiming | `src/timeline.rs`, `src/keyframes.rs`, `src/retime.rs` |
| Playback, monitoring and cache | `src/desktop/preview.rs`, `src/desktop/sound`, `src/media.rs` |
| Audio mix and export | `src/audio.rs`, `src/export.rs`, `src/encode.rs` |
| Agent skill and example scene | `skills/rekala-studio`, `assets/examples` |

Keep project operations in the shared editing code so UI and MCP edits follow the same validation, time mapping and undo rules. Workspace state such as monitor volume, 3D inspection angles and library filters belongs outside the exported composition.

## License

Copyright © 2026 Sena Cahya. Rekala Studio’s own source is licensed under the [Mozilla Public License 2.0](LICENSE). See [licensing and third-party notices](NOTICE.md) for exceptions. The independent FFmpeg and ffprobe programs have their own [GPL terms and corresponding source](tools/media/README.md#distribution). Linux packages include their matching [media sources and build recipe](tools/linux/README.md#how-the-package-fits-together).
