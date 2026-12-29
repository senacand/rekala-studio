# Windows and Linux builds and releases

Use [Build and release](https://github.com/senacand/rekala-studio/actions/workflows/windows.yml) on **master**. Each build produces the Windows and Linux packages from one commit. Choose **Run workflow**, select a task and choose a version bump. Only `draft-existing` needs a run ID.

| Task | What happens |
| --- | --- |
| `build` | Upload two downloadable artifacts to the run. If you chose a bump, push it after both builds pass. |
| `build-and-draft` | Build the same files and attach them to a single unpublished GitHub release. |
| `draft-existing` | Create a draft with the exact Windows and Linux files from a previous successful run. Skip compilation. |
| `verify` | Build and test both platforms, including any requested bump. Discard the candidate without uploading packages, pushing a bump or creating a release. |

The default is `build` at the current version. To ship a new patch in one run, choose **build-and-draft** and **patch**. Review the draft on [Releases](https://github.com/senacand/rekala-studio/releases) before publishing. Creating a release manually on GitHub bypasses the package builds.

## Release files

| Actions artifact | Files attached to the draft |
| --- | --- |
| `Rekala-Studio-Windows-x64` | Setup installer, portable ZIP, Windows FFmpeg source ZIP and `SHA256SUMS.txt` |
| `Rekala-Studio-Linux-x64` | AppImage, Flatpak, native Arch package for Arch Linux and Omarchy, and `SHA256SUMS-Linux.txt` |

A release draft also includes `stable.json`. The trusted draft job creates it after verifying both sets of files. Downloadable Actions artifacts stay unsigned and never include the update signing key.

The two `build.json` files are receipts for Actions. They stay out of the draft. Each Linux package includes its matching editor and media source archives. The [Linux instructions](../tools/linux/README.md) cover installation, system requirements and package testing.

## Test a build before release

1. Choose `build`. If the current version has already shipped, choose the next bump now.
2. Download both artifacts from the finished run. Copy its numeric ID from the URL after `/actions/runs/`.
3. Test the [Windows installation and upgrade](parity.md#verify-the-distributed-folder) and [Linux packages](../tools/linux/README.md#check-the-finished-packages) on systems with supported graphics drivers. Check playback, export, opening a project and MCP.
4. Choose `draft-existing`, set **bump** to `none` and enter that run ID. The draft targets the tested commit even if `master` has advanced.
5. Review the release notes, all nine assets, licenses and both checksum files. Publish the draft when ready.

Artifacts expire after 30 days. A rerun can replace the artifacts. If that happens, check the new downloads before promoting the run. Both artifacts must be present and agree on the version, source and run. An older Windows-only run cannot be promoted.

## Choose a version

The workflow reads the current version from [Cargo.toml](../Cargo.toml).

| Bump | Result |
| --- | --- |
| `none` | Keep the current version. |
| `patch` | Increase the patch number. |
| `minor` | Increase the minor number and reset the patch number to zero. |
| `major` | Increase the major number and reset both other numbers to zero. |

The planning job computes a local candidate using the run creation time. Each builder recreates that commit and checks its ID before compiling. A bump updates both Rust crates, the lockfile, MCP bridge and Unity exporter. It leaves the README and user manuals unchanged.

After both builds pass, the final job compares their receipts and checksums and verifies the candidate again. Only this job can push a bump to `master` or create a draft. It never force-pushes or replaces an existing release.

To preview a bump locally, use `python -I -B tools/release_version.py --preview patch` with Python 3.12.

## What the build checks

- Windows verifies its [pinned media kit](../tools/media/README.md), Python runtime, shader compiler, MCP contract, installer extraction and upgrade rollback. On a clean hosted Windows runner, two small versioned test applications exercise registration in a custom folder, upgrade, restart, rejection of stale or older updates and uninstallation. The test runs the same Inno Setup code as the real installer.
- Ubuntu builds the native Linux editor, AppImage and Flatpak. An isolated Arch container builds the generated `PKGBUILD` as an unprivileged user, installs it with pacman and checks the installed files.
- The Linux job installs the Flatpak in a temporary user profile and verifies the installed files with OSTree. It skips the desktop runtime download. All three packages are checked for matching source revisions, FFmpeg sources, build scripts, Python runtimes and MCP bridges.
- The AppImage runs on a virtual X11 display with software Vulkan. The test uses MCP to review frames, import audio, reject a stale edit, export a short MP4, save and reopen the project. Physical GPU performance and desktop integration still need testing on the target devices.

## Windows update signing

The `rekala-update-signing` GitHub environment accepts the `master` branch only. Its `REKALA_UPDATE_SIGNING_KEY` secret is an Ed25519 private key encoded as base64 PKCS#8 DER. The Windows and Linux build jobs have no access to it. The draft job checks both build receipts and package digests, then [creates the signed feed](../tools/ci/signed_update.py) before pushing a version bump. A signing error stops the release. The `verify` task signs a test message to check the key and never publishes a feed.

[The editor key](../assets/update-ed25519.pub) is the raw 32-byte public key in base64. The website pins the same key in `src/release.js`. For schema 1, sign the compact UTF-8 bytes of the `release` object in the [publisher's field order](../tools/ci/signed_update.py), without a trailing newline. The outer document contains that object and its base64 `signature`. The signature covers the stable channel, product, version, source revision, release notes URL and Windows file URLs, sizes and SHA-256 digests. It does not provide Windows Authenticode signing for Setup.exe.

Keep a recovery copy outside the repositories. A Windows DPAPI CurrentUser backup depends on the original Windows profile. Verify recovery against the pinned public key before moving machines. Restore the same key if the GitHub secret is lost. For a planned rotation, first ship a client and website that trust both keys, using the existing key to sign the transition. Replacing the key in GitHub alone will strand existing installs.

## Website updates after publication

Publish the release on GitHub with a stable `vMAJOR.MINOR.PATCH` tag and mark it **Latest**. The website refreshes automatically. An ordinary build, saved draft or prerelease leaves the public links unchanged.

[Refresh website downloads](https://github.com/senacand/rekala-studio/actions/workflows/website.yml) dispatches a trusted run on `master`. It [checks](../tools/ci/publish-update.cjs) the release signature, tag commit, current public asset digests and Windows checksums. A new version needs its own signed `stable.json` asset. Only a verified change starts the separate deploy-key job. It commits just `src/updates/v1/stable.json` to [rekala-web](https://github.com/senacand/rekala-web). [Pages](https://github.com/senacand/rekala-web/actions/workflows/pages.yml) verifies the signature and public checksums again before deploying the website and [stable feed](https://www.rekala.app/updates/v1/stable.json). Repeated notifications are safe. Stable versions are immutable.

If a published release is missing from the site, check that it is marked **Latest**, contains the signed asset and matches the package digests. Run **Refresh website downloads** on `master` with an empty tag. If the website commit landed but deployment failed, rerun Pages in `rekala-web`. Never edit the JSON by hand. The initial feed was signed from the existing public release before the first signed draft.

The `rekala-web-release` environment permits only the `master` branch. Its `REKALA_WEB_DEPLOY_KEY` secret holds a dedicated SSH private key. To rotate it, add the replacement public key to **rekala-web → Settings → Deploy keys** with write access. Replace the environment secret in this repository, verify the next website push and remove the former key. Keep personal credentials out of this workflow.

The editor and web pages fetch the feed directly from the Rekala website. Only the release workflow needs the GitHub API. The site build validates `SHA256SUMS.txt`. Keep that manifest specific to Windows. Linux packages have their own manifest and are available from the same GitHub Release.

## Troubleshooting

| Message or symptom | What to check |
| --- | --- |
| Master advanced while building | Start a fresh build on the latest commit. Check the version first if another bump completed. |
| Version or tag already exists | Review the existing tag or draft. Choose a new version for a new release. |
| Artifact missing | Use the run ID of a successful `build` run. Both artifacts must be available. For a Windows-only run or an expired artifact, build again. |
| Push denied | Check branch protection and repository Actions permissions. For a protected branch, submit version changes through your normal review process and build the merged commit with `none`. |
| Media checksum mismatch | Check the [recipe](../tools/media/README.md) and the upstream files. Review any dependency changes before updating a pin. |
| Draft creation failed after the commit was pushed | Check the branch and Releases page before retrying. Use `none` if the bump is already present. A failed run cannot be promoted. |

See [local Windows packaging](../README.md#assemble-a-windows-build) and [local Linux packaging](../tools/linux/README.md) for the equivalent developer commands.
