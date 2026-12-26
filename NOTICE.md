# Rekala Studio licensing

Copyright © 2026 Sena Cahya

Rekala Studio is distributed under the [Mozilla Public License, version 2.0](LICENSE).
The following notice applies to the original Rekala Studio source in this repository,
including its Rust crates, UI, shaders, editing tools, SDK, agent integration,
examples and build scripts, except where a file or the list below specifies other terms.

> This Source Code Form is subject to the terms of the Mozilla Public
> License, v. 2.0. If a copy of the MPL was not distributed with this
> file, You can obtain one at https://mozilla.org/MPL/2.0/.

When distributing a build, tell recipients where they can obtain the covered
source for that build, including your changes. The Windows packager includes
the license and a source archive alongside the application. Keep these files
together and preserve upstream notices.

The editor license applies to the software. You retain the rights you hold
in your own projects and rendered videos. Check the terms of any third-party
media you include.

## Other licenses

| Files or component | Terms |
| --- | --- |
| [egui-wgpu](vendor/egui-wgpu) | The vendored renderer and its local changes use the included [MIT license](vendor/egui-wgpu/LICENSE-MIT). |
| [lilToon shader port](src/render/toon.wgsl) | [MIT](licenses/lilToon.txt), with the original attribution. |
| [Plus Jakarta Sans](assets/PlusJakartaSans-OFL.txt) | SIL Open Font License 1.1. |
| [FFmpeg toolchain](tools/media/ffmpeg) | The independent media build scripts are [GPL-3.0-or-later](tools/media/ffmpeg/COPYING.GPLv3). The included notices, reference files and upstream source archives retain their respective licenses. The Windows distribution supplies FFmpeg and ffprobe with their corresponding source and notices. |
| Other dependencies | The Rust packages in `Cargo.lock`, Python runtime, Python packages, DXC and installer components retain their own terms. Bundles include the relevant license files under `ThirdParty` and `Runtime`. See the [ufbx notice](licenses/ufbx-LICENSE.txt). |

The MPL does not grant trademark rights in the Rekala Studio name or logo.
