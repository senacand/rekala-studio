# SPDX-License-Identifier: MPL-2.0
"""Windows integration tests. All messages go to our own hidden debug player."""
import ctypes as C
import ctypes.wintypes as W
from pathlib import Path
import argparse
import json
import tempfile
import subprocess
import time

user = C.WinDLL("user32", use_last_error=True)
enum_proc = C.WINFUNCTYPE(W.BOOL, W.HWND, W.LPARAM)
user.GetWindowThreadProcessId.argtypes = [W.HWND, C.POINTER(W.DWORD)]
user.GetWindowTextW.argtypes = [W.HWND, W.LPWSTR, C.c_int]
user.GetClassNameW.argtypes = [W.HWND, W.LPWSTR, C.c_int]
user.GetDlgItem.argtypes = [W.HWND, C.c_int]
user.GetDlgItem.restype = W.HWND
user.PostMessageW.argtypes = [W.HWND, W.UINT, W.WPARAM, W.LPARAM]
user.IsWindowEnabled.argtypes = [W.HWND]
user.GetClientRect.argtypes = user.GetWindowRect.argtypes = [W.HWND, C.POINTER(W.RECT)]
user.GetDpiForWindow.argtypes = [W.HWND]
user.SetWindowPos.argtypes = [W.HWND, W.HWND, C.c_int, C.c_int, C.c_int, C.c_int, W.UINT]


def owned(child, window):
    pid = W.DWORD()
    user.GetWindowThreadProcessId(window, C.byref(pid))
    return pid.value == child.pid and child.poll() is None


def find(child, title=None):
    matches = []

    @enum_proc
    def visit(window, _):
        if owned(child, window):
            value = C.create_unicode_buffer(320)
            user.GetClassNameW(window, value, len(value))
            dialog = value.value == "#32770"
            user.GetWindowTextW(window, value, len(value))
            if (title and dialog and value.value == title) or (
                not title and not dialog and value.value.startswith("Rekala Studio")
            ):
                matches.append(window)
        return True

    user.EnumWindows(visit, 0)
    if len(matches) > 1:
        raise RuntimeError("Ambiguous debug window")
    return matches[0] if matches else None


def send(child, window, message):
    if not window or not owned(child, window):
        raise RuntimeError("Expected a window belonging to the debug fixture")
    if not user.PostMessageW(window, message, 0, 0):
        raise C.WinError(C.get_last_error())


def resize_tab(child, width, height, x, y):
    win = find(child)
    if not win or not owned(child, win):
        raise RuntimeError("Expected the hidden test window")
    outer, inner = W.RECT(), W.RECT()
    if not user.GetWindowRect(win, C.byref(outer)) or not user.GetClientRect(win, C.byref(inner)):
        raise C.WinError(C.get_last_error())
    dpi = user.GetDpiForWindow(win) / 96
    w = outer.right - outer.left - inner.right + round(width * dpi)
    h = outer.bottom - outer.top - inner.bottom + round(height * dpi)
    if not user.SetWindowPos(win, None, 0, 0, w, h, 0x16):  # preserve location, Z and focus
        raise C.WinError(C.get_last_error())
    time.sleep(.38)
    if not user.GetClientRect(win, C.byref(inner)):
        raise C.WinError(C.get_last_error())
    assert abs(inner.right - width*dpi) <= 1 and abs(inner.bottom - height*dpi) <= 1, inner
    scale = min(dpi, inner.right / 1248, inner.bottom / 710)
    xy = round(x*scale) | (round(y*scale) << 16)
    # Deliver the complete click in one event pump. A hidden window
    # immediately receives WM_MOUSELEAVE on the following poll.
    if not owned(child, win):
        raise RuntimeError("Test player closed during resize")
    for msg, buttons in [(0x200, 0), (0x201, 1), (0x202, 0)]:
        if not user.PostMessageW(win, msg, buttons, xy):
            raise RuntimeError("Could not deliver a pointer event to test player")


def run(exe, root, case):
    print(case, root, flush=True)
    start = subprocess.STARTUPINFO()
    start.dwFlags |= subprocess.STARTF_USESHOWWINDOW
    start.wShowWindow = subprocess.SW_HIDE
    project = root / "Desktop check" / "Desktop check.rekala"
    journal = project.with_name(project.name + ".recovery")
    child = subprocess.Popen([exe, "--check-window", root, case], startupinfo=start)

    def until(predicate, label):
        end = time.monotonic() + 30
        while time.monotonic() < end:
            bad = root / "failed.txt"
            if bad.exists():
                raise AssertionError(bad.read_text(encoding="utf-8"))
            if predicate():
                return
            if child.poll() is not None:
                break
            time.sleep(.06)
        raise TimeoutError(f"Failed to reach {label}")

    def close_when_ready(name):
        until((root / name).is_file, name)
        send(child, find(child), 0x0010)  # WM_CLOSE

    try:
        if case == "resize":
            until((root/"compact-width").is_file, "window sizing")
            original = project.read_bytes()
            for gate, width, height, target in [
                ("compact-width", 1024, 640, 237),
                ("compact-height", 1350, 620, 151),
                ("normal-size", 1500, 940, 110),
            ]:
                until((root/gate).is_file, gate)
                resize_tab(child, width, height, target, 73)
                until((root/(gate+"-tab.png")).is_file, gate+" pointer")
            until((root / "passed.txt").is_file, "restored desktop size")
        elif case == "folders":
            for title, button in (("Choose a location", 1), ("Choose a location", 2),
                                  ("Open Rekala Studio project folder", 1)):
                until(lambda: find(child, title), title)
                time.sleep(.45)
                box = find(child, title)
                control = user.GetDlgItem(box, button)
                if not control or not user.IsWindowEnabled(control):
                    raise RuntimeError(f"Unavailable picker button {button}")
                send(child, control, 0x00F5)  # BM_CLICK
                until(lambda: not owned(child, box), "close picker")
            until((root / "passed.txt").is_file, "folder path verified")
        else:
            until((root / ("close-clean" if case == "clean" else "close-1")).is_file, "startup")
            original = project.read_bytes()
            if case == "clean":
                close_when_ready("close-clean")
            else:
                close_when_ready("close-1")
                until((root / "close-2").is_file, "close canceled")
                assert original == project.read_bytes() and journal.is_file()
                if case == "discard":
                    with journal.open("rb"):
                        close_when_ready("close-2")
                        until((root / "close-3").is_file, "rejected discard")
                        assert original == project.read_bytes() and journal.is_file()
                    close_when_ready("close-3")
                else:
                    close_when_ready("close-2")
        if child.wait(30):
            raise RuntimeError("Debug player failed")
        if case == "save":
            assert original != project.read_bytes()
            assert "Kept changes" in json.dumps(json.loads(project.read_bytes()))
        elif case != "folders":
            assert original == project.read_bytes()
        assert not journal.exists() and not list(project.parent.glob("*.tmp"))
        print(case, "passed", flush=True)
    finally:
        if child.poll() is None:
            child.terminate()
            child.wait(8)


if __name__ == "__main__":
    user.SetThreadDpiAwarenessContext.argtypes = [W.HANDLE]
    user.SetThreadDpiAwarenessContext(W.HANDLE(-4))
    parser = argparse.ArgumentParser()
    parser.add_argument("modes", nargs="*")
    options = parser.parse_args()
    binary = Path("target/debug/rekala-studio.exe").resolve(strict=True)
    scratch = Path(tempfile.mkdtemp(prefix="window-", dir="work")).resolve()
    for mode in options.modes or ["clean", "save", "discard", "folders", "resize"]:
        if mode not in ("clean", "save", "discard", "folders", "resize"):
            raise ValueError("Unknown window exercise")
        run(binary, scratch / mode, mode)
