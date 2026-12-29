# SPDX-License-Identifier: MPL-2.0
"""Exercise a real Linux package on an isolated desktop and a disposable project."""
import argparse
import base64
import itertools
import json
import math
import os
from pathlib import Path
import selectors
import shutil
import struct
import subprocess
import tempfile
import time
import wave


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


class Client:
    def __init__(self, process):
        self.process = process
        self.ids = itertools.count(1)

    def rpc(self, method, **params):
        nonce = next(self.ids)
        message = dict(jsonrpc="2.0", id=nonce, method=method, params=params)
        self.process.stdin.write(json.dumps(message).encode() + b"\n")
        self.process.stdin.flush()
        with selectors.DefaultSelector() as ready:
            ready.register(self.process.stdout, selectors.EVENT_READ)
            require(ready.select(45), f"No response to {method}")
        raw = self.process.stdout.readline()
        require(raw, f"Bridge exited before {method}")
        data = json.loads(raw)
        require(data.get("id") == nonce and "result" in data, str(data)[:250])
        return data["result"]

    def call(self, name, *, expected=True, **arguments):
        result = self.rpc("tools/call", name=name, arguments=arguments)
        blocks = result["content"]
        data = json.loads(blocks[0]["text"])
        require(data["ok"] == expected, f"{name} returned {str(data)[:450]}")
        if len(blocks) > 1:
            data["payload"] = base64.b64decode(blocks[1]["data"], validate=True)
        return data

    def revision(self):
        return self.call("get_context")["revision"]


def exercise(client, directory, editor):
    server = client.rpc("initialize", protocolVersion="2025-11-25", capabilities={},
                        clientInfo=dict(name="rekala-smoke", version="1"))
    tools = client.rpc("tools/list")["tools"]
    print("MCP", server["serverInfo"], len(tools), "tools", flush=True)
    for attempt in range(80):
        require(editor.poll() is None, f"Editor exited during startup (exit code {editor.returncode})")
        try:
            revision = client.revision()
            break
        except ValueError as error:
            if attempt == 79 or "enable the local MCP link" not in str(error):
                raise
            time.sleep(.25)
    client.call("list_channels")
    image = client.call("review_scene", frames=[36, 132], revision=revision)
    for _ in range(4):
        if image["state"] == "done":
            break
        image = client.call("review_scene", reviewId=image["reviewId"])
    require(image.get("payload", b"").startswith(b"\xff\xd8"), "No scene review")
    (directory / "review.jpg").write_bytes(image["payload"])
    print("Received scene review", len(image["payload"]), "bytes", flush=True)
    sound = client.call("import_asset", path="tone.wav", revision=revision)
    current = client.revision()
    require(current > revision, "Import did not advance the revision")
    stale = client.call("set_soundtrack", mode="keep", asset=sound["group"], revision=revision, expected=False)
    print("Rejected stale write", stale.get("error", "")[:130], flush=True)
    client.call("set_soundtrack", mode="keep", asset=sound["group"], revision=client.revision())
    audio = client.call("review_audio", first=0, last=11, revision=client.revision(), delivery="inline")
    require(audio.get("payload", b"").startswith(b"RIFF"), "No audio review")
    status = client.call("render_range", first=0, last=47, width=960, fps=30,
                         revision=client.revision(), acceleration="auto")
    for _ in range(240):
        if status["state"] != "running":
            break
        time.sleep(.25)
        status = client.call("job_status")
    info = ("adapter", "encoder", "state", "fallback", "total", "done", "audioPeakDbfs", "warnings", "error")
    print({key: status.get(key) for key in info}, flush=True)
    require(status["state"] == "done" and status["done"] == 24, "Incomplete export")
    require(-40 < status["audioPeakDbfs"] < -3, "Missing soundtrack")
    client.call("save_project", revision=client.revision())


def stop(process):
    if process.poll() is None:
        process.terminate()
        try:
            process.wait(timeout=8)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait()


def test(args):
    root = args.output.absolute()
    root.mkdir(parents=True)
    shutil.copyfile(args.sample, root / "Sample.rekala")
    with wave.open(str(root / "tone.wav"), "wb") as wav:
        wav.setparams((1, 2, 48000, 0, "NONE", "not compressed"))
        wav.writeframes(b"".join(struct.pack("<h", int(3000 * math.sin(2 * math.pi * 330 * i / 48000)))
                                 for i in range(48000)))
    command = ([str(args.native.resolve(strict=True))] if args.native
               else ["flatpak", "run", "--user", "app.rekala.Studio"])
    separate = args.native and "APPIMAGE_EXTRACT_AND_RUN" in os.environ
    with tempfile.TemporaryDirectory(prefix="rekala-smoke-") as scratch:
        run_package(command, root, Path(scratch) if separate else None)


def run_package(command, root, scratch):
    # Extract-and-run reuses a path based on the AppImage digest. Concurrent
    # launches must not rewrite an executable another process is starting.
    def environment(name):
        if scratch is None:
            return None
        path = scratch / name
        path.mkdir(mode=0o700)
        return dict(os.environ, TMPDIR=str(path))

    editor = subprocess.Popen([*command, "--project", root, "--mcp"], stdin=subprocess.DEVNULL,
                              env=environment("editor"))
    try:
        bridge = subprocess.Popen([*command, "--mcp-stdio", "--project", root],
                                  stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=environment("bridge"))
        try:
            exercise(Client(bridge), root, editor)
            bridge.stdin.close()
            require(bridge.wait(timeout=8) == 0, "MCP shutdown failed")
        finally:
            stop(bridge)
    finally:
        stop(editor)
    require(len(list(root.glob("exports/*.mp4"))) == 1, "Missing MP4")
    # Reopen the saved project in a new process. This also tests the CLI's
    # scene alias and packaged thumbnails on actual display-capable runners.
    capture = root / "reopened.png"
    subprocess.run([*command, "--project", root, "--scene", "main", "--tab", "effects",
                    "--select", "Lens", "--frame", "132", "--screenshot", capture,
                    "--exit-after-capture"], check=True, timeout=90, env=environment("reopen"))
    require(capture.stat().st_size > 1000, "No desktop capture after reopening")
    print("MCP review, editing, save and export OK")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    packages = parser.add_mutually_exclusive_group(required=True)
    packages.add_argument("--appimage", "--native", dest="native", type=Path,
                          help="AppImage file or installed native launcher")
    packages.add_argument("--flatpak", action="store_true")
    parser.add_argument("--sample", type=Path, required=True, help="sky.rekala from the collections example")
    parser.add_argument("--output", type=Path, required=True, help="New folder in the private test profile")
    test(parser.parse_args())
