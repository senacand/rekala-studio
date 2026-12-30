# SPDX-License-Identifier: MPL-2.0
"""Package a checked Windows folder without installing or registering the application."""
from __future__ import annotations

import argparse
import hashlib
import os
from pathlib import Path, PurePosixPath
import re
import shutil
import stat
import struct
import subprocess
import tempfile
import sys
import zipfile

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import release_version

SETUP = ROOT / "tools/setup"
ISCC = "e0f9f1dc32032650c6629f6dee41eb6d20ba140e4e3c07c25d8a24f9ba781644"
NOTICE = "2e5346868c2a18434489824e11d65c3031620f792fefc415d05f19cd441abf5c"
MANIFEST = "SHA256SUMS.txt"


def require(test, error):
    if not test:
        raise ValueError(error)


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def regular(path):
    require(not path.lstat().st_file_attributes & stat.FILE_ATTRIBUTE_REPARSE_POINT,
            f"Cannot include a link or junction: {path}")
    return path


def read_build(source):
    result = {}
    listing = regular(source / MANIFEST)
    for line in listing.read_text("utf-8").splitlines():
        expected, name = line.split("  ", 1)
        path = PurePosixPath(name)
        require(name == path.as_posix() and name and not path.is_absolute()
                and not {"..", "."}.intersection(path.parts) and not re.search(r'[:\\\x00-\x1f]', name),
                "Invalid manifest path")
        require(re.fullmatch("[0-9a-f]{64}", expected) and name not in result, "Bad manifest row")
        result[name] = expected
    require(len(result) == len({name.casefold() for name in result}), "Duplicate Windows filename")
    actual = {item.relative_to(source).as_posix() for item in source.rglob("*") if regular(item).is_file()}
    require(actual == set(result) | {MANIFEST}, "Build folder changed. Stage a new clean build first.")
    require({"LICENSE", "NOTICE.md", "Source/Read me.txt", "Rekala Studio.exe", "Examples/Daybreak.rekalascene", "Runtime/python.exe", "ffmpeg.exe", "ffprobe.exe",
             "Skills/rekala-studio/SKILL.md", "Runtime/Tools/bridge/rekala_mcp.py"}.issubset(actual),
            "Incomplete application")
    require("Source/Rekala-Studio-Source.zip" in actual,
            "Build the installer from a clean Git checkout with a source snapshot. See README.md.")
    return result


def check_retirements(entries):
    """Only explicit, reviewed leaf names can participate in an upgrade."""
    policy = regular(SETUP / "RetiredPython.txt")
    names = set()
    shipped = {name.casefold() for name in entries}
    for row in policy.read_text("ascii").splitlines():
        require(re.fullmatch(r"([0-9a-f]{64}|-)  PIL/[A-Za-z_][A-Za-z0-9_.-]*\.(?:py|pyc|pyi|pyd)", row),
                f"Bad runtime retirement rule: {row}")
        name = row.split("  ", 1)[1].casefold()
        require(name not in names, f"Duplicate runtime retirement rule: {name}")
        require("runtime/lib/site-packages/" + name not in shipped,
                f"Cannot both ship and retire {name}")
        names.add(name)
    require(names, "Missing runtime retirement rules")
    return digest(policy)


def snapshot(source, dest, compiler):
    entries = read_build(source)
    for name, expected in entries.items():
        dst = dest / name
        dst.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source / name, dst)
        require(digest(dst) == expected, f"Rebuild the package. Input changed: {name}")
    notice = "ThirdParty/Inno-Setup.txt"
    shutil.copyfile(compiler.with_name("license.txt"), dest / notice)
    require(digest(dest / notice) == NOTICE, "Unexpected Inno Setup notice")
    entries[notice] = NOTICE
    index = dest / MANIFEST
    index.write_text("".join(f"{entries[name]}  {name}\n" for name in sorted(entries)),
                     encoding="utf-8", newline="\n")
    entries[MANIFEST] = digest(index)
    return entries


def art(folder):
    folder.mkdir()
    png = (ROOT / "assets/icon.png").read_bytes()
    require(png.startswith(b"\x89PNG\r\n\x1a\n") and struct.unpack(">II", png[16:24]) == (256, 256),
            "Expected the 256 px app icon")
    (folder / "Rekala-Studio.ico").write_bytes(struct.pack("<HHHBBBBHHII", 0, 1, 1, 0, 0, 0, 0,
                                                       1, 32, len(png), 22) + png)
    shell = Path(os.environ["SystemRoot"]) / "System32/WindowsPowerShell/v1.0/powershell.exe"
    subprocess.run([shell, "-NoProfile", "-NonInteractive", "-NoLogo", "-File", SETUP / "WizardArt.ps1",
                    "-Destination", folder], check=True, timeout=60)


def portable(home, output, entries):
    with zipfile.ZipFile(output, mode="x", compression=zipfile.ZIP_DEFLATED, compresslevel=6) as archive:
        for name in sorted(entries):
            archive.write(home / name, "Rekala Studio/" + name)
    with zipfile.ZipFile(output) as archive:
        require(len(archive.namelist()) == len(entries), "Unexpected number of ZIP members")
        for name, expected in entries.items():
            with archive.open("Rekala Studio/" + name) as member:
                require(hashlib.file_digest(member, "sha256").hexdigest() == expected, name)


def create(source, compiler, destination, version):
    require(version == release_version.current(), "Packaging version differs from Cargo.toml")
    require(compiler.name.casefold() == "iscc.exe" and digest(compiler) == ISCC and
            subprocess.check_output([compiler, "--version"], text=True).strip() == "7.1.1",
            "Expected the reviewed Inno Setup 7.1.1 x64 compiler")
    require(not destination.exists() and not destination.is_relative_to(source),
            "Choose an unused output folder outside the application")
    prefix = f"Rekala-Studio-{version}-Windows-x64"
    destination.parent.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory(dir=destination.parent, prefix="release-") as tmp:
        work = Path(tmp)
        home = work / "payload"
        result = work / "output"
        result.mkdir()
        data = snapshot(source, home, compiler)
        policy = check_retirements(data)
        art(work / "wizard")
        studio = home / "Rekala Studio.exe"
        # Validate the actual executable that was copied, without launching it.
        shell = Path(os.environ["SystemRoot"]) / "System32/WindowsPowerShell/v1.0/powershell.exe"
        values = subprocess.check_output([shell, "-NoProfile", "-NonInteractive", "-Command",
            "$v=(Get-Item -LiteralPath $env:MVS_CHECK_STUDIO).VersionInfo; $v.ProductName; $v.ProductVersion"],
            env={**os.environ, "MVS_CHECK_STUDIO": str(studio)}, text=True)
        require(values.splitlines() == ["Rekala Studio", version], "Wrong product or version in the payload")
        subprocess.run([compiler, "--quiet", f"--define=StudioVersion={version}", f"--define=Payload={home}",
                        f"--define=WizardAssets={work / 'wizard'}", f"--define=ManifestDigest={data[MANIFEST]}",
                        f"--define=RetiredDigest={policy}", f"--output-dir={result}", SETUP / "RekalaStudio.iss"], check=True, timeout=720)
        setup = result / (prefix + "-Setup.exe")
        require(setup.stat().st_size > 1_000_000, "Incomplete setup executable")
        portable(home, result / (prefix + "-Portable.zip"), data)
        ffmpeg, = (home / "ThirdParty/FFmpeg").glob("*-Source.zip")
        shutil.copyfile(ffmpeg, result / ffmpeg.name)
        (result / MANIFEST).write_text("".join(f"{digest(p)}  {p.name}\n" for p in sorted(result.iterdir())),
                                       encoding="utf-8", newline="\n")
        result.rename(destination)
        print(f"Staged {len(data)} verified files, manifest {data[MANIFEST]}")
        print(destination)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--build", required=True, type=Path)
    parser.add_argument("--compiler", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    version, _ = release_version.plan(ROOT, "none")
    create(args.build.resolve(strict=True), args.compiler.resolve(strict=True), args.output.resolve(), version)
