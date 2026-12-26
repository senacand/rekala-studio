# SPDX-License-Identifier: MPL-2.0
"""A project-scoped Rekala Studio stdio client. Use a registration or an explicitly selected player runtime. Python 3.11+."""
from __future__ import annotations

import argparse
from dataclasses import dataclass
import json
import os
import re
from pathlib import Path
from queue import Empty, Queue
import subprocess
import sys
import threading
import tomllib


@dataclass(frozen=True)
class Endpoint:
    argv: list[str]
    cwd: Path
    env: dict
    enabled: frozenset[str] | None = None
    disabled: frozenset[str] = frozenset()

    def permits(self, name: str):
        return name not in self.disabled and (self.enabled is None or name in self.enabled)


def registration(project: Path, tool: str, name: str | None = None):
    """Choose only a registered Rekala Studio process with this exact project root."""
    config = Path.home() / ".codex" / "config.toml"
    settings = tomllib.loads(config.read_text(encoding="utf-8-sig")) if config.is_file() else {}
    servers = settings.get("mcp_servers", {})
    matches = {}
    for key, value in servers.items():
        if not re.fullmatch(r"(?:rekala|mvstudio)(?:-[A-Za-z0-9_-]+)?", key) or name and key != name:
            continue
        if not isinstance(value, dict) or not value.get("enabled", True):
            continue
        try:
            matches[key] = _match(project, value)
        except (ValueError, OSError, TypeError):
            if name:
                raise
    if not matches:
        raise ValueError("No enabled rekala registration matches this folder. Use Connect MCP in Rekala Studio, or select --runtime from a trusted player installation.")
    if len(matches) > 1:
        raise ValueError("Choose --server explicitly for this folder: " + ", ".join(sorted(matches)))
    key, result = next(iter(matches.items()))
    for action in ({"get_context", tool} if tool != "schemas" else {"get_context"}):
        if not result.permits(action):
            raise ValueError(f"Tool disabled in {key} registration: {action}")
    return result


def _match(project: Path, server: dict):
    command, args = server.get("command"), server.get("args", [])
    if (not isinstance(command, str) or not command or not isinstance(args, list)
            or not all(isinstance(arg, str) for arg in args)
            or any(arg in {"--check", "--propose"} for arg in args)):
        raise ValueError("Expected a registered rekala stdio command and argument list.")
    cwd = Path(server.get("cwd", Path.cwd())).expanduser().resolve(strict=True)
    folders = []
    for i, arg in enumerate(args):
        if arg == "--project":
            folders.append(args[i+1] if i+1 < len(args) else "")
        elif arg.startswith("--project="):
            folders.append(arg.partition("=")[2])
    if (len(folders) != 1 or not folders[0] or
            (cwd / folders[0]).resolve(strict=True) != project):
        raise ValueError("The registered rekala --project directory differs from the requested project.")
    return Endpoint([command, *args], cwd, {**os.environ, **server.get("env", {})},
                    frozenset(server["enabled_tools"]) if "enabled_tools" in server else None,
                    frozenset(server.get("disabled_tools", ())))


def portable(runtime: Path, project: Path):
    """Use the same command and arguments the player offers via Connect MCP."""
    root = runtime.expanduser().resolve(strict=True)
    if not root.is_dir() or not (root.parent / "Rekala Studio.exe").is_file():
        raise ValueError("--runtime must point to the Runtime folder beside an installed Rekala Studio.exe.")
    python = (root / "python.exe").resolve(strict=True)
    adapter = (root / "Tools/bridge/rekala_mcp.py").resolve(strict=True)
    if not all(f.is_file() and f.is_relative_to(root) for f in (python, adapter)):
        raise ValueError("The local player runtime is incomplete.")
    return _match(project, dict(command=str(python), cwd=str(root),
                                args=["-I", "-B", str(adapter), "--project", str(project)]))


class Client:
    """Only the project-bound Studio adapter handles transport to the player."""

    def __init__(self, project: Path, tool: str, server: str | None = None, *, runtime: Path | None = None):
        if runtime is not None and server is not None:
            raise ValueError("Choose either --server or --runtime.")
        self.endpoint = ep = portable(runtime, project) if runtime else registration(project, tool, server)
        self.proc = subprocess.Popen(ep.argv, cwd=ep.cwd, env=ep.env, stdin=subprocess.PIPE,
                                     stdout=subprocess.PIPE, shell=False,
                                     creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0))
        self.serial = 0
        self.inbox = Queue()
        self.reader = threading.Thread(target=self.receive, daemon=True)
        self.reader.start()

    def receive(self):
        try:
            for line in self.proc.stdout:
                self.inbox.put(line)
        finally:
            self.inbox.put(None)

    def close(self):
        try:
            self.proc.stdin.close()
        except BrokenPipeError:
            pass
        try:
            self.proc.wait(timeout=3)
        except subprocess.TimeoutExpired:
            self.proc.kill()
            self.proc.wait()
        self.reader.join(timeout=1)
        self.proc.stdout.close()

    def rpc(self, method: str, params: dict, notify=False):
        if method == "tools/call" and not self.endpoint.permits(params.get("name")):
            raise ValueError(f"Tool disabled in project registration: {params.get('name')}")
        packet = {"jsonrpc": "2.0", "method": method, "params": params}
        if not notify:
            self.serial += 1
            packet["id"] = self.serial
        self.proc.stdin.write((json.dumps(packet, allow_nan=False) + "\n").encode("utf-8"))
        self.proc.stdin.flush()
        if notify:
            return
        try:
            timeout = {"import_composition": 130, "review_scene": 40, "review_set": 40, "review_audio": 40,
                       "read_scene": 130, "propose_scene": 130, "apply_scene": 130,
                       "read_project": 130, "compose_project": 130, "export_document": 130}.get(params.get("name"), 15)
            raw = self.inbox.get(timeout=timeout)
        except Empty:
            raise ValueError("MCP timed out. Check get_context and job_status before retrying.") from None
        if raw is None:
            raise ValueError("The MCP server exited before responding. Check live state.")
        reply = json.loads(raw)
        if reply.get("jsonrpc") != "2.0" or reply.get("id") != self.serial:
            raise ValueError("Unexpected MCP response. Check live state before retrying.")
        if "error" in reply:
            raise ValueError(reply["error"].get("message", "MCP request failed."))
        result = reply["result"]
        if method == "tools/list":
            result["tools"] = [t for t in result["tools"] if self.endpoint.permits(t["name"])]
        return result

    def call(self, name: str, args: dict):
        result = self.rpc("tools/call", {"name": name, "arguments": args})
        text = result["content"][0]["text"]
        data = json.loads(text)
        if result.get("isError") or data.get("ok") is not True:
            raise ValueError(data.get("error") or "Rekala Studio declined the operation.")
        return data

    def run(self, project: Path, tool: str, args: dict):
        hello = self.rpc("initialize", {
            "protocolVersion": "2025-11-25", "capabilities": {},
            "clientInfo": {"name": "rekala-skill", "version": "1.0"},
        })
        if hello["serverInfo"]["name"] not in ("rekala", "mvstudio"):
            raise ValueError("The server did not identify itself as rekala.")
        self.rpc("notifications/initialized", {}, notify=True)
        tools = {t["name"]: t["inputSchema"] for t in self.rpc("tools/list", {})["tools"]}
        if tool == "schemas":
            return {name: data for name, data in tools.items() if not args or name in args.get("names", [])}
        if tool not in tools or "get_context" not in tools:
            raise ValueError("Requested tool unavailable. Registered tools: " + ", ".join(sorted(tools)))
        context = self.call("get_context", args if tool == "get_context" else {})
        path = Path(context["projectPath"])
        if not path.is_absolute() or path.resolve().parent != project:
            raise ValueError("Live project differs from the requested folder. No action sent.")
        if tool == "get_context":
            return context
        if "revision" in tools[tool].get("required", []):
            current = context["revision"]
            if type(args.get("revision")) is not int or args["revision"] != current:
                raise ValueError(f"Current revision is {current}. Review get_context and provide that "
                                 "revision explicitly after reconciling any edits. No action sent.")
        # This command prints JSON. Ask for a local WAV so inline audio isn't
        # silently discarded by the text-only client.
        if tool=="review_audio" and "reviewId" not in args and args.get("delivery","inline")=="inline":
            args=dict(args,delivery="file")
        return self.call(tool, args)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--project", type=Path, required=True, help="Project folder containing the manifest.")
    endpoint = parser.add_mutually_exclusive_group()
    endpoint.add_argument("--runtime", type=Path, help="Runtime beside Rekala Studio.exe. Uses the bundled server without changing registration.")
    endpoint.add_argument("--server", help="Name of the registered project server, e.g. rekala or rekala-80ba08be.")
    parser.add_argument("tool", nargs="?", default="get_context")
    parser.add_argument("arguments", nargs="?", default="{}",
                        help="JSON object or - for UTF-8 stdin. Supply the reviewed revision for edits.")
    opts = parser.parse_args()
    project = opts.project.expanduser().resolve(strict=True)
    if not project.is_dir():
        raise ValueError("--project must name the project's containing folder.")
    raw = sys.stdin.buffer.read().decode("utf-8-sig") if opts.arguments == "-" else opts.arguments
    args = json.loads(raw)
    if not isinstance(args, dict):
        raise ValueError("Tool arguments must be one JSON object.")
    client = Client(project, opts.tool, opts.server, runtime=opts.runtime)
    try:
        result = client.run(project, opts.tool, args)
    finally:
        client.close()
    sys.stdout.buffer.write((json.dumps(result, ensure_ascii=False, allow_nan=False) + "\n").encode("utf-8"))


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, TypeError, KeyError, IndexError, AttributeError, subprocess.SubprocessError) as exc:
        sys.exit(f"Rekala Studio: {exc}")
