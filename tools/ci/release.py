# SPDX-License-Identifier: MPL-2.0
"""Prepare a versioned checkout and promote matching Windows and Linux artifacts."""
from __future__ import annotations

import argparse
from datetime import datetime
import hashlib
import io
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
from media_kit import SOURCE as MEDIA_SOURCE
import release_version
from ci.signed_update import sign_feed

WORKFLOW = ".github/workflows/windows.yml"
WINDOWS = ROOT / "dist/Windows"
LINUX = ROOT / "dist/Linux"
ARTIFACTS = ("Rekala-Studio-Windows-x64", "Rekala-Studio-Linux-x64")
RECEIPT = "build.json"
SUMS = "SHA256SUMS.txt"
LINUX_SUMS = "SHA256SUMS-Linux.txt"
BRANCH = "master"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def command(*args, cwd=ROOT, env=None):
    return subprocess.check_output(args, cwd=cwd, env=env, text=True, encoding="utf-8").strip()


def git(*args, cwd=ROOT, env=None):
    return command("git", *args, cwd=cwd, env=env)


def record(key, value):
    if "GITHUB_OUTPUT" in os.environ:
        with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as output:
            print(f"{key}={value}", file=output)
    print(f"{key}={value}")


def plan_run(task, bump, previous, repo, run_id, sha):
    require(task in ("build", "build-and-draft", "draft-existing", "verify"), "Unknown build mode")
    require(bump in release_version.BUMPS, "Unknown bump")
    if task != "draft-existing":
        require(not previous, "Clear the previous run ID when building a new version.")
        return run_id, sha
    require(bump == "none", "A tested build already has a version. Choose bump = none.")
    require(re.fullmatch(r"[1-9][0-9]{0,19}", previous), "Enter the previous build's numeric run ID.")
    data = json.loads(command("gh", "api", f"repos/{repo}/actions/runs/{previous}"))
    require(data["path"] == WORKFLOW and data["head_repository"]["full_name"] == repo
            and data["event"] == "workflow_dispatch" and data["head_branch"] == BRANCH
            and data["conclusion"] == "success" and data["status"] == "completed",
            "Only a successful build from this repository's master branch can be promoted.")
    require(re.fullmatch("[0-9a-f]{40}", data["head_sha"]), "Invalid source revision.")
    return previous, data["head_sha"]


def check_artifacts(repo, run):
    names = command("gh", "api", "--paginate", f"repos/{repo}/actions/runs/{run}/artifacts?per_page=100",
                    "--jq", ".artifacts[] | select(.expired == false) | .name").splitlines()
    require(all(names.count(name) == 1 for name in ARTIFACTS),
            "Choose a build run that still has both Windows and Linux artifacts. "
            "For expired or Windows-only runs, start a new build.")


def prepare(root, base, bump, epoch):
    """Make the same commit in the read-only builder and the isolated publishing job."""
    require(git("rev-parse", "HEAD", cwd=root) == base and not git("status", "--porcelain", cwd=root),
            "Build from a clean checkout at the requested revision.")
    require(type(epoch) is int and 0 < epoch < 2**32, "Invalid build time.")
    version, changes = release_version.plan(root, bump)
    if changes:
        for name, data in changes.items():
            (root / name).write_bytes(data)
        git("add", "--", *changes, cwd=root)
        # A replay must produce the exact tested SHA, including the timestamp.
        author = tomllib.loads((root / "Cargo.toml").read_text("utf-8"))["package"]["authors"][0]
        name, email = author.removesuffix(">").rsplit(" <", 1)
        identity = {f"GIT_{role}_{key}": value
                    for role in ("AUTHOR", "COMMITTER")
                    for key, value in (("NAME", name), ("EMAIL", email), ("DATE", f"@{epoch} +0000"))}
        git("commit", "--no-gpg-sign", "-q", "-m", f"Bump Rekala Studio to {version}",
            cwd=root, env={**os.environ, **identity})
    return {"base": base, "revision": git("rev-parse", "HEAD", cwd=root),
            "version": version, "bump": bump, "epoch": epoch}


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def checksum_lines(folder, names):
    return [f"{digest(folder / name)}  {name}" for name in sorted(names)]


def check_files(folder, names, manifest):
    """The write job only inspects fixed names and data, never executes a download."""
    require({file.name for file in folder.iterdir()} == names | {manifest, RECEIPT},
            f"Unexpected or missing release files in {folder.name}.")
    require(all(file.is_file() and not file.is_symlink() and file.stat().st_size > 0
                for file in folder.iterdir()), "Expected non-empty regular files in the artifact.")
    sums = (folder / manifest).read_text("utf-8").splitlines()
    require(sorted(sums) == sorted(checksum_lines(folder, names)),
            "A release file differs from its build checksum.")
    return [str(folder / name) for name in sorted(names | {manifest})]


def verify_snapshot(editor, receipt):
    require(editor.comment.decode("ascii") == receipt["revision"],
            "The editor source snapshot belongs to another revision.")
    manifest = editor.getinfo("rekala-studio/Cargo.toml")
    require(manifest.file_size <= 1024**2, "Unexpected Cargo manifest size.")
    source = tomllib.loads(editor.read(manifest).decode())
    require(source["package"]["version"] == receipt["version"], "Source version does not match the build.")


def linux_packages(version):
    release_version.components(version)
    stem = f"Rekala-Studio-{version}-x86_64"
    return {f"{stem}.AppImage", f"{stem}.flatpak", f"rekala-studio-bin-{version}-1-x86_64.pkg.tar.zst"}


def verify_linux(folder, receipt):
    return check_files(folder, linux_packages(receipt["version"]), LINUX_SUMS)


def verify_assets(folder, receipt):
    """Treat the downloaded artifact as data. Do not extract or execute its contents."""
    version = receipt["version"]
    release_version.components(version)
    stem = f"Rekala-Studio-{version}-Windows-x64"
    preview = f"{stem}-Portable.zip"
    names = {f"{stem}-Setup.exe", preview, Path(MEDIA_SOURCE).name}
    assets = check_files(folder, names, SUMS)
    with zipfile.ZipFile(folder / preview) as package:
        src = package.getinfo("Rekala Studio/Source/Rekala-Studio-Source.zip")
        require(src.file_size <= 64 * 1024**2, "Unexpected editor source archive size.")
        with zipfile.ZipFile(io.BytesIO(package.read(src))) as editor:
            verify_snapshot(editor, receipt)
        with package.open(f"Rekala Studio/{MEDIA_SOURCE}") as media:
            require(hashlib.file_digest(media, "sha256").hexdigest() == digest(folder / Path(MEDIA_SOURCE).name),
                    "The standalone FFmpeg source differs from the bundled copy.")
    return assets


def check_draft(repo, tag):
    tags = git("ls-remote", "--tags", "origin", f"refs/tags/{tag}")
    releases = command("gh", "api", "--paginate", f"repos/{repo}/releases?per_page=100",
                       "--jq", ".[].tag_name")
    require(not tags and tag not in releases.splitlines(),
            f"{tag} already has a tag, draft or published release. Choose a new version.")


def read_receipt(folder):
    path = folder / RECEIPT
    require(path.is_file() and not path.is_symlink() and path.stat().st_size <= 4096,
            f"Missing or invalid build receipt in {folder.name}.")
    return json.loads(path.read_text("utf-8"))


def finalize(windows, linux, task, base, bump, repo, build_id, signing_key=""):
    receipt = read_receipt(windows)
    require(read_receipt(linux) == receipt, "Windows and Linux were built from different candidates.")
    require(receipt["base"] == base and receipt["run"] == build_id,
            "The downloaded artifact belongs to a different run.")
    version, sha = receipt["version"], receipt["revision"]
    require(re.fullmatch("[0-9a-f]{40}", sha), "Invalid build revision.")
    assets = verify_assets(windows, receipt) + verify_linux(linux, receipt)
    tag = f"v{version}"
    draft = task in ("draft-existing", "build-and-draft")
    if task == "draft-existing":
        # The previous run already pushed any bump. A newer master is fine.
        git("merge-base", "--is-ancestor", sha, f"origin/{BRANCH}")
        if sha != base:
            require(git("show", "-s", "--format=%P", sha) == base,
                    "Expected the single bump commit following the build's starting point.")
        source = tomllib.loads(git("show", f"{sha}:Cargo.toml"))
        require(source["package"]["version"] == version, "Version mismatch in the tested commit.")
    else:
        expected = prepare(ROOT, base, bump, receipt["epoch"])
        require(receipt == {**expected, "run": build_id}, "Recreated commit differs from the tested commit.")
    if draft:
        check_draft(repo, tag)
        assets.append(sign_feed(windows, receipt, Path(MEDIA_SOURCE).name, signing_key))
    if task != "draft-existing" and sha != base:
        tip = git("ls-remote", "--heads", "origin", f"refs/heads/{BRANCH}").split()
        require(tip and tip[0] in (base, sha), "Master advanced while building. Start a new build.")
        if tip[0] == base:
            git("push", "origin", f"HEAD:refs/heads/{BRANCH}")
        record("bumped", version)
    if draft:
        notes = (
            f"[Source for this build]({os.environ['GITHUB_SERVER_URL']}/{repo}/tree/{sha})\n\n"
            "**Windows x64** — Run the Setup.exe installer or extract the Portable.zip archive.\n\n"
            "**Linux x86-64** — Choose one package.\n\n"
            f"- AppImage — Run `chmod +x Rekala-Studio-{version}-x86_64.AppImage` and open the file.\n"
            f"- Flatpak — Run `flatpak install --user --bundle Rekala-Studio-{version}-x86_64.flatpak`.\n"
            f"- Arch Linux and Omarchy — Run `sudo pacman -U ./rekala-studio-bin-{version}-1-x86_64.pkg.tar.zst`.\n\n"
            "All packages include Python, FFmpeg, ffprobe and their accompanying notices. "
            "Each Linux package includes its matching FFmpeg sources and build scripts. "
            "The standalone FFmpeg source ZIP is for Windows.\n\n"
            "Verify Windows downloads with SHA256SUMS.txt and Linux downloads with SHA256SUMS-Linux.txt. "
            "Rekala Studio uses the signed stable.json file to check for Windows updates."
        )
        draft_url = command("gh", "release", "create", tag, "--repo", repo,
                            "--draft", "--target", sha, "--title", f"Rekala Studio {version}",
                            "--notes", notes, *assets)
        print(f"Draft ready for review: {draft_url}")
        record("draft_url", draft_url)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("step", choices=["plan", "prepare", "verify", "verify-linux", "finish"])
    args = parser.parse_args()
    # No checkout helper or GitHub CLI process should inherit the signing key.
    signing_key = os.environ.pop("REKALA_UPDATE_SIGNING_KEY", "")
    env = os.environ
    require(env["GITHUB_REF"] == f"refs/heads/{BRANCH}", "Run this workflow from master.")
    if args.step == "plan":
        run, base = plan_run(env["TASK"], env["BUMP"], env.get("PREVIOUS", "").strip(),
                             env["GITHUB_REPOSITORY"], env["GITHUB_RUN_ID"], env["GITHUB_SHA"])
        record("build_id", run)
        record("base", base)
        if env["TASK"] == "draft-existing":
            check_artifacts(env["GITHUB_REPOSITORY"], run)
        else:
            # Share an immutable timestamp, including across retries of a single job.
            created = command("gh", "api", f"repos/{env['GITHUB_REPOSITORY']}/actions/runs/{run}",
                              "--jq", ".created_at")
            epoch = int(datetime.fromisoformat(created).timestamp())
            candidate = prepare(ROOT, base, env["BUMP"], epoch)
            record("epoch", epoch)
            record("revision", candidate["revision"])
    elif args.step == "prepare":
        receipt = prepare(ROOT, env["GITHUB_SHA"], env["BUMP"], int(env["BUILD_EPOCH"]))
        require(receipt["revision"] == env["CANDIDATE_SHA"], "Build commit differs from the plan.")
        receipt["run"] = env["GITHUB_RUN_ID"]
        work = ROOT / "work"
        work.mkdir(exist_ok=True)
        (work / RECEIPT).write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
        record("version", receipt["version"])
        record("revision", receipt["revision"])
    elif args.step in ("verify", "verify-linux"):
        receipt = read_receipt(ROOT / "work")
        require(not git("status", "--porcelain") and git("rev-parse", "HEAD") == receipt["revision"],
                "The source checkout changed during the build.")
        folder = LINUX if args.step == "verify-linux" else WINDOWS
        (folder / RECEIPT).write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
        if folder == LINUX:
            lines = checksum_lines(folder, linux_packages(receipt["version"]))
            (folder / LINUX_SUMS).write_text("\n".join(lines) + "\n", encoding="ascii")
            verify_linux(folder, receipt)
        else:
            verify_assets(folder, receipt)
        print("Verified release files, source revision and matching media source.")
    elif args.step == "finish":
        require(env["TASK"] in ("build", "build-and-draft", "draft-existing"), "Verification never writes.")
        finalize(WINDOWS, LINUX, env["TASK"], env["BASE_SHA"], env["BUMP"],
                 env["GITHUB_REPOSITORY"], env["BUILD_ID"], signing_key)


if __name__ == "__main__":
    main()
