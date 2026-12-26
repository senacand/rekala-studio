# SPDX-License-Identifier: MPL-2.0
"""Use the 0.9 editor fixtures against either test build.

Use only a trusted reference checkout. Load its unmodified launcher for Unity.
For newer builds, adapt connection discovery and the explicit file request in
a scratch copy before any fixture imports check_workspace. No editor files or
test expectations in the reference checkout are changed.
"""
import importlib
from pathlib import Path
import sys
import tempfile


def workspace(build, verify, scratch=None):
    verify = verify.resolve(strict=True)
    if (build / "UnityPlayer.dll").is_file():
        sys.path.insert(0, str(verify))
        return importlib.import_module("check_workspace")

    here = Path(__file__).resolve().parents[1]
    if scratch is None:
        work = here / "work"
        work.mkdir(exist_ok=True)
        scratch = Path(tempfile.mkdtemp(dir=work, prefix="fixture-"))
    return prepare_launcher(verify, here, scratch)


def prepare_launcher(verify, here, scratch):
    """Adapt only the two changed transport calls in the 0.9 launcher."""
    launch = (verify / "check_workspace.py").read_text(encoding="utf-8-sig")
    changes = {
        # The existing loop already retries get_context until the editor is ready.
        "if (project / '.mvstudio-link').is_dir():": "if project.is_dir():",
        # Preserve every revision, write-lease and output-file check. The
        # original call wrapper reads the guard from the advertised schema.
        "        schema = self.tools[method]": """        if method in ("read_project", "read_scene") and args.pop("file", False):
            args["scope"] = method.removeprefix("read_")
            method = "export_document"
        schema = self.tools[method]""",
    }
    for old, new in changes.items():
        if launch.count(old) != 1:
            raise ValueError("Check the 0.9 launcher compatibility adapter against the original")
        launch = launch.replace(old, new)
    target = scratch / "launcher"
    target.mkdir()
    (target / "check_workspace.py").write_text(launch, encoding="utf-8")
    sys.path[:0] = [str(target), str(here/"skills/rekala-studio/scripts"), str(verify)]
    # Load the shared wrapper before individual checks adjust module search paths.
    return importlib.import_module("check_workspace")
