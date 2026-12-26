# Windows builds and releases

Open [Build and release](https://github.com/senacand/rekala-studio/actions/workflows/windows.yml), choose **Run workflow** and select **master**. Choose a task and a version bump. Leave **Run ID** empty unless you are using a previous build.

| Task | Result |
| --- | --- |
| `build` | Download a tested installer, portable ZIP, FFmpeg source and checksums from the run summary. |
| `build-and-draft` | Build the same files and attach them to an unpublished GitHub release. |
| `draft-existing` | Attach the exact files from an earlier successful run. This skips compilation. |
| `verify` | Test a complete Windows build, including an optional version bump. Leaves the branch, releases and download list unchanged. |

**The default is a build at the current version.** A build artifact is visible to people who can download artifacts from the repository. Use `verify` if you want to check packaging without sharing an installer.

## Test a build before release

1. Choose `build`. If the current version has already shipped, select the next bump now.
2. Open the finished run. Download **Rekala-Studio-Windows-x64** and copy the numeric **run ID** from the summary. The ID is also the number after `/actions/runs/` in its URL.
3. Test the app on a Windows desktop with a supported GPU. Check playback, an export, the MCP connection and an upgrade from the previous version. See [desktop checks](parity.md#verify-the-distributed-folder).
4. Run the workflow again. Choose `draft-existing`, set **bump** to `none` and paste the **run ID**. Check the draft under [Releases](https://github.com/senacand/rekala-studio/releases). The draft targets the tested commit even if the branch has moved on.
5. Review the release notes, licenses, source and checksums. Publish the draft in GitHub when you are ready.

Build artifacts are kept for up to 30 days. If a run has expired, build again and test the new files. Re-running a build replaces its artifact. Use the checked run’s current download when comparing checksums.

## Website updates after publication

Publish the release on GitHub with a stable `vMAJOR.MINOR.PATCH` tag and mark it **Latest**. The website refreshes automatically. An ordinary build, saved draft or prerelease leaves the public links unchanged.

[Refresh website downloads](https://github.com/senacand/rekala-studio/actions/workflows/website.yml) hands the event to `master`. The first run starts the update. The second checks GitHub’s latest release and the public SHA-256 manifest, waiting briefly for new uploads. Only a verified change starts a separate job with the website deploy key. That job updates `site.json` on [rekala-web](https://github.com/senacand/rekala-web). The push triggers [the Pages build](https://github.com/senacand/rekala-web/actions/workflows/pages.yml), which checks the downloads again before deployment. Repeated notifications for the same version and manifest need no commit.

If the release is public but the website settings did not update, check the release assets and run **Refresh website downloads** on `master` with the tag field empty. This also works for releases from tags that predate the workflow. If the website commit landed and the Pages build failed, rerun the Pages build in `rekala-web`.

The `rekala-web-release` environment permits only the `master` branch. Its `REKALA_WEB_DEPLOY_KEY` secret holds a dedicated SSH private key. To rotate it, add the replacement public key to **rekala-web → Settings → Deploy keys** with write access. Replace the environment secret in this repository, verify the next website push and remove the former key. Keep personal credentials out of this workflow.

## Choose a version

The workflow reads the current version from [Cargo.toml](../Cargo.toml).

| Bump | Result |
| --- | --- |
| `none` | Keep the current version. |
| `patch` | Increase the patch number. |
| `minor` | Increase the minor number and reset the patch number to zero. |
| `major` | Increase the major number and reset both other numbers to zero. |

When you choose a bump, the builder prepares a local commit for the two Rust crates, lockfile, MCP bridge and Unity exporter. Version bumps leave the README and user manuals unchanged. It builds from that commit and embeds the matching source. After verification and artifact upload, a separate job reproduces the commit and compares its ID with the one tested. Only then can it push the bump to `master`. A `verify` run discards its candidate.

To check a version locally, run `python -I -B tools/release_version.py --preview patch` with Python 3.12. This only prints the version.

## What the build checks

- Ubuntu builds and caches the [pinned media kit](../tools/media/README.md). Windows checks both executable hashes and every file in the corresponding source archive.
- Windows builds the editor and shader validator with the locked Rust dependencies. It checks the MCP bridge against the Rust tool registry, verifies the compiler and Python dependencies, and prepares the packages.
- Setup extracts its payload in a temporary directory, checks the files against the portable ZIP and exercises runtime upgrade rollback. The workflow verifies source revisions and SHA-256 checksums. Automated checks do not replace testing the installed app on a GPU.
- The manual workflow uses GitHub’s built-in token. Only the final job can write repository contents. It never force-pushes, replaces an existing release or publishes a draft.

## Website downloads

The [website and documentation](https://senacand.github.io/rekala-web/) live in [senacand/rekala-web](https://github.com/senacand/rekala-web). Publish a stable GitHub Release in this repository when the tested build is ready. An Actions build or draft alone leaves the website unchanged.

Keep the versioned installer, portable ZIP, matching FFmpeg source ZIP and `SHA256SUMS.txt` from the same run together. The homepage and [installation page](https://senacand.github.io/rekala-web/docs/installation.html) read public release metadata on load. They update the links together when GitHub lists a newer stable release with all four assets. Visitors can download the installer without signing in.

After publishing, run [Check and publish the website](https://github.com/senacand/rekala-web/actions/workflows/pages.yml) on `master` to refresh the static links for visitors with JavaScript disabled or a rate-limited connection. The Pages build compares the public checksum file with GitHub’s SHA-256 digests before deployment. Check the [release contract](https://github.com/senacand/rekala-web/blob/master/src/release.js) before changing filenames.

## Troubleshooting

| Message or symptom | What to check |
| --- | --- |
| Master advanced while building | Start a fresh build on the latest commit. Check the version first if another bump completed. |
| Version or tag already exists | Review the existing tag or draft. Choose a new version for a new release. |
| Artifact missing | Use the run ID of a successful `build` run. A `verify` run has no installer artifact. |
| Push denied | Check branch protection and repository Actions permissions. For a protected branch, submit version changes through your normal review process and build the merged commit with `none`. |
| Media checksum mismatch | Check the [recipe](../tools/media/README.md) and the upstream files. Review any dependency changes before updating a pin. |
| Draft creation failed after the commit was pushed | Check the branch and Releases page before retrying. Use `none` if the bump is already present. A failed run cannot be promoted. |

See [local Windows packaging](../README.md#assemble-a-windows-build) for the equivalent developer commands.
