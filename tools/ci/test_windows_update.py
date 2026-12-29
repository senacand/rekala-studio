# SPDX-License-Identifier: MPL-2.0
"""Exercise the real install/update/relaunch path only on a clean hosted runner.

Use tiny versioned marker apps in place of the GPU editor. The real package
is separately checked byte-for-byte by verify_setup.ps1.
"""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
import winreg

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import windows_release as win

REGISTRATION = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{A587F94A-1580-458C-9B14-FC7E29BA8B8D}_is1"
APP = "Rekala Studio.exe"
QUIET = ["/SP-", "/VERYSILENT", "/NORESTART", "/SUPPRESSMSGBOXES", "/NOICONS"]


def registration():
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, REGISTRATION, 0,
                            winreg.KEY_READ | winreg.KEY_WOW64_64KEY) as key:
            location = winreg.QueryValueEx(key, "InstallLocation")[0]
            return Path(location).resolve(), winreg.QueryValueEx(key, "DisplayVersion")[0]
    except FileNotFoundError:
        return None


def fixture(tmp, compiler, number):
    payload = tmp / number
    payload.mkdir()
    csc = Path(os.environ["SystemRoot"]) / "Microsoft.NET/Framework64/v4.0.30319/csc.exe"
    marker = tmp / "Marker.cs"
    marker.write_text(f'''using System.IO;
[assembly: System.Reflection.AssemblyFileVersion("{number}.0")]
class Marker {{
    public static void Main() {{ File.AppendAllText("opened.txt", "{number}"); }}
}}''', encoding="ascii")
    subprocess.run([csc, "/nologo", "/target:winexe", f"/out:{payload / APP}", marker],
                   check=True, timeout=30)
    manifest = payload / win.MANIFEST
    manifest.write_text(f"{win.digest(payload / APP)}  {APP}\n", encoding="ascii")
    subprocess.run([compiler, "--quiet", f"--define=StudioVersion={number}",
                    f"--define=Payload={payload}", f"--define=WizardAssets={tmp / 'wizard'}",
                    f"--define=ManifestDigest={win.digest(manifest)}",
                    f"--define=RetiredDigest={win.digest(win.SETUP / 'RetiredPython.txt')}",
                    f"--output-dir={tmp}", win.SETUP / "RekalaStudio.iss"], check=True, timeout=90)
    return tmp / f"Rekala-Studio-{number}-Windows-x64-Setup.exe"


def run(tmp, name, setup, *args, success=True):
    log = tmp / f"{name}.log"
    result = subprocess.run([setup, *QUIET, *args, f"/LOG={log}"], timeout=75)
    if (result.returncode == 0) != success:
        if log.is_file():
            print(log.read_text(encoding="utf-8", errors="replace")[-2200:])
        raise RuntimeError(f"{name} exited with {result.returncode}")


def wait_for_uninstall_log(log):
    # Inno's temporary uninstaller process can keep writing after unins000 exits.
    # Wait for that one handle rather than ignoring TemporaryDirectory failures.
    for _ in range(100):
        try:
            log.unlink(missing_ok=True)
            return
        except PermissionError as error:
            if error.winerror not in (5, 32):
                raise
            time.sleep(0.1)
    raise TimeoutError("The uninstaller did not release its temporary log")


def check():
    win.require(os.getenv("GITHUB_ACTIONS") == "true" and os.getenv("RUNNER_ENVIRONMENT") == "github-hosted",
                "Run installation tests only on a disposable GitHub-hosted Windows runner")
    win.require(registration() is None, "Unexpected existing installation")
    root = Path(os.environ["RUNNER_TEMP"]).resolve(strict=True)
    compiler = root / "InnoSetup/ISCC.exe"
    win.require(win.digest(compiler) == win.ISCC, "Unexpected installer compiler")
    with tempfile.TemporaryDirectory(dir=root) as location:
        tmp = Path(location)
        win.art(tmp / "wizard")
        old, new = (fixture(tmp, compiler, n) for n in ("0.0.1", "0.0.2"))
        target = tmp / "Custom installation"
        marker = target / "opened.txt"
        run(tmp, "first", old, f"/DIR={target}")
        win.require(registration() == (target, "0.0.1") and not marker.exists(),
                    "Unexpected registration or first launch")
        run(tmp, "stale", new, "/REKALAUPDATE=0.0.0", success=False)
        win.require(registration() == (target, "0.0.1") and not marker.exists(),
                    "A stale request changed the installation")
        run(tmp, "upgrade", new, "/REKALAUPDATE=0.0.1")
        for _ in range(100):
            if marker.exists() and marker.stat().st_size:
                break
            time.sleep(0.1)
        win.require(registration() == (target, "0.0.2") and marker.read_text() == "0.0.2",
                    "The upgrade did not reopen the correct copy exactly once")
        run(tmp, "downgrade", old, "/REKALAUPDATE=0.0.2", success=False)
        win.require(registration() == (target, "0.0.2") and marker.read_text() == "0.0.2",
                    "A downgrade changed the installation")
        print("Verified the in-place upgrade, restart and downgrade guard.", flush=True)
        run(tmp, "uninstall", target / "Uninstall/unins000.exe")
        wait_for_uninstall_log(tmp / "uninstall.log")
        win.require(registration() is None and not (target / APP).exists(), "Uninstall failed")
    print("Verified per-user install, stale request, update in place, restart, downgrade guard and uninstall.")


if __name__ == "__main__":
    check()
