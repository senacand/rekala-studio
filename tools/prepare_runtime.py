# SPDX-License-Identifier: MPL-2.0
"""Build the private Windows interpreter offline from four verified archives.

Run from a trusted Python 3.12 installation. Use --verify with the staged
interpreter. The editor never installs packages into a user's Python.
"""
import argparse
import csv
import hashlib
import io
import json
from pathlib import Path, PurePosixPath, PureWindowsPath
import sys
import tarfile
import zipfile

INPUTS = Path(__file__).with_name("runtime_inputs.json")
SEARCH = ("DLLs", "Lib", r"Lib\site-packages", ".")
BASE_FILES = {
    "python.exe", "python3.dll", "python312.dll", "LICENSE.txt",
    "vcruntime140.dll", "vcruntime140_1.dll",
}
WHEELS = {
    "pillow": ("PIL",),
    "numpy": ("numpy", "numpy.libs"),
    "ufbx": ("ufbx",),
}
# The editor and the script examples do not use this optional component.
# Revisit when a fixed wheel is available. GHSA-rr9w-vmjp-9cg9
# Each line is a previous release's SHA-256 plus a relative path. A dash
# denotes a file we never shipped and therefore cannot safely retire.
OMIT = frozenset(line.split("  ", 1)[1] for line in
                 (INPUTS.parent / "setup/RetiredPython.txt").read_text("ascii").splitlines())


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def checked(inputs, row):
    path = inputs / row["file"]
    require(path.is_file() and not path.is_symlink(), f"Missing offline build input {path}")
    with path.open("rb") as stream:
        data = stream.read(64 * 1024 * 1024 + 1)
    require(hashlib.sha256(data).hexdigest() == row["sha256"], f"Check the download for {path}")
    return io.BytesIO(data)


def write(root, name, data):
    item = PurePosixPath(name)
    require(name == item.as_posix() and not item.is_absolute() and ".." not in item.parts
            and not any(c in name for c in ":\\\0") and not PureWindowsPath(name).is_reserved(),
            f"Invalid runtime path {name!r}")
    dest = root / item
    dest.parent.mkdir(parents=True, exist_ok=True)
    with dest.open("xb") as stream:
        stream.write(data)


def core_member(name):
    if name in BASE_FILES:
        return True
    path = PurePosixPath(name)
    if path.parent.as_posix() == "DLLs":
        return (path.suffix in {".pyd", ".dll"}
                and not path.name.startswith(("_test", "_ctypes_test", "tk86", "tcl86", "_tkinter")))
    excluded = {"test", "tests", "venv", "ensurepip", "site-packages", "idlelib", "turtledemo", "tkinter"}
    return name.startswith("Lib/") and path.suffix == ".py" and not excluded.intersection(path.parts)


def stage_core(target, archive):
    with tarfile.open(fileobj=archive, mode="r:gz") as base:
        for item in base:
            if not item.name.startswith("python/") or item.isdir():
                continue
            name = item.name.removeprefix("python/")
            if core_member(name):
                require(item.isreg(), f"Expected a plain runtime file {name}")
                write(target, name, base.extractfile(item).read())
    require(all((target / name).is_file() for name in BASE_FILES), "Incomplete CPython distribution")
    write(target, "python312._pth", "".join(s + "\r\n" for s in SEARCH).encode("ascii"))


def stage_wheel(site, archive, project, version, *, libraries=()):
    metadata = f"{project}-{version}.dist-info"
    record = metadata + "/RECORD"
    with zipfile.ZipFile(archive) as wheel:
        installed = set()
        for entry in wheel.infolist():
            path = PurePosixPath(entry.filename)
            if entry.is_dir() or entry.filename == record:
                continue
            require(path.parts[0] in (*WHEELS[project], *libraries, metadata), f"Review new wheel path {path}")
            require(path.suffix not in {".pth", ".bat", ".exe", ".cmd", ".ps1", ".pyc"}
                    and path.name not in {"sitecustomize.py", "usercustomize.py"},
                    f"Unexpected Python startup or installer file {path}")
            if (entry.filename in OMIT or entry.filename.startswith("PIL/_imagingmath.")
                    or {"tests", "test"}.intersection(path.parts)):
                continue
            write(site, entry.filename, wheel.read(entry))
            installed.add(entry.filename)
        # Keep upstream hashes for the files actually present in this subset.
        original = csv.reader(io.StringIO(wheel.read(record).decode("utf-8")))
        subset = io.StringIO()
        out = csv.writer(subset)
        for row in original:
            if row[0] in installed:
                out.writerow(row)
                installed.remove(row[0])
        require(not installed, f"Missing RECORD entries in {project}")
        out.writerow([record, "", ""])
        write(site, record, subset.getvalue().encode("utf-8"))


def prepare(inputs, target):
    pins = json.loads(INPUTS.read_text(encoding="utf-8"))
    target.mkdir(parents=True, exist_ok=False)
    stage_core(target, checked(inputs, pins["cpython"]))
    for name in WHEELS:
        item = pins[name]
        stage_wheel(target / "Lib/site-packages", checked(inputs, item), name, item["version"])


def verify(target):
    target = target.resolve(strict=True)
    pins = json.loads(INPUTS.read_text(encoding="utf-8"))
    windows = sys.platform == "win32"
    executable = "python.exe" if windows else "bin/python3"
    search = SEARCH if windows else ("lib/python3.12", "lib/python3.12/lib-dynload", "lib/python3.12/site-packages")
    require(Path(sys.executable).resolve() == target / executable, "Use the packaged interpreter")
    require(sys.flags.isolated and sys.flags.no_site and sys.flags.ignore_environment and sys.flags.safe_path,
            "The interpreter must ignore user settings")
    require([Path(p).resolve() for p in sys.path] == [target / p for p in search], "Unexpected Python path")
    require(sys.version.split()[0] == pins["cpython"]["version"], "Check the Python security patch")
    from importlib import metadata, util
    import ctypes, sqlite3, ssl, zlib, numpy, ufbx
    from PIL import Image, ImageFont, features
    for module in (ctypes, sqlite3, ssl, zlib, numpy, ufbx, Image, ImageFont):
        require(module.__spec__.origin == "built-in" or Path(module.__file__).resolve().is_relative_to(target),
                f"External module {module.__name__}")
    for project in WHEELS:
        require(metadata.version(project) == pins[project]["version"], f"Wrong {project} version")
    require(all(util.find_spec(m) is None for m in ("PIL.ImageMath", "PIL._imagingmath", "pip")),
            "Review optional runtime components")
    require(features.check("jpg") and features.check("webp") and callable(ufbx.load_file), "Check media modules")
    require(numpy.allclose(numpy.linalg.solve(numpy.eye(2), [2, 3]), [2, 3]), "Check NumPy libraries")
    print("Isolated Python", sys.platform, sys.version.split()[0], "with", ", ".join(WHEELS))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--inputs", type=Path, default=INPUTS.parent.parent / ".tools")
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--output", type=Path, help="Create a new directory at this path")
    mode.add_argument("--verify", type=Path, help="Check a finished runtime from inside its interpreter")
    args = parser.parse_args()
    if args.verify:
        verify(args.verify)
    else:
        prepare(args.inputs, args.output)
