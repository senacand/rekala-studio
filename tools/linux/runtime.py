# SPDX-License-Identifier: MPL-2.0
"""Private Python and optional HLSL import tools for the Linux editor."""
import json
from pathlib import Path, PurePosixPath
import subprocess
import sys
import tarfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import bundle
import prepare_runtime as runtime

STDLIB = "lib/python3.12"
BINARY = "bin/python3"


def python_file(name):
    if name == "bin/python3.12":
        return BINARY
    if name in (f"{STDLIB}/LICENSE.txt", "lib/libncursesw.so.6"):
        return name
    if name.startswith(STDLIB + "/"):
        path = PurePosixPath(name).relative_to(STDLIB)
        # This optional Unix module needs libcrypt.so.1, absent from the
        # Freedesktop runtime. Do not require a legacy package for the editor.
        if path.as_posix() == "crypt.py" or path.match("lib-dynload/_crypt.*.so"):
            return None
        if runtime.core_member(f"Lib/{path}"):
            return name
        if (path.parent.as_posix() == "lib-dynload" and path.suffix == ".so"
                and not path.name.startswith(("_test", "_ctypes_test", "_tkinter"))):
            return name
    return None


def unpack(archive, prefix, destination, select):
    # Only ordinary files at declared paths. Do not follow links in the upstream archives.
    with tarfile.open(fileobj=archive, mode="r:gz") as tar:
        for item in tar:
            if item.isdir() or not item.name.startswith(prefix):
                continue
            path = select(item.name.removeprefix(prefix))
            if path:
                runtime.require(item.isreg(), f"Expected a plain file for {path}")
                runtime.write(destination, path, tar.extractfile(item).read())


def interpreter(home, cache, pins):
    target = home / "Runtime"
    unpack(runtime.checked(cache, pins["cpython"]), "python/", target, python_file)
    paths = (STDLIB, f"{STDLIB}/lib-dynload", f"{STDLIB}/site-packages")
    runtime.write(target, BINARY + "._pth", "".join(f"../{p}\n" for p in paths).encode("ascii"))
    python = target / BINARY
    python.chmod(0o755)
    versions = json.loads(runtime.INPUTS.read_text(encoding="utf-8"))
    for key in runtime.WHEELS:
        extra = ("pillow.libs",) if key == "pillow" else ()
        runtime.stage_wheel(target / paths[-1], runtime.checked(cache, pins[key]), key,
                            versions[key]["version"], libraries=extra)
    subprocess.run([python, "-I", "-B", runtime.__file__, "--verify", target], check=True)


def shader_import(home, cache, pins, release):
    # DXC is only used for importing HLSL. Its own $ORIGIN/../lib resolves these libraries.
    files = {
        "bin/dxc": "Runtime/Tools/Looks/dxc",
        "lib/libdxcompiler.so": "Runtime/Tools/lib/libdxcompiler.so",
        "lib/libdxil.so": "Runtime/Tools/lib/libdxil.so",
        "LICENSE-MS.txt": "ThirdParty/DXC/LICENSE-MS.txt",
        "LICENSE-LLVM.txt": "ThirdParty/DXC/LICENSE-LLVM.txt",
    }
    unpack(runtime.checked(cache, pins["dxc"]), "./", home, files.get)
    runtime.require(all((home / f).is_file() for f in files.values()), "Incomplete DXC archive")
    converter = home / "Runtime/Tools/Looks"
    bundle.copy(release / "examples/validate_shader", converter / "validate_shader")
    for name in ("dxc", "validate_shader"):
        (converter / name).chmod(0o755)
    subprocess.run([converter / "dxc", "--version"], check=True)
