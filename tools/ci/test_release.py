# SPDX-License-Identifier: MPL-2.0
"""Offline tests. Only temporary Git repositories are modified."""
from __future__ import annotations

import io
import json
from pathlib import Path
import shutil
import sys
import tempfile
import unittest
from unittest.mock import patch
import zipfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
import release
from release import release_version as versions
import skill_release


class SkillDistributionTests(unittest.TestCase):
    def test_claude_and_skills_cli_use_the_packaged_skill(self):
        catalog = release.ROOT / ".claude-plugin" / "marketplace.json"
        marketplace = json.loads(catalog.read_text(encoding="utf-8"))
        self.assertEqual(marketplace["name"], "rekala")
        skill = release.ROOT / "skills" / "rekala-studio"
        self.assertEqual(skill, skill_release.SKILL)
        self.assertIn(f"name: {skill.name}", (skill / "SKILL.md").read_text(encoding="utf-8").splitlines())
        sources = [entry["source"] for entry in marketplace["plugins"] if entry["name"] == skill.name]
        self.assertEqual(sources, ["./" + skill.relative_to(release.ROOT).as_posix()])


class VersionTests(unittest.TestCase):
    def test_bumps(self):
        for choice, value in zip(versions.BUMPS, ("0.10.9", "0.10.10", "0.11.0", "1.0.0"), strict=True):
            self.assertEqual(versions.next_version("0.10.9", choice), value)
        for bad in ("0.9.9", "01.10.0", "1.0.0-beta", "v1.0.0", "1.2.3.4", "1.0.65536"):
            with self.assertRaises(ValueError):
                versions.components(bad)
        with self.assertRaises(ValueError):
            versions.next_version("1.0.65535", "patch")

    def test_help_is_independent_of_the_app_release(self):
        manual = release.ROOT / "docs" / "guide"
        skill = release.ROOT / "skills" / "rekala-studio"
        for path in (release.ROOT / "README.md", *manual.rglob("*.html"), *skill.rglob("*.md")):
            with self.subTest(document=path.relative_to(release.ROOT)):
                text = path.read_text(encoding="utf-8")
                self.assertNotIn(versions.current(), text)
                self.assertNotRegex(text, r"(?i)\bmv[ ._-]?studio\b|\.mv(?:look|font|scene|mat|package)\b")

    def test_replay_is_identical_and_preserves_history(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "checkout"
            version = versions.current()
            docs = ("README.md", "docs/guide/index.html")
            self.assertTrue(versions.markers(version).keys().isdisjoint(docs))
            for name in (*versions.markers(version), *docs):
                (root / name).parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(release.ROOT / name, root / name)
            git = release.git
            git("init", "-q", "-b", "master", cwd=root)
            git("config", "core.autocrlf", "false", cwd=root)
            git("add", ".", cwd=root)
            git("-c", "user.name=Test", "-c", "user.email=test@example.org",
                "commit", "--no-gpg-sign", "-qm", "Initial", cwd=root)
            base = git("rev-parse", "HEAD", cwd=root)
            self.assertEqual(release.prepare(root, base, "none", 1800000000)["revision"], base)
            for bump in ("patch", "minor", "major"):
                copies = [Path(tmp) / f"{bump}-{n}" for n in range(2)]
                results = []
                for copy in copies:
                    shutil.copytree(root, copy)
                    results.append(release.prepare(copy, base, bump, 1800000000))
                    self.assertEqual(versions.plan(copy, "none"), (results[-1]["version"], {}))
                    self.assertEqual(git("rev-parse", "HEAD^", cwd=copy), base)
                    self.assertEqual(git("status", "--porcelain", cwd=copy), "")
                    for name in docs:
                        self.assertEqual((root / name).read_bytes(), (copy / name).read_bytes())
                self.assertEqual(results[0], results[1])
                self.assertNotEqual(base, results[0]["revision"])
            (root / "tools/bridge/rekala_mcp.py").write_text("missing marker", encoding="utf-8")
            with self.assertRaises(ValueError):
                versions.plan(root, "patch")
            with self.assertRaises(ValueError):
                release.prepare(root, base, "patch", 1800000000)


class PromotionTests(unittest.TestCase):
    def test_only_matching_successful_runs(self):
        run = {"path": release.WORKFLOW, "head_repository": {"full_name": "example/editor"},
               "event": "workflow_dispatch", "head_branch": "master", "status": "completed",
               "conclusion": "success", "head_sha": "c" * 40}
        args = ("example/editor", "66", "a" * 40)
        with patch.object(release, "command", return_value=json.dumps(run)) as api:
            self.assertEqual(release.plan_run("draft-existing", "none", "31", *args), ("31", "c" * 40))
            for change in ({"path": "unrelated.yml"}, {"event": "pull_request"}, {"head_branch": "wip"},
                           {"conclusion": "failure"}, {"head_repository": {"full_name": "other/editor"}}):
                api.return_value = json.dumps({**run, **change})
                with self.assertRaises(ValueError):
                    release.plan_run("draft-existing", "none", "31", *args)
        for invalid in [("draft-existing", "patch", "31"), ("draft-existing", "none", "../"),
                        ("draft-existing", "none", ""), ("build", "none", "31")]:
            with self.assertRaises(ValueError):
                release.plan_run(*invalid, *args)

    def test_existing_tags_and_drafts_are_preserved(self):
        for tag, draft in (("exists", ""), ("", "v0.11.0\nv0.10.0")):
            with patch.object(release, "git", return_value=tag), patch.object(release, "command", return_value=draft):
                with self.assertRaises(ValueError):
                    release.check_draft("example/editor", "v0.11.0")

    def test_source_and_checksums(self):
        receipt = {"version": "0.10.1", "revision": "f" * 40}
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            src = io.BytesIO()
            with zipfile.ZipFile(src, "w") as arc:
                arc.comment = receipt["revision"].encode("ascii")
                arc.writestr("rekala-studio/Cargo.toml", '[package]\nversion = "0.10.1"\n')
            prefix = "Rekala-Studio-0.10.1-Windows-x64"
            with zipfile.ZipFile(folder / f"{prefix}-Portable.zip", "w") as z:
                z.writestr("Rekala Studio/Source/Rekala-Studio-Source.zip", src.getvalue())
                z.writestr(f"Rekala Studio/{release.MEDIA_SOURCE}", b"sources")
            media = folder / Path(release.MEDIA_SOURCE).name
            media.write_bytes(b"sources")
            setup = folder / f"{prefix}-Setup.exe"
            setup.write_bytes(b"test")
            files = list(folder.iterdir())

            def sign_fixture():
                (folder / release.SUMS).write_text("".join(
                    f"{release.digest(file)}  {file.name}\n" for file in files), encoding="utf-8")

            sign_fixture()
            (folder / release.RECEIPT).write_text(json.dumps(receipt), encoding="utf-8")
            self.assertEqual(len(release.verify_assets(folder, receipt)), 4)
            with self.assertRaisesRegex(ValueError, "revision"):
                release.verify_assets(folder, {**receipt, "revision": "e" * 40})
            media.write_bytes(b"wrong")
            with self.assertRaisesRegex(ValueError, "checksum"):
                release.verify_assets(folder, receipt)
            sign_fixture()
            with self.assertRaisesRegex(ValueError, "FFmpeg"):
                release.verify_assets(folder, receipt)


if __name__ == "__main__":
    unittest.main()
