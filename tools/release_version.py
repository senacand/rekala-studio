# SPDX-License-Identifier: MPL-2.0
"""Keep the Windows product, Rust crates, MCP and exporter on one version."""
from __future__ import annotations

import argparse
from pathlib import Path
import re
import tomllib

ROOT = Path(__file__).resolve().parents[1]
BUMPS = ("none", "patch", "minor", "major")


def components(value: str) -> tuple[int, int, int]:
    # Windows stores each component as a WORD. Version 0.10 retains the app's
    # installer identity. Do not produce a downgrade to the pre-0.10 line.
    if not re.fullmatch(r"(?:0|[1-9][0-9]{0,4})(?:\.(?:0|[1-9][0-9]{0,4})){2}", value):
        raise ValueError(f"Expected a numeric major.minor.patch version, got {value!r}")
    major, minor, patch = map(int, value.split("."))
    if (major, minor) < (0, 10) or max(major, minor, patch) > 65535:
        raise ValueError(f"Unsupported Windows version {value}")
    return major, minor, patch


def current(root: Path = ROOT) -> str:
    with (root / "Cargo.toml").open("rb") as config:
        version = tomllib.load(config)["package"]["version"]
    components(version)
    return version


def next_version(version: str, bump: str) -> str:
    major, minor, patch = components(version)
    if bump not in BUMPS:
        raise ValueError("Choose none, patch, minor or major")
    value = {
        "none": version,
        "patch": f"{major}.{minor}.{patch + 1}",
        "minor": f"{major}.{minor + 1}.0",
        "major": f"{major + 1}.0.0",
    }[bump]
    components(value)
    return value


def markers(version: str) -> dict[str, list[str]]:
    short = version.rsplit(".", 1)[0]
    # Match complete release fields. Never replace historical notes, protocol
    # minimums, third-party versions or every occurrence in the lockfile.
    crates = {"Cargo.toml": "rekala-studio", "crates/rekala-ui/Cargo.toml": "rekala-ui"}
    packages = {path: f'name = "{name}"\nversion = "{version}"' for path, name in crates.items()}
    return {
        **{path: [field] for path, field in packages.items()},
        "Cargo.lock": [f"[[package]]\n{field}" for field in packages.values()],
        "tools/bridge/rekala_mcp.py": ['_INFO = {"name": "rekala", "version": "' + version + '"}'],
        "sdk/unity/Editor/StudioExporter.cs": [f'public const string Version="{version}";'],
        "README.md": [f"**Rekala Studio {version} · Windows x64**"],
        "docs/guide/index.html": [
            f"<title>Rekala Studio {short} · Desktop manual</title>",
            f"<small>Version {version}</small>",
            f'<h1 id="start">Rekala Studio <em>{short}</em></h1>',
        ],
    }


def plan(root: Path, bump: str) -> tuple[str, dict[str, bytes]]:
    before = current(root)
    after = next_version(before, bump)
    updated = markers(after)
    edits = {}
    for name, fields in markers(before).items():
        original = (root / name).read_bytes()
        data = original
        for old, new in zip(fields, updated[name], strict=True):
            if data.count(old.encode()) != 1:
                raise ValueError(f"{name}: expected one version field matching {old!r}. "
                                 "Synchronize the release fields before building.")
            data = data.replace(old.encode(), new.encode())
        if data != original:
            edits[name] = data
    return after, edits


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--preview", choices=BUMPS, default="none",
                        help="Print the candidate release version without changing files")
    args = parser.parse_args()
    print(plan(ROOT, args.preview)[0])
