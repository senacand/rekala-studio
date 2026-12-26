# Rekala Studio 0.10.0 release review

These checks cover the Windows x64 application, local agent tools and packaging as of 27 December 2026. Use the [build notes](build-0.10.0.md) for the tested features and the [delivery checklist](../.agents/verification.md#delivering-a-build) for the next build.

## What changed

| Area | Protection and remaining assumptions |
| --- | --- |
| Local MCP | The [application](../src/link/mailbox.rs) and [bridge](../tools/bridge/rekala_mcp.py) keep commands in the local account profile. Sharing a project folder no longer shares its live command directory. Use matching versions and reconnect existing clients. Other processes running under the same Windows account remain trusted. |
| Read versus write | [Read operations](../src/mcp/operations.rs) return editable documents inline. `export_document` explicitly writes the requested files under **Scene Edits** and requires the current context and revision. Treat those files as project content when sharing. |
| Project code | [Approval](../src/extensions.rs) is bound to reviewed Python source and the open session. A script that is allowed runs with the user's permissions. Keep untrusted scripts disabled. An approved script may depend on other local files. GPU material declarations go through shader validation. |
| Media and GPU | [Media tools](../src/media/tools.rs) use local inputs and selected formats. Child processes have cancellation and [bounded I/O](../src/media/process.rs). The Windows [GPU compiler](../src/gpu/compiler.rs) resolves the bundled DXC from the application folder. Review native libraries and media inputs separately when updating them. |
| Bundled runtime | [Pinned inputs](../tools/runtime_inputs.json) include Python 3.12.16. The runtime omits Pillow's optional `ImageMath` module because of [the upstream advisory](https://github.com/advisories/GHSA-rr9w-vmjp-9cg9). Custom scripts importing it need a different implementation. Reassess when a fixed version is available. |
| In-place upgrade | [Setup](../tools/setup/RuntimeUpgrade.iss) checks each [retired file](../tools/setup/RetiredPython.txt) against a known hash and the previous installation’s manifest. It stages matching files for rollback. Unknown files stop the upgrade. The installer preserves changed backups. |

## Dependencies

The locked Rust packages were compared against the [RustSec advisory database](https://rustsec.org/). No matching versioned vulnerability surfaced in that comparison. Maintenance notices remain. On Windows, `fontdb` still pulls in [ttf-parser](https://rustsec.org/advisories/RUSTSEC-2026-0192.html) to discover installed fonts. Project outline fonts use [the bounded renderer path](../src/render/typography/faces.rs) with Skrifa and HarfRust. Other maintenance notices in the lockfile concern `zvariant`, `zvariant_derive` and `zbus_names` on other targets. Recheck when changing the target platform or lockfile.

## Before public distribution

1. Recheck current advisories for the actual shipped dependency versions. Review the runtime manifest and corresponding FFmpeg sources, build scripts and notices. A lockfile check alone cannot cover vendored source or every native binary.
2. Rebuild and [verify the archives and installer](../README.md#build-from-this-checkout) from a controlled environment. The local setup and app are unsigned. Use the publisher's trusted signing workflow for release. Verify signatures and regenerate hashes for the signed artifacts. See [Microsoft's Windows app signing guidance](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation).
3. Exercise install, upgrade and uninstall on an isolated Windows test account or VM. Check standard-user startup, project recovery, the packaged MCP client and export without a developer PATH. Verify that removing the app leaves project folders intact.
4. Repeat the [release tests](parity.md#verify-the-distributed-folder) on the exact build offered to users. Keep its `SHA256SUMS.txt` manifest with the results.

Installer r16 passed extraction verification for all 1,982 files. A separate test ran the same upgrade code against a copy of release r4. Cancellation and a locked file restored all original contents. Modified files, a modified manifest and an unknown bytecode file stopped the upgrade. A successful run removed only the three known modules. The new payload passed the Python runtime checks on this copy. A second run left every file unchanged.

The checks used local source review, dependency metadata, controlled fixtures, two graphics backends on one GPU, packaged workflows and installer extraction. Full installation lifecycle, hostile-input testing in an isolated machine, other GPU vendors and public signing remain outside these results.
