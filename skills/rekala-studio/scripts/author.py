# SPDX-License-Identifier: MPL-2.0
"""Optional Python interface to the standard Rekala Studio stdio MCP tools.

Write your own modules that return ordinary dicts. Pass the read result back to
edit() so stale work is rejected. This module never opens a manifest, approves
a project script, starts a player, or saves automatically.
"""
import json
import time
from pathlib import Path
from uuid import uuid4
from studio import Client


class Session:
    def __init__(self, project, *, runtime=None, server=None):
        self.project = Path(project).expanduser().resolve(strict=True)
        self.runtime = Path(runtime) if runtime else None
        self.server = server
        self.identity = None

    def __enter__(self):
        self.client = Client(self.project, "read_project", self.server, runtime=self.runtime)
        try:
            self.schemas = self.client.run(self.project, "schemas", {})
            self.start = self.context()
            if self.start.get("projectDocumentVersion") != 2 or "compose_project" not in self.schemas:
                raise ValueError("This endpoint does not offer version 2 project documents.")
            self.identity = self.start["projectId"]
            return self
        except BaseException:
            self.client.close()
            raise

    def __exit__(self,*_):
        self.client.close()

    def context(self):
        data = self.client.call("get_context",{"mode":"brief"})
        if Path(data["projectPath"]).resolve(strict=True).parent != self.project:
            raise ValueError("The player is editing another folder.")
        if self.identity is not None and data["projectId"] != self.identity:
            raise ValueError("The project changed. Open a fresh session.")
        return data

    def read(self,mode="index",*,proposal=None,file=False):
        """Read inline by default. file=True explicitly saves a document and notes in Scene Edits."""
        args = {"mode":mode}
        if proposal:
            args["proposal"] = proposal
        tool = "read_project"
        if file:
            if "export_document" in self.schemas:
                tool = "export_document"
                args.update(scope="project", revision=self.context()["revision"])
            elif "file" in self.schemas.get(tool, {}).get("properties", {}):
                # Some servers expose a combined operation. Never fall back after a failed write.
                args["file"] = True
            else:
                raise ValueError("Document export is unavailable. Check permissions or use an inline read.")
        data = self.client.call(tool,args)
        if data.get("projectId") != self.identity:
            raise ValueError("Project changed during the read.")
        if file:
            def load(name):
                path = (self.project/data[name]).resolve(strict=True)
                if not path.is_relative_to(self.project) or path.suffix.lower() != ".json":
                    raise ValueError("Unexpected document location.")
                return json.loads(path.read_text(encoding="utf-8-sig"))
            data["document"] = load("path")
            if data.get("metadataPath"):
                details = load("metadataPath")
                if not isinstance(details,dict) or set(details)-{"notes","index","assets"}:
                    raise ValueError("Unexpected document metadata.")
                data.update(details)
        return data

    def materials(self,**query):
        """List slots, shader inputs or users without editing the project."""
        if not self.start.get("supportsSurfaceMaterials") or "inspect_materials" not in self.schemas:
            raise ValueError("For reusable materials, connect to the MCP server bundled with Rekala Studio.")
        return self.client.call("inspect_materials",query)

    def edit(self,read,*,action,scenes=None,sets=None,assets=None,materials=None,format=None,title=None):
        """Apply a commissioned edit or preview an alternative. Omit unchanged sections."""
        if action not in {"apply","preview"}:
            raise ValueError("For an existing preview use finish().")
        if read.get("projectId") != self.identity:
            raise ValueError("Use the read from this project.")
        head = read["document"]
        doc = {"version":head["version"],"base":head["base"]}
        if materials is not None and not self.start.get("supportsSurfaceMaterials"):
            raise ValueError("Use a material-enabled Rekala Studio build to define .rekalamat assets.")
        for k,v in (("format",format),("assets",assets),("materials",materials),("scenes",scenes),("sets",sets)):
            if v is not None:
                doc[k]=v
        args = {"action":action,"revision":read["revision"]}
        if title:
            args["title"]=title
        if read.get("proposal"):
            args["proposal"]=read["proposal"]
        raw=json.dumps(doc,allow_nan=False,separators=(",",":"))
        if len(raw)>16*1024*1024:
            raw=json.dumps(doc,allow_nan=False,separators=(",",":"),ensure_ascii=False)
            if len(raw.encode("utf-8"))>16*1024*1024:
                raise ValueError("Publish the assembly first. Add dense motion in separate edits per source.")
        if self.context()["revision"]!=read["revision"]:
            raise ValueError("The project changed. Reconcile your edit with a fresh read.")
        if len(raw)<35000:
            args["document"]=doc
        else:
            drafts=self.project/"Scene Edits"
            drafts.mkdir(exist_ok=True)
            if drafts.resolve(strict=True)!=drafts:
                raise ValueError("Use a local Scene Edits folder.")
            path=drafts/(uuid4().hex+".json")
            with path.open("x",encoding="utf-8") as f:
                f.write(raw)
            args["path"]=path.relative_to(self.project).as_posix()
        return self.client.call("compose_project",args)

    def finish(self,result,*,action):
        """Commit the exact proposal or discard it. No approval dialog is involved."""
        if action not in {"apply","discard"}:
            raise ValueError("Choose apply or discard.")
        self.context()
        return self.client.call("compose_project",dict(
            revision=result["revision"],proposal=result["proposal"],action=action))

    def inspect(self,result,*,source=None,frames=None,compare=False,view=None,guide=None,**pose):
        """Review a shot. guide="current" or a guide ID adds framing only to the returned image."""
        suggested=result["review"].get("source")
        tool=result.get("reviewTool","review_scene") if not source or source==suggested else "review_scene"
        if view is not None:
            pose["view"]=view
        if guide is not None:
            pose["guide"]=guide
        return self._picture(tool,result,source,frames,compare,pose)

    def inspect_set(self,result,*,source=None,frames=None,compare=False,guide=None,**pose):
        """Choose a Set by source ID. Supply eye, aim and optionally fov and roll, or omit to fit."""
        if guide is not None:
            pose["guide"]=guide
        return self._picture("review_set",result,source,frames,compare,pose)

    def _picture(self,tool,result,source,frames,compare,pose):
        if pose.keys()-{"view","eye","aim","fov","roll","guide"}:
            raise ValueError("Use eye, aim, fov and roll to choose the viewpoint.")
        if "guide" in pose and "guide" not in self.schemas[tool]["properties"]:
            raise ValueError("This MCP connection cannot draw review guides. Check the editor and bridge versions.")
        args = dict(result["review"],**pose)
        if source:
            args["source"]=source
            if not frames:
                args.pop("frames",None)
        if frames:
            args["frames"]=list(frames)
        if compare:
            args["take"]="compare"
        return self._review(tool,args)

    def listen(self,result,first,last,*,source="main",group=None,levels=False):
        """Inclusive span up to eight seconds. Open the returned WAV before continuing."""
        args=dict(first=first,last=last,source=source,revision=result["revision"],
                  delivery="levels" if levels else "file")
        if group:
            args["group"]=group
        if result.get("proposal"):
            args["proposal"]=result["proposal"]
        return self._review("review_audio",args)

    def _review(self,tool,args):
        deadline=time.monotonic()+120
        while True:
            reply=self.client.call(tool,args)
            if reply.get("stale"):
                raise ValueError("The edit changed during review.")
            if reply.get("state") in {"done","empty"}:
                return reply
            if time.monotonic()>deadline:
                raise TimeoutError(f"Review still pending. Resume {tool} with {reply.get('reviewId')}")
            if tool in ("review_scene","review_set"):
                args=reply["resume"]
            else:
                args={"reviewId":reply["reviewId"]}

    def save(self,result):
        """Call only after checking the work and confirming it should be saved."""
        if result.get("proposal"):
            raise ValueError("Apply your proposal before saving.")
        self.context()
        return self.client.call("save_project",{"revision":result["revision"]})
