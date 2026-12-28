# SPDX-License-Identifier: MPL-2.0
"""Download explicit, hash-pinned x86-64 Linux packaging inputs."""
import argparse
import concurrent.futures
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from prepare_runtime import checked

LOCK = Path(__file__).with_name("inputs.json")


def inputs():
    return json.loads(LOCK.read_text(encoding="utf-8"))


def fetch(cache, item):
    name, row = item
    path = cache / row["file"]
    if not path.exists() and not path.is_symlink():
        with tempfile.TemporaryDirectory(dir=cache) as temp:
            target = Path(temp) / path.name
            subprocess.run(["curl", "--proto", "=https", "-fsSL", "--retry", "3",
                            "--max-time", "600", "-o", target, row["url"]], check=True)
            checked(Path(temp), row)
            os.replace(target, path)
    checked(cache, row)
    print(f"Verified {name}", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cache", type=Path)
    args = parser.parse_args()
    args.cache.mkdir(parents=True, exist_ok=True)
    with concurrent.futures.ThreadPoolExecutor(max_workers=3) as pool:
        list(pool.map(lambda pair: fetch(args.cache, pair), inputs().items()))
