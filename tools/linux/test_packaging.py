# SPDX-License-Identifier: MPL-2.0
"""Fast checks for package boundaries. Run the desktop smoke test separately."""
import io
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile
import unittest
from types import SimpleNamespace
from unittest import mock

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import package
import runtime


class LinuxPackaging(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix="Rekala packaging ")
        self.addCleanup(temporary.cleanup)
        self.work = Path(temporary.name)

    def test_runtime_subset(self):
        root = runtime.STDLIB + "/"
        for excluded in ("crypt.py", "lib-dynload/_crypt.cpython-312-x86_64-linux-gnu.so",
                         "lib-dynload/_tkinter.so", "site-packages/local.py", "tests/demo.py"):
            self.assertIsNone(runtime.python_file(root + excluded), excluded)
        for required in ("lib-dynload/_ssl.so", "hashlib.py", "json/__init__.py", "LICENSE.txt"):
            self.assertEqual(runtime.python_file(root + required), root + required)
        self.assertEqual(runtime.python_file("bin/python3.12"), "bin/python3")

    def test_runtime_unpack_rejects_links_and_parent_paths(self):
        for name, kind in (("lib/unsafe.py", tarfile.SYMTYPE), ("../escape", tarfile.REGTYPE)):
            with self.subTest(name=name):
                raw = io.BytesIO()
                with tarfile.open(fileobj=raw, mode="w:gz") as archive:
                    item = tarfile.TarInfo("python/" + name)
                    item.type = kind
                    archive.addfile(item)
                raw.seek(0)
                with self.assertRaises(ValueError):
                    runtime.unpack(raw, "python/", self.work / "out", lambda path: path)
                self.assertFalse((self.work / "escape").exists())

    def test_arch_recipe_uses_the_image_digest_and_project_version(self):
        digest = "abcdef12" * 8
        recipe = package.arch_recipe(self.work, "2.4.1", digest).read_text(encoding="utf-8")
        self.assertIn("pkgver=2.4.1\n", recipe)
        self.assertIn(f"sha256sums=('{digest}')", recipe)
        self.assertNotIn("SKIP", recipe)
        self.assertNotIn("libxcrypt-compat", recipe)
        if sys.platform == "linux":
            subprocess.run(["bash", "-n", self.work / "PKGBUILD"], check=True)

    def test_flatpak_has_a_private_project_folder(self):
        payload = self.work / "payload"
        payload.mkdir()
        with mock.patch.object(package, "run") as run:
            package.flatpak(self.work, SimpleNamespace(payload=payload), self.work / "test.flatpak")
        options = run.call_args_list[0].args
        self.assertIn("--socket=wayland", options)
        self.assertIn("--device=dri", options)
        self.assertNotIn("--share=network", options)
        self.assertEqual([arg for arg in options if str(arg).startswith("--filesystem=")],
                         ["--filesystem=~/Rekala Studio Projects:create"])
        metadata = (self.work / "flatpak/metadata").read_text(encoding="ascii")
        self.assertIn(f"name={package.APP_ID}\n", metadata)

    @unittest.skipUnless(sys.platform == "linux", "Needs a Linux shell")
    def test_launcher_preserves_project_arguments_from_appimage_symlink(self):
        home = self.work / "usr/lib/rekala-studio"
        launcher = self.work / "usr/bin/rekala-studio"
        launcher.parent.mkdir(parents=True)
        shutil.copy(HERE / "launcher.sh", launcher)
        launcher.chmod(0o755)
        entry = self.work / "AppRun"
        entry.symlink_to("usr/bin/rekala-studio")
        args = ["--project", "Folder's name with $ and spaces"]
        for path in ("rekala-studio", "Runtime/bin/python3"):
            program = home / path
            program.parent.mkdir(parents=True, exist_ok=True)
            program.write_text('#!/bin/sh\nprintf "%s\\n" "$@"\n', encoding="ascii")
            program.chmod(0o755)
        editor = subprocess.check_output([entry, *args], text=True).splitlines()
        self.assertEqual(editor, args)
        bridge = subprocess.check_output([entry, "--mcp-stdio", *args], text=True).splitlines()
        self.assertEqual(bridge[:2], ["-I", "-B"])
        self.assertEqual(Path(bridge[2]).resolve(), home / "Runtime/Tools/bridge/rekala_mcp.py")
        self.assertEqual(bridge[3:], args)


if __name__ == "__main__":
    unittest.main()
