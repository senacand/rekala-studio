# SPDX-License-Identifier: MPL-2.0
"""Offline transport checks against a temporary project. No running editor is needed."""
import contextlib
import base64
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import threading
import time
import unittest
from uuid import uuid4

sys.path.insert(0,str(Path(__file__).resolve().parent))
import rekala_mcp as studio


class BridgeTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.dir = studio.mailbox_path(self.root)
        self.dir.parent.mkdir(mode=0o700, exist_ok=True)
        if studio.redirected(self.dir.parent):
            raise RuntimeError("Cannot run bridge tests in a redirected folder")
        self.dir.mkdir(mode=0o700)
        self.addCleanup(self.clear_mailbox)
        self.token = uuid4().hex
        (self.dir / "session").write_text(self.token)
        self.commands = []
        self.responses = {}
        self.stop = threading.Event()
        self.thread = threading.Thread(target=self.serve, daemon=True)
        self.thread.start()
        self.addCleanup(self.thread.join, 2)
        self.addCleanup(self.stop.set)

    def clear_mailbox(self):
        # The lease folder is unique to the temporary project above.
        for item in self.dir.iterdir():
            item.unlink()
        self.dir.rmdir()

    def test_transport_is_separate_from_the_project(self):
        self.assertFalse(self.dir.is_relative_to(self.root))
        other = self.root / "別のフォルダー"
        other.mkdir()
        self.assertNotEqual(self.dir, studio.mailbox_path(other))
        old = self.root / ".mvstudio-link"
        old.mkdir()
        (old / "session").write_text("1"*32)
        with contextlib.closing(studio.Link(self.root)) as client:
            self.assertEqual(client.session(), self.token)
            client.call("get_context", {})
            self.assertEqual(list(old.iterdir()), [old/"session"])
            (self.dir / "session").unlink()
            with self.assertRaisesRegex(studio.LinkError, "enable"):
                client.session()

    def serve(self):
        while not self.stop.wait(.005):
            token = self.token
            request = self.dir / (token + ".request")
            response = self.dir / (token + ".reply")
            if not request.exists():
                continue
            # A Windows client can reclaim a request during reconnect or timeout.
            try:
                packet = json.loads(request.read_bytes())
                request.unlink()
            except (FileNotFoundError, PermissionError):
                continue
            if packet["expires"] <= time.time() * 1000:
                continue
            command = json.loads(packet["command"])
            self.commands.append(command)
            tmp = self.dir / "response.tmp"
            tmp.write_bytes((packet["id"] + '\n' + studio.dump({
                "ok": True, "revision": 5, "frames": 720, "op": command["op"],
                "projectPath": str(self.root / "project.json"),
                **self.responses.get(command["op"], {})
            })).encode("utf-8"))
            tmp.replace(response)

    def test_packages_and_puppets(self):
        with contextlib.closing(studio.Link(self.root)) as client:
            client.call("get_context", {})
            for invalid in (dict(action="inspect"), dict(action="export", sources=["a"])):
                with self.assertRaises(ValueError):
                    client.call("export_package", dict(revision=5, **invalid))
            for path in ("../room.rekalapackage","media.json","X:/Pictures/room.rekalapackage"):
                with self.assertRaises(ValueError):
                    client.call("import_package", dict(revision=5, action="inspect", path=path))
            (self.root/"Flowers.rekalapackage").write_bytes(b"test")
            client.call("import_package",dict(revision=5,action="inspect",path="Flowers.rekalapackage"))
            self.assertEqual(self.commands[-1]["path"], "Flowers.rekalapackage")
            client.call("get_context", {})
            for row in (dict(action="add",pin="bud"), dict(action="clear",pin="bud"),
                        dict(action="key",pin="bud",points=[1]), dict(action="reset",name="Bud")):
                with self.assertRaises(ValueError):
                    client.call("edit_puppet",dict(revision=5,group="flower",**row))
            client.call("edit_puppet",dict(revision=5,group="flower",action="key",frame=12,pin="bud",points=[.2,.4]))
            self.assertEqual(self.commands[-1]["points"],[.2,.4])

    def test_document_exports_need_the_writer_and_fresh_context(self):
        tools = {tool["name"]: tool for tool in studio.tools}
        export = tools["export_document"]
        for hint in ("readOnlyHint", "idempotentHint", "destructiveHint"):
            self.assertFalse(export["annotations"][hint])
        with contextlib.closing(studio.Link(self.root)) as a, contextlib.closing(studio.Link(self.root)) as b:
            for op in ("read_scene", "read_project"):
                self.assertTrue(tools[op]["annotations"]["readOnlyHint"])
                self.assertNotIn("file", tools[op]["inputSchema"]["properties"])
                with self.assertRaisesRegex(ValueError, "export_document"):
                    a.call(op, {"file":True})
            self.assertFalse(self.commands)
            req = {"revision":5, "scope":"project", "mode":"full"}
            with self.assertRaisesRegex(studio.LinkError, "get_context"):
                a.call("export_document", req)
            a.call("get_context", {})
            with self.assertRaisesRegex(ValueError,"scope"):
                a.call("export_document", dict(req, source="main"))
            with self.assertRaises(studio.LinkError):
                a.call("export_document", dict(req, revision=4))
            a.call("export_document", req)
            self.assertEqual(self.commands[-1], dict(req,op="export_document"))
            with self.assertRaises(studio.LinkError):
                a.call("export_document", req)
            b.call("get_context", {})
            b.call("read_scene", {})
            with self.assertRaisesRegex(studio.LinkError, "writer lease"):
                b.call("export_document", dict(req, scope="scene", source="main"))

    def test_project_document(self):
        token = "3"*32
        data = dict(version=2, base="token/project", scenes=[{"new":"edit","name":"夜"}])
        self.responses.update(get_context=dict(projectDocumentVersion=2),read_project=dict(document=data),
                              compose_project=dict(proposal=token))
        with contextlib.closing(studio.Link(self.root)) as client:
            read=client.call("read_project", {})
            for mode in ("preview","apply"):
                client.call("compose_project",dict(revision=5,action=mode,document=read["document"]))
                self.assertEqual(self.commands[-2]["op"],"get_context")
                self.assertNotIn("scene",self.commands[-1])
                self.assertEqual(data,json.loads(self.commands[-1]["content"]))
            client.call("compose_project",dict(revision=5,action="apply",proposal=token))
            self.assertNotIn("content",self.commands[-1])
            for args in ({},{"action":"apply"},{"action":"preview","proposal":token},
                         {"action":"discard","document":data},{"action":"apply","path":"../p.json"},
                         {"action":"apply","document":data,"path":"test.json"}):
                with self.assertRaises(ValueError):
                    client.call("compose_project",dict(args,revision=5))
            self.responses["get_context"]=dict(revision=6,projectDocumentVersion=2)
            with self.assertRaisesRegex(studio.LinkError,"read_project"):
                client.call("compose_project",dict(revision=5,action="apply",document=data))

    def test_scene_documents_and_revision_guard(self):
        proposal = "9"*32
        data = dict(version=2, base="token/source", source="source", layers=[
            {"id":"a","text":"雨\n🎵","keys":{"y":[[0,0,"back"],[45,1]]}}])
        self.responses.update(get_context=dict(sceneDocumentVersion=2),
                              read_scene=dict(document=data),
                              propose_scene=dict(proposal=proposal),
                              apply_scene=dict(revision=6,applied=True))
        with contextlib.closing(studio.Link(self.root)) as client:
            read=client.call("read_scene",dict(source="main"))
            result=client.call("propose_scene",dict(document=read["document"],revision=5))
            self.assertEqual(proposal,result["proposal"])
            self.assertEqual(data,json.loads(self.commands[-1]["content"]))
            self.assertNotIn("document",self.commands[-1])
            self.assertNotIn("scene",self.commands[-1])
            self.assertEqual(self.commands[-2]["op"],"get_context")
            file=self.root/"card.json"
            file.write_text(studio.dump(data),encoding="utf-8")
            client.call("propose_scene",dict(revision=5,proposal=proposal,path="card.json"))
            self.assertEqual("card.json",self.commands[-1]["path"])
            self.assertEqual(studio.review_args(dict(proposal=proposal,source="main",frames=[1,10])),
                             dict(proposal=proposal,source="main",frames=[1,10]))
            for args in ({},{"document":1},{"document":None},{"path":"../other.json"},
                         {"path":"card.json","document":data},{"document":data,"proposal":"wrong"}):
                with self.assertRaises(ValueError):
                    client.call("propose_scene",dict(args,revision=5))
            self.assertTrue(client.call("apply_scene",dict(revision=5,proposal=proposal))["applied"])
            self.responses["get_context"]=dict(revision=6,sceneDocumentVersion=2)
            with self.assertRaisesRegex(studio.LinkError,"changed"):
                client.call("apply_scene",dict(revision=5,proposal=proposal))
            self.assertEqual(self.commands[-1]["op"],"get_context")
            self.assertEqual(sum(c["op"]=="apply_scene" for c in self.commands),1)
            self.responses["get_context"]=dict(revision=6)
            with self.assertRaisesRegex(studio.LinkError,"reconnect"):
                client.call("propose_scene",dict(document=data,revision=6))

    def test_mcp(self):
        messages = [
            ("initialize", {"protocolVersion": "2025-11-25"}),
            ("notifications/initialized", {}),
            ("tools/list", {}),
            ("tools/call", {"name": "get_context"}),
            ("tools/call", {"name": "list_channels"}),
            ("tools/call", {"name": "propose_keys", "arguments": {
                "revision": 5, "title": "Kamera · dekat", "keys": [
                    {"channel": "camera.fov", "frame": 270, "value": 40.25}]}}),
        ]
        payload = "\n".join(studio.dump(dict(
            jsonrpc="2.0", method=method, params=params,
            **({"id": n} if not method.startswith('notifications/') else {})
        )) for n, (method, params) in enumerate(messages)) + "\n"
        run = subprocess.run([sys.executable, "-B", studio.__file__, "--project", str(self.root)],
                             input=payload.encode(), capture_output=True, timeout=12, check=True)
        results = [json.loads(line) for line in run.stdout.splitlines()]
        self.assertEqual([s["id"] for s in results], [0, 2, 3, 4, 5])
        self.assertEqual(results[0]["result"]["serverInfo"]["version"], studio._INFO["version"])
        descriptions = "\n".join(t["description"] for t in results[1]["result"]["tools"])
        self.assertNotRegex(descriptions, r"(?i)\bmv[ _-]?studio\b|\.mv(?:look|font|mat|scene|package)\b")
        self.assertNotRegex(descriptions, r"Rekala Studio \d+\.\d+")
        advertised = {t["name"] for t in results[1]["result"]["tools"]}
        # Keep existing project automations working. New tools can be added freely.
        required_010 = {
            "add_artwork", "add_camera_feed", "add_effect", "analyze_audio",
            "apply_draft", "apply_grade", "apply_motion", "apply_pack_item",
            "apply_scene", "arrange_layer", "cancel_import", "cancel_package",
            "capture_workspace", "compose_project", "copy_objects", "create_object",
            "create_script", "delete_objects", "edit_asset", "edit_audio",
            "edit_beats", "edit_captions", "edit_clips", "edit_folder",
            "edit_keys", "edit_layer_range", "edit_material", "edit_object",
            "edit_pin", "edit_puppet", "edit_scene", "edit_scene_layer",
            "edit_scene_source", "edit_text_style", "edit_track", "edit_video",
            "export_captions", "export_document", "export_package", "find_controls", "frame_selection",
            "get_context", "history", "import_asset", "import_captions",
            "import_composition", "import_package", "import_timeline", "inspect_control",
            "inspect_materials", "job_status", "list_assets", "list_audio",
            "list_beats", "list_captions", "list_channels", "list_controls",
            "list_curves", "list_effects", "list_fonts", "list_instances",
            "list_layers", "list_packs", "list_properties", "list_scene_sources",
            "list_scenes", "list_text_styles", "list_transitions", "move_row",
            "navigate_timeline", "open_scene", "open_view", "package_status",
            "place_layer", "preview_cache", "preview_frame", "project_info",
            "propose_keys", "propose_scene", "propose_text", "read_control",
            "read_project", "read_scene", "remove_artwork", "remove_camera_feed",
            "remove_effect", "render_range", "review_audio", "review_scene",
            "review_set", "save_project", "scene_overview", "select_objects",
            "set_audio_transition", "set_editor_theme", "set_editor_view", "set_font",
            "set_framing", "set_layer", "set_layer_transition", "set_material",
            "set_preview", "set_preview_volume", "set_project_format", "set_soundtrack",
            "set_transition", "set_visibility", "track_video", "transform_objects",
        }
        self.assertFalse(required_010 - advertised)
        self.assertEqual(advertised, {t["name"] for t in studio.tools})
        self.assertEqual(len(advertised), len(results[1]["result"]["tools"]), "Duplicate tool")
        for tool in results[1]["result"]["tools"]:
            if tool["name"] in studio.STRUCTURE_EDITS:
                self.assertFalse(tool["annotations"]["readOnlyHint"])
                self.assertEqual(tool["annotations"]["destructiveHint"], tool["name"].startswith(("remove_", "delete_")))
        self.assertFalse(results[-1]["result"]["isError"])
        self.assertEqual(self.commands[-1], {"op":"propose_keys", **messages[-1][1]["arguments"]})

    def test_advertised_operations_have_unique_names_and_access_hints(self):
        names = [tool["name"] for tool in studio.tools]
        self.assertEqual(len(names), len(set(names)))
        reads = {tool["name"] for tool in studio.tools if tool["annotations"]["readOnlyHint"]}
        self.assertEqual(reads, studio.READS)

    def test_audio_review_transport(self):
        import io, wave
        uid=uuid4().hex
        buf=io.BytesIO()
        with wave.open(buf,"wb") as wav:
            wav.setparams((2,2,48000,0,"NONE",""))
            wav.writeframes(bytes(3200))
        payload=base64.b64encode(buf.getvalue()).decode()
        reply=dict(state='done',reviewId=uid,delivery='inline',first=9,last=9,audio=payload)
        def invoke(args):
            return studio.rpc(client,dict(jsonrpc="2.0",id=1,method="tools/call",
                            params=dict(name='review_audio',arguments=args)))["result"]
        with contextlib.closing(studio.Link(self.root)) as client:
            self.responses['review_audio']=reply
            for args in ({'first':9,'last':9},{'reviewId':uid}):
                result=invoke(args)
                self.assertFalse(result["isError"],result)
                self.assertEqual(result["content"][1],dict(type="audio",mimeType="audio/wav",data=payload))
                self.assertNotIn("audio",json.loads(result["content"][0]["text"]))
            for args in ({},{'first':0,'last':480},{'first':5,'last':3},{'reviewId':uid,'first':42}):
                self.assertTrue(invoke(args)["isError"])
            for bad in ("","%%",base64.b64encode(b"not audio").decode()):
                self.responses["review_audio"]=dict(reply,audio=bad)
                self.assertTrue(invoke({"reviewId":uid})["isError"])
            for mode in ("file","levels"):
                self.responses['review_audio']=dict(reply,delivery=mode)
                resp=invoke({"first":9,"last":9,"delivery":mode})
                self.assertFalse(resp["isError"])
                self.assertEqual(len(resp["content"]),1)
    def test_inline_visual_reviews(self):
        uid=uuid4().hex
        payload=base64.b64encode(b"\xff\xd8\xfftest\xff\xd9").decode()
        self.responses['review_scene']=dict(state='done',reviewId=uid,image=payload)
        def invoke(args):
            return studio.rpc(client,dict(jsonrpc="2.0",id=1,method="tools/call",
                              params=dict(name='review_scene',arguments=args)))["result"]
        with contextlib.closing(studio.Link(self.root)) as client:
            for args in ({},{'mode':'motion','frame':44},{'frames':[0,50,71],'take':'compare'},
                         {'mode':'cuts','offset':3,'cutScope':'clips'},{'mode':'cuts','cutScope':'layers'},
                         {'baseline':uid},{'reviewId':uid}):
                result=invoke(args)
                self.assertFalse(result['isError'],result)
                first,second=result['content']
                self.assertNotIn('image',json.loads(first['text']))
                self.assertEqual(second,dict(type='image',data=payload,mimeType='image/jpeg'))
                self.assertIsNone(client.writer)
                if args.get('mode')=='motion':
                    self.assertEqual(self.commands[-1]['spacing'],2)
            # Long jobs can be resumed without rendering a second snapshot.
            client.REVIEW_WAIT=0
            self.responses['review_scene']=dict(state='rendering',reviewId=uid)
            pending=invoke({})
            self.assertEqual(len(pending['content']),1)
            self.assertEqual(json.loads(pending['content'][0]['text'])['resume'],dict(reviewId=uid))
            for bad in ('',payload+'!','eHl6',None,123):
                self.responses['review_scene']=dict(state='done',reviewId=uid,image=bad,
                    output=str(self.root/'a.png'))
                self.assertTrue(invoke({})['isError'])
            self.assertTrue(invoke(dict(reviewId=uuid4().hex))['isError'])
            self.responses['review_scene']=dict(state='empty',image=payload)
            self.assertEqual(len(invoke({'mode':'cuts'})['content']),1)
            self.responses['review_scene']=dict(ok=False,error='No draft',image=payload)
            denied=invoke({'take':'compare'})
            self.assertTrue(denied['isError'])
            self.assertNotIn(payload,str(denied))

    def test_reject_ambiguous_review_before_gpu(self):
        uid=uuid4().hex
        with contextlib.closing(studio.Link(self.root)) as client:
            for args in ({'mode':'movie'}, {'first':2,'last':1}, {'frames':[1,1]}, {'frames':[]},
                         {'mode':'cuts','cutScope':'wrong'},{'cutScope':'layers'},
                         {'frames':list(range(13))}, {'frames':[2,True]}, {'frames':[2,-1]},
                         {'baseline':'../secret'},{'baseline':uid,'source':'main'},{'take':'compare','baseline':uid},
                         {'frame':3,'mode':'cuts'},{'mode':'cuts','count':7},{'count':0},{'offset':1},
                         {'reviewId':uid,'take':'draft'},{'frames':[3],'frame':4},{'spacing':2}):
                with self.assertRaises(ValueError,msg=str(args)):
                    client.call('review_scene',args)
            self.assertEqual(self.commands,[])

    def test_review_guides_are_explicit_and_preview_only(self):
        with contextlib.closing(studio.Link(self.root)) as client:
            client.call("get_context", {})
            for op in ("review_scene","review_set","preview_frame"):
                base = dict(frame=3)
                if op == "preview_frame":
                    base["revision"] = 5
                else:
                    self.responses[op] = dict(state="empty")
                for guide in ("off","current",*studio.GUIDES):
                    if op == "preview_frame":
                        client.call("get_context", {})
                    client.call(op,dict(base,guide=guide))
                    self.assertEqual(self.commands[-1],dict(base,op=op,guide=guide))
                for guide in (True, "guide", "", None):
                    with self.assertRaises(ValueError):
                        client.call(op,dict(base,guide=guide))
            uid=uuid4().hex
            for bad in (dict(baseline=uid),dict(reviewId=uid)):
                with self.assertRaises(ValueError):
                    client.call("review_scene",dict(bad,guide="thirds"))
            for op,params in (("render_range",dict(revision=5)),("review_audio",{})):
                with self.assertRaises(ValueError):
                    client.call(op,dict(params,first=0,last=10,guide="safe"))

    def test_world_review_parameters(self):
        uid=uuid4().hex
        pose=dict(eye=[0,1,-4],aim=[0,1,0],fov=42,roll=15)
        with contextlib.closing(studio.Link(self.root)) as client:
            for tool in ("review_scene", "review_set"):
                fixed=dict(view="3d") if tool=="review_scene" else {}
                for bad in (dict(eye=[0,1,2]),dict(aim=[0,0,0]),dict(roll=7),
                            dict(pose,fov=0), dict(pose,fov=180), dict(pose,eye=pose["aim"]),
                            dict(pose,aim=[0,0]),dict(pose,baseline=uid),dict(pose,reviewId=uid)):
                    with self.assertRaises(ValueError,msg=(tool,bad)):
                        client.call(tool,dict(fixed,**bad))
                self.responses[tool]=dict(state="empty")
                good=dict(pose,frames=[0,7,20],**fixed)
                client.call(tool,good)
                self.assertEqual(self.commands[-1],dict(op=tool,**good))
            for bad in (pose,dict(pose,view="output")):
                with self.assertRaises(ValueError):
                    client.call("review_scene",bad)
            with self.assertRaises(ValueError):
                client.call("review_set",dict(view="output"))

    def test_import_filters_are_valid_media_extensions(self):
        self.assertTrue(set(studio.AUDIO + studio.VIDEO).issubset(studio.MEDIA))
        self.assertIn(".fnt", studio.MEDIA)  # BMFont accompanied by a page image
        for suffix in studio.MEDIA:
            self.assertRegex(suffix, r"^\.[a-z0-9]+$")

    def test_workspace_tools(self):
        self.responses["get_context"] = {"workspace":True, "scene":"shot", "trackMode":"All"}
        with contextlib.closing(studio.Link(self.root)) as client:
            for op, args in (
                ("set_visibility",dict(frame=10,group="actor",action="on")),
                ("edit_scene",dict(action="resize",duration=155)),
                ("edit_folder",dict(action="create",name="Paper",members=["a","b"])),
                ("set_transition",dict(edge=1,kind="script",asset="t",duration=18,
                                       settings=[dict(id="speed",value=1.5)],smooth=True)),
                ("edit_track",dict(action="move",channel="a.x",frame=32,last=64)),
                ("set_material",dict(group="prop",asset="newsprint")),
                ("set_material",dict(group="prop")),
                ("create_object",dict(kind="camera")),
            ):
                self.assertTrue(client.call("get_context",{})["ok"])
                self.assertTrue(client.call(op,dict(args,revision=5))["ok"])
                self.assertEqual(self.commands[-1],dict(op=op,revision=5,scene="shot",**args))
                with self.assertRaises(studio.LinkError):
                    client.call(op,dict(args,revision=5))
            self.assertTrue(client.call("list_properties",dict(group="a",query="Hand",limit=3))["ok"])
            self.assertTrue(client.call("list_transitions",{})["ok"])
            self.assertTrue(client.call("list_assets",{})["ok"])
            self.assertTrue(client.call("list_fonts",{})["ok"])

    def test_measurement_requests_and_polling(self):
        token = "a"*32
        with contextlib.closing(studio.Link(self.root)) as client:
            for op, args in [
                ("track_video", dict(group="shot", points=[.5, .75], first=24, last=150)),
                ("analyze_audio", dict(action="peak", group="voice", targetDb=-2)),
                ("analyze_audio", dict(action="duck", group="bed", source="voice", attack=12)),
            ]:
                self.assertTrue(client.call(op, args)["ok"])
                self.assertTrue(client.call(op, {"reviewId":token})["ok"])
                with self.assertRaises(ValueError):
                    client.call(op, dict(args,reviewId=token))
            for op, args in [
                ("track_video",dict(group="shot",points=[.5])),
                ("track_video",dict(group="shot",points=[.5,.2],first=60,last=60)),
                ("track_video",dict(group="shot",points=[0,1],first=0,last=1800)),
                ("analyze_audio",dict(action="duck",group="bed")),
                ("analyze_audio",dict(action="peak",group="voice",source="bed")),
            ]:
                with self.assertRaises(ValueError):
                    client.call(op,args)

    def test_canvas_crop_and_tracking_apply(self):
        self.responses["get_context"] = dict(workspace=True,scene="room/phone")
        with contextlib.closing(studio.Link(self.root)) as client:
            def send(op,**change):
                client.call("get_context",{})
                args=dict(change,group="screen",revision=5,frame=24)
                client.call(op,args)
                self.assertEqual(self.commands[-1],dict(op=op,scene="room/phone",**args))
            send("arrange_layer",action="crop",points=[.2,0,.8,1])
            send("arrange_layer",action="uncrop")
            send("apply_motion",kind="anchorEffect",reviewId="d"*32)
            for op, args in [
                ("arrange_layer",dict(action="crop",points=[0,0,1])),
                ("arrange_layer",dict(action="crop",points=[.8,0,.7,1])),
                ("arrange_layer",dict(action="crop",points=[0,.5,1,.5])),
                ("arrange_layer",dict(action="uncrop",points=[0,0,1,1])),
                ("apply_motion",dict(kind="anchorEffect")),
                ("apply_motion",dict(kind="followVideo",reviewId="f"*32,duration=5)),
                ("apply_motion",dict(kind="wordFocus",enabled=True)),
            ]:
                with self.assertRaises(ValueError):
                    send(op,**args)

    def test_audio_edits_follow_scene_and_revision(self):
        self.responses["get_context"] = dict(workspace=True, scene="parent/kitchen")
        with contextlib.closing(studio.Link(self.root)) as client:
            self.assertTrue(client.call("list_audio", {"limit":16})["ok"])
            for op, change in [
                ("edit_audio",dict(action="place",asset="clip",stream=1,start=40,sourceIn=5)),
                ("edit_audio",dict(action="detach",group="camera",linked=False)),
                ("edit_audio",dict(action="extract_all",group="film",linked=True)),
                ("edit_audio",dict(action="link",group="film",members=["music","effects"])),
                ("edit_audio",dict(action="guide",group="music",enabled=False)),
                ("edit_audio",dict(action="level",group="music",reviewId="f"*32,enabled=True)),
                ("edit_audio",dict(action="timing",group="music",speed=-.5,start=7,mediaIn=110.5,duration=90)),
                ("edit_audio",dict(action="move",group="music",start=-12)),
                ("edit_layer_range",dict(action="move",group="label",first=-19)),
                ("edit_video",dict(action="trim",group="clip",first=-7,duration=42)),
                ("edit_scene_layer",dict(action="timing",group="sub",start=-1,sourceIn=3,duration=16)),
                ("edit_audio",dict(action="clear_solos")),
                ("set_audio_transition",dict(kind="power",incoming="music",duration=8)),
                ("set_audio_transition",dict(kind="linear",outgoing="music",incoming="effects",duration=16,align=-1)),
                ("set_audio_transition",dict(kind="cut",outgoing="music")),
            ]:
                client.call("get_context",{})
                args=dict(change,revision=5,frame=24)
                client.call(op,args)
                self.assertEqual(self.commands[-1],dict(op=op,scene="parent/kitchen",**args))
                with self.assertRaises(studio.LinkError):client.call(op,args)
            client.call("get_context",{})
            client.call("render_range",dict(revision=5,first=2,last=12,stems=True))
            self.assertTrue(self.commands[-1]["stems"])

    def test_audio_edits_reject_ambiguous_operations(self):
        self.responses["get_context"] = dict(workspace=True, scene="shot")
        with contextlib.closing(studio.Link(self.root)) as client:
            for op, change in [
                ("edit_audio",dict(action="trim",group="snd",start=0,duration=0)),
                ("edit_audio",dict(action="place",asset="audio",start=-1)),
                ("edit_video",dict(action="move",group="clip")),
                ("edit_layer_range",dict(action="trim",group="text",duration=17)),
                ("edit_audio",dict(action="link",group="film",members=["film"])),
                ("edit_audio",dict(action="stream",group="film")),
                ("edit_audio",dict(action="solo",group="snd")),
                ("edit_audio",dict(action="level",group="music")),
                ("edit_audio",dict(action="guide",group="music",enabled=True,reviewId="f"*32)),
                ("edit_audio",dict(action="speed",group="snd",speed=0)),
                ("edit_audio",dict(action="move",group="snd",duration=90,start=40)),
                ("edit_audio",dict(action="reverse",group="snd",linked=False)),
                ("set_audio_transition",dict(kind="dip",outgoing="snd",duration=14)),
                ("set_audio_transition",dict(kind="fast",outgoing="snd",duration=14,overlap=True)),
                ("set_audio_transition",dict(kind="power",incoming="snd",outgoing="snd",duration=14)),
                ("set_audio_transition",dict(kind="power",incoming="snd")),
                ("set_audio_transition",dict(kind="cut")),
            ]:
                client.call("get_context",{})
                with self.assertRaises(ValueError):client.call(op,dict(change,revision=5,frame=24))
                self.assertEqual(self.commands[-1]["op"],"get_context")

    def test_project_local_import(self):
        (self.root / "Assets").mkdir()
        path="Assets/Cast.vrm"
        (self.root / path).write_bytes(b"")
        with contextlib.closing(studio.Link(self.root)) as client:
            client.call("get_context",{})
            for name in ("../source.fbx", "Assets/../source.fbx", "/A.wav", "C:/A.wav", "A.exe", "Assets/Cast.vrm:stream", ".rekala/doc.py"):
                with self.assertRaises((ValueError,OSError)):
                    client.call("import_asset",dict(path=name,revision=5))
            with self.assertRaises(ValueError):
                client.call("import_asset",dict(path=path,enabled=True,revision=5))
            client.call("import_asset",dict(path=path,revision=5))
            self.assertEqual(self.commands[-1]["path"],path)

    def test_video_storage_relink_and_replacement(self):
        (self.root / "take.mp4").write_bytes(b"clip")
        (self.root / "Media").mkdir()
        (self.root / "post.png").write_bytes(b"image")
        (self.root / "source.py").write_bytes(b"")
        with contextlib.closing(studio.Link(self.root)) as client:
            for op, change in [
                ("import_asset", dict(path="take.mp4", storage="link", background=True)),
                ("import_asset", dict(path="take.mp4", storage="copy")),
                ("edit_asset", dict(action="relink", asset="a", path="take.mp4")),
                ("edit_asset", dict(action="review_video", asset="a")),
                ("edit_asset", dict(action="find_missing", path="Media")),
                ("edit_asset", dict(action="relink", asset="im", path="post.png")),
                ("edit_asset", dict(action="relink", asset="sc", path="source.py")),
                ("edit_asset", dict(action="collect", asset="a")),
                ("edit_asset", dict(action="collect_all")),
                ("edit_asset", dict(action="use_replacement", asset="a", ticket="t", confirmed=True)),
            ]:
                client.call("get_context", {})
                client.call(op, dict(change, revision=5))
                self.assertEqual(self.commands[-1]["op"], op)
            for op, change in [
                ("import_asset", dict(path="source.py", storage="link")),
                ("edit_asset", dict(action="place")),
                ("edit_asset", dict(action="find_missing", asset="a", path="Media")),
                ("edit_asset", dict(action="find_missing", path="take.mp4")),
                ("edit_asset", dict(action="find_missing", path="../Media")),
                ("edit_asset", dict(action="collect_all", asset="a")),
                ("edit_asset", dict(action="review_video", asset="a", path="take.mp4")),
                ("edit_asset", dict(action="use_replacement", asset="a", ticket="t")),
                ("edit_asset", dict(action="use_replacement", asset="a", ticket="t", confirmed=False)),
                ("edit_asset", dict(action="use_replacement", asset="a", confirmed=True)),
                *(("edit_asset", dict(action="relink", asset="a", path=p))
                  for p in ("source.exe", "../take.mp4", "C:/take.mp4", ".private/file.mov", "/file.mp4")),
            ]:
                client.call("get_context", {})
                with self.assertRaises(ValueError):
                    client.call(op, dict(change, revision=5))
                self.assertEqual(self.commands[-1]["op"], "get_context")

    def test_short_placement_late_in_source(self):
        self.responses["get_context"] = {"workspace": True, "scene": "shot", "frames": 30}
        with contextlib.closing(studio.Link(self.root)) as client:
            for method in ("edit_layer_range", "edit_video"):
                client.call("get_context", {})
                args = dict(action="trim", group="a", frame=5, first=1215, duration=12, revision=5)
                with self.assertRaises(ValueError):
                    client.call(method, dict(args, frame=30))
                client.call(method, args)
                self.assertEqual(self.commands[-1], dict(args, op=method, scene="shot"))

    def test_previous_file_extensions_are_checked_inside_the_project(self):
        for ext in (".mvfont", ".mvlook", ".mvmat", ".rekalafont", ".rekalalook", ".rekalamat"):
            self.assertIn(ext, studio.MEDIA)
        self.responses["get_context"] = {"workspace": True, "scene": "shot"}
        with contextlib.closing(studio.Link(self.root)) as client:
            for op, name, flags in (("import_package", "Cut.mvpackage", {"action":"inspect"}),
                                    ("import_composition", "Shot.mvscene", {})):
                (self.root / name).write_bytes(b"fixture")
                client.call("get_context", {})
                client.call(op, dict(revision=5, path=name, **flags))
                self.assertEqual(self.commands[-1]["path"], name)
                client.call("get_context", {})
                with self.assertRaises(ValueError):
                    client.call(op, dict(revision=5, path="../" + name, **flags))

    def test_project_scene_import(self):
        (self.root / "Stage").mkdir()
        (self.root / "Stage/Card.rekalascene").write_text("{}")
        self.responses["get_context"] = {"workspace": True, "scene": "shot"}
        with contextlib.closing(studio.Link(self.root)) as client:
            client.call("get_context", {})
            for name in ("Stage/Card.json", "../Card.rekalascene", "/Card.rekalascene", "Stage/Card.rekalascene:extra"):
                with self.assertRaises(ValueError):
                    client.call("import_composition", dict(path=name, revision=5))
            client.call("import_composition", dict(path=r"Stage\Card.rekalascene", revision=5))
            self.assertEqual(self.commands[-1], dict(op="import_composition", revision=5, scene="shot", path="Stage/Card.rekalascene"))

    def test_editor_view_never_ignores_other_mode_arguments(self):
        with contextlib.closing(studio.Link(self.root)) as client:
            client.call("get_context", {})
            for args in (dict(mode="camera"), dict(mode="home",group="other"),
                         dict(mode="canvas",zoom=0),dict(mode="canvas",panY=-1),
                         dict(mode="guides",guide="shorts",enabled=True,zoom=2),dict(mode="guides",guide="thirds"),
                         dict(mode="pose",eye=[0,0],aim=[1,0,0]),dict(mode="pose",eye=[0,0,0]),
                         dict(mode="pose",eye=[1e9,0,0],aim=[1,0,0])):
                with self.assertRaises(ValueError):
                    client.call("set_editor_view", dict(frame=0,revision=5,**args))
            pose = dict(mode="pose",eye=[0,0,-3],aim=[0,0,0],frame=0,revision=5)
            client.call("set_editor_view",pose)
            self.assertEqual(self.commands[-1],dict(op="set_editor_view",**pose))
            client.call("get_context", {})
            client.call("set_editor_view",dict(mode="canvas",revision=5,frame=0))
            self.assertEqual(self.commands[-1]["zoom"],1)
            client.call("get_context", {})
            guides = dict(mode="guides",guide="shorts",enabled=True,frame=0,revision=5)
            client.call("set_editor_view",guides)
            self.assertEqual(self.commands[-1],dict(op="set_editor_view",**guides))

    def test_preview_volume_is_bounded_and_requires_fresh_context(self):
        with contextlib.closing(studio.Link(self.root)) as client:
            client.call("get_context", {})
            for value in (-1, 101, 1.5, True, None):
                with self.assertRaises(ValueError, msg=repr(value)):
                    client.call("set_preview_volume", dict(value=value,revision=5))
            for value in (0, 25, 100):
                client.call("get_context", {})
                client.call("set_preview_volume", dict(value=value,revision=5))
                self.assertEqual(self.commands[-1],dict(op="set_preview_volume",value=value,revision=5))
                with self.assertRaises(studio.LinkError):
                    client.call("set_preview_volume", dict(value=0,revision=5))

    def test_editor_theme_is_a_view_operation(self):
        with contextlib.closing(studio.Link(self.root)) as client:
            client.call("get_context", {})
            with self.assertRaises(ValueError):
                client.call("set_editor_theme", dict(mode="unknown", revision=5))
            client.call("set_editor_theme", dict(mode="light", revision=5))
            self.assertEqual(self.commands[-1], dict(op="set_editor_theme", revision=5, mode="light"))
            with self.assertRaises(studio.LinkError):
                client.call("set_editor_theme", dict(mode="dark", revision=5))

    def test_numeric_curves_allow_repeated_coordinates(self):
        schema=next(t["inputSchema"] for t in studio.tools if t["name"]=="edit_keys")
        key=dict(channel="title.scale",frame=0)
        params=dict(revision=1,action="ease",mode="custom",keys=[key],points=[.33,0,.67,0])
        studio.validate(params,schema)
        for bad in [dict(keys=[key,key]),dict(points=[1,0,0]),dict(points=[1,0,0,"1"])]:
            with self.assertRaises(ValueError):
                studio.validate({**params,**bad},schema)

    def test_reject_bad_optional_fields(self):
        schemas={t["name"]:t["inputSchema"] for t in studio.tools}
        for op,args in (
            ("list_properties",dict(group="a",offset=-1)),
            ("list_properties",dict(group="a",limit=129)),
            ("set_transition",dict(revision=5,edge=1,kind="mix",settings=[dict(id="x",value=1)]*2)),
            ("edit_folder",dict(revision=5,action="add",group="root",members=["a","a"])),
            ("edit_folder",dict(revision=5,action="add",members=[])),
            ("render_range",dict(revision=5,first=1,last=7,width=1920,fps=27)),
            ("create_script",dict(revision=5,kind="3d",name="Box",allow=True)),
            ("edit_track",dict(channel="eye.x",action="lock")),
        ):
            with self.assertRaises(ValueError):
                studio.validate(args,schemas[op])

    def test_safety(self):
        key = dict(channel="camera.fov", value=40, frame=270)
        args = dict(title="Test", revision=5, keys=[key])
        with contextlib.closing(studio.Link(self.root)) as a, contextlib.closing(studio.Link(self.root)) as b:
            with self.assertRaises(studio.LinkError):
                a.call("propose_keys", args)
            self.assertTrue(a.call("get_context", {})["ok"])
            self.assertTrue(b.call("get_context", {})["ok"])
            with self.assertRaises(studio.LinkError):
                a.call("propose_keys", dict(args, revision=4))
            for keys in ([], [key,key], [dict(key,frame=-1)], [dict(key,value=float("nan"))], [dict(key,path="x")]):
                with self.assertRaises(ValueError):
                    a.call("propose_keys", dict(args,keys=keys))
            with self.assertRaises(ValueError):
                a.call("run_script", {})
            (self.dir / "session").write_text(uuid4().hex)
            with self.assertRaises(studio.LinkError):
                a.call("propose_keys", args)
        self.assertEqual(self.commands, [{"op":"get_context"}] * 2)

    def test_new_tools(self):
        (self.root / "edits").mkdir()
        (self.root / "edits" / "cut.json").write_text("{}")
        calls = {
            "project_info": {}, "list_layers": {}, "job_status": {},
            "list_scenes": {}, "list_controls": dict(frame=270),
            "read_control": dict(group="title"),
            "find_controls": dict(content="Selalu di sini", frame=35),
            "list_instances": dict(channel="title.text", first=100),
            "open_scene": dict(revision=5, scene="verse"),
            "preview_cache": dict(revision=5, action="start", frame=0),
            "set_preview": dict(revision=5, mode="live"),
            "capture_workspace": dict(revision=5),
            "inspect_control": dict(revision=5, channel="title.text"),
            "frame_selection": dict(revision=5, channel="title.text"),
            "propose_text": dict(revision=5, title="Ubah judul", channel="title.text",
                                 content="Selalu|di sini"),
            "import_timeline": dict(revision=5, path="edits/cut.json"),
            "render_range": dict(revision=5, first=719, last=719, width=3840),
            "preview_frame": dict(revision=5, frame=0, width=960),
            "save_project": dict(revision=5),
            "open_view": dict(view="scene", frame=11),
            "set_layer": dict(revision=5, layer="bouquet", enabled=False),
            "apply_draft": dict(revision=5, action="original"),
        }
        with contextlib.closing(studio.Link(self.root)) as link:
            for name, args in calls.items():
                if name not in studio.READS:
                    with self.assertRaises(studio.LinkError):
                        link.call(name, args)
                    link.call("get_context", {})
                reply = studio.rpc(link, {"jsonrpc": "2.0", "id": 1, "method": "tools/call",
                    "params": {"name": name, "arguments": args}})["result"]
                self.assertFalse(reply["isError"], reply)
                wire = {"op": name, **args}
                if name == "open_view":
                    wire["revision"] = 5
                self.assertEqual(self.commands[-1], wire)

    def test_camera_edits(self):
        self.responses["get_context"] = dict(effectTypes=["ViewColor", "ViewPeephole"],
            scene="intro", targets=["out", "cam"], feeds=["out", "cam"],
            supportsCameraFeeds=True, cameraSources=["cam"])
        self.responses["list_scenes"] = dict(scenes=[dict(id="intro", folders=[
            dict(id="f", name="Cameras", members=["cam"])])])
        edits = [
            ("add_camera_feed", dict(group="cam"), "feed1"),
            ("add_effect", dict(group="cam", content="ViewColor"), "fx1"),
            ("remove_effect", dict(group="fx1"), "fx1"),
            ("remove_camera_feed", dict(group="feed1"), "feed1"),
            ("add_effect", dict(group="out", content="ViewPeephole"), "fx2"),
        ]
        with contextlib.closing(studio.Link(self.root)) as link:
            self.assertEqual(link.call("list_scenes", {})["scenes"][0]["folders"][0]["members"], ["cam"])
            for rev, (name, args, changed) in enumerate(edits, 5):
                with self.assertRaises(studio.LinkError):
                    link.call(name, dict(args, revision=rev))
                self.responses["get_context"]["revision"] = rev
                current = link.call("get_context", {})
                self.assertEqual(current["feeds"], ["out", "cam"])
                self.assertEqual(current["cameraSources"], ["cam"])
                with self.assertRaises(studio.LinkError):
                    link.call(name, dict(args, revision=rev-1))
                self.responses[name] = dict(revision=rev+1, group=changed)
                reply = studio.rpc(link, {"jsonrpc":"2.0", "id":rev, "method":"tools/call",
                    "params":{"name":name, "arguments":dict(args, revision=rev)}})["result"]
                self.assertFalse(reply["isError"], reply)
                body = json.loads(reply["content"][0]["text"])
                self.assertEqual((body["revision"], body["group"]), (rev+1, changed))
                self.assertEqual(self.commands[-1], dict(args, op=name, revision=rev, scene="intro"))
                if name == "add_camera_feed":
                    self.responses["read_control"] = dict(revision=rev+1, addedCameraFeed=True,
                        sourceCamera="cam", channels=[dict(id="feed1.source", domain="output", current=1)])
                    feed = link.call("read_control", {"group":changed})
                    self.assertEqual(feed["sourceCamera"], current["feeds"][feed["channels"][0]["current"]])
                elif name in ("add_effect", "remove_effect"):
                    effects = [changed] if name == "add_effect" else []
                    owner = args["group"] if name == "add_effect" else "cam"
                    self.responses["read_control"] = dict(revision=rev+1, effects=effects)
                    self.assertEqual(link.call("read_control", {"group":owner})["effects"], effects)

    def test_brief_context_preserves_replacement_and_bounds_folder_results(self):
        with contextlib.closing(studio.Link(self.root)) as link:
            comparison = dict(asset="take", old=dict(frames=360, streams=2),
                              new=dict(frames=60, streams=0), uses=4, missingStreams=3)
            pending = dict(importTicket="job", importState="confirm", replacement=comparison)
            self.responses["get_context"] = pending
            brief = link.call("get_context", {"mode":"brief"})
            for key, value in pending.items():
                self.assertEqual(brief[key], value)
            ids = [f"asset_{i}" for i in range(19)]
            self.responses["get_context"] = dict(importTicket="job", importState="done",
                importResults=ids, importResult=ids[0], importUnmatched=3)
            brief = link.call("get_context", {"mode":"brief"})
            self.assertEqual(brief["importUnmatched"], 3)
            self.assertEqual(brief["importResults"], ids[:8])
            self.assertEqual(brief["importResultCount"], len(ids))
            self.assertNotIn("replacement", brief)
            self.assertEqual(link.call("get_context", {"mode":"full"})["importResults"], ids)

    def test_brief_context_preserves_capability_checks(self):
        with contextlib.closing(studio.Link(self.root)) as link:
            self.responses["get_context"] = dict(scene="intro", supportsCameraFeeds=True,
                cameraSources=["cam"], feeds=["out","cam"], selectedObjects=["obj" + str(i) for i in range(95)])
            data = link.call("get_context", {"mode":"brief"})
            self.assertEqual(len(data["selectedObjects"]), 8)
            self.assertEqual(data["selectionCount"], 95)
            self.assertNotIn("cameraSources", data)
            self.assertEqual(data["revision"], 5)
            with self.assertRaises(ValueError):
                link.call("add_camera_feed", dict(revision=5, group="missing"))
            self.assertEqual(self.commands, [{"op":"get_context"}])

    def test_camera_sources(self):
        with contextlib.closing(studio.Link(self.root)) as link:
            # A 0.4.1 player exposes the old indexed list. That alone cannot
            # authorize either modern feed command.
            current = self.responses["get_context"] = dict(scene="intro", targets=["out", "cam"],
                effectTypes=["ViewColor"], feeds=["out", "cam", "second"])
            link.call("get_context", {})
            for name in ("add_camera_feed", "remove_camera_feed"):
                with self.assertRaisesRegex(studio.LinkError, "does not advertise"):
                    link.call(name, dict(revision=5, group="cam"))
            for name in ("add_panel", "remove_panel"):
                with self.assertRaisesRegex(ValueError, "Unknown studio tool"):
                    link.call(name, dict(revision=5, group="cam"))
            current.update(supportsCameraFeeds=True, cameraSources=["cam"])
            link.call("get_context", {})
            for group in ["out", "second", "unknown"]:
                with self.assertRaises(ValueError):
                    link.call("add_camera_feed", dict(revision=5, group=group))
            with self.assertRaises(ValueError):
                link.call("add_effect", dict(revision=5, group="feed1", content="ViewColor"))
            current["cameraSources"] = ["out", "cam", "missing"]
            link.call("get_context", {})
            for group in ["out", "missing"]:
                with self.assertRaises(ValueError):
                    link.call("add_camera_feed", dict(revision=5, group=group))
            self.assertEqual(self.commands, [{"op":"get_context"}] * 3)
            self.responses["add_camera_feed"] = dict(ok=False, revision=5, error="Scene changed.")
            self.assertFalse(link.call("add_camera_feed", dict(revision=5, group="cam"))["ok"])
            self.assertEqual(self.commands[-1]["scene"], "intro")

    def test_scene_layers(self):
        self.responses["get_context"] = dict(scene="intro/phone", editingScene="intro/phone")
        with contextlib.closing(studio.Link(self.root)) as link:
            link.call("get_context", {})
            for args in (
                dict(action="timing", group="shot", sourceIn=18),
                dict(action="create", members=["camera"]),
                dict(action="place", name="unused"),
                dict(action="independent", members=["camera"]),
            ):
                with self.assertRaises(ValueError):
                    link.call("edit_scene_layer", dict(args,revision=5,frame=0))
            self.responses["edit_scene_layer"] = dict(revision=6, group="layer")
            data=link.call("edit_scene_layer", dict(revision=5,frame=0,action="create",members=["camera"],name="Shot",includeWorld=True))
            self.assertEqual(data["group"],"layer")

    def test_artwork(self):
        (self.root / "media").mkdir()
        # The player checks image data. This adapter only validates local paths.
        (self.root / "media" / "Dusk 1.PNG").touch()
        current = self.responses["get_context"] = dict(scene="intro", supportsArtwork=True)
        with contextlib.closing(studio.Link(self.root)) as link:
            for revision, (kind, content, wire) in enumerate([
                ("text", "Malam ini\nKita · bersama", "Malam ini\nKita · bersama"),
                ("text", "Versi|Bahasa Indonesia", "Versi|Bahasa Indonesia"),
                ("solid", "", ""), ("ellipse", "", ""),
                ("image", "portrait", "portrait"),
                ("image", r"media\Dusk 1.PNG", "media/Dusk 1.PNG"),
            ], 5):
                current["revision"] = revision
                group = f"art_{revision}"
                self.responses["add_artwork"] = dict(group=group, revision=revision+1)
                args = dict(kind=kind, content=content, revision=revision)
                link.call("get_context", {})
                with self.assertRaises(studio.LinkError):
                    link.call("add_artwork", dict(args, revision=revision-1))
                self.assertEqual(link.call("add_artwork", args)["group"], group)
                self.assertEqual(self.commands[-1], dict(args, op="add_artwork", scene="intro", content=wire))
                with self.assertRaises(studio.LinkError):
                    link.call("add_artwork", args)
            current.update(revision=11)
            link.call("get_context", {})
            self.responses["remove_artwork"] = dict(group=group, revision=12)
            self.assertEqual(link.call("remove_artwork", dict(group=group, revision=11))["group"], group)
            self.assertEqual(self.commands[-1], dict(op="remove_artwork", scene="intro", revision=11, group=group))

    def test_artwork_bounds(self):
        current = self.responses["get_context"] = dict(scene="intro", supportsArtwork=True)
        with contextlib.closing(studio.Link(self.root)) as link:
            link.call("get_context", {})
            for kind, content in [
                ("solid", " "), ("ellipse", "title"), ("unknown", ""), ("text", "  "),
                ("text", "x"*513), ("text", "x\ty"), ("text", "x\0y"), ("image", "portrait\n"),
                ("image", "../outside.png"), ("image", "c:/other.png"), ("image", "missing.png"),
                ("image", r"\\server\p.png"), ("image", "media/bad.svg"), ("image", "a.png:secret.png"),
                ("image", "media/.hidden.png"), ("image", "x"*65), ("image", ""),
            ]:
                with self.assertRaises(ValueError, msg=(kind, content)):
                    link.call("add_artwork", dict(revision=5, kind=kind, content=content))
            self.assertEqual(self.commands, [{"op":"get_context"}])
            self.responses["remove_artwork"] = dict(group="wrong", revision=6)
            with self.assertRaisesRegex(studio.LinkError, "Missing edit confirmation"):
                link.call("remove_artwork", dict(revision=5, group="art_a"))
            current.update(supportsArtwork=False)
            link.call("get_context", {})
            with self.assertRaisesRegex(studio.LinkError, "does not advertise"):
                link.call("add_artwork", dict(revision=5, kind="solid", content=""))

    def test_move_row(self):
        args = dict(group="cam", content="folder_a", mode="after", revision=5)
        with contextlib.closing(studio.Link(self.root)) as link:
            with self.assertRaises(studio.LinkError):
                link.call("move_row", args)
            self.responses["get_context"] = dict(supportsMoveRow=True, scene="intro")
            link.call("get_context", {})
            with self.assertRaises(studio.LinkError):
                link.call("move_row", dict(args, revision=4))
            for invalid in [dict(args, mode="inside"), dict(args, scene="chorus"),
                            dict(args, group="folder_a"), dict(args, content="")]:
                with self.assertRaises(ValueError):
                    link.call("move_row", invalid)
            self.assertEqual(self.commands, [{"op":"get_context"}])
            self.responses["move_row"] = dict(group="cam", revision=6)
            self.assertEqual(link.call("move_row", args)["revision"], 6)
            self.assertEqual(self.commands[-1], dict(args, op="move_row", scene="intro"))
            with self.assertRaises(studio.LinkError):
                link.call("move_row", args)
            self.responses["get_context"].update(revision=6, scene="chorus")
            link.call("get_context", {})
            # Adjacent placement is a successful no-op.
            self.responses["move_row"].update(group="folder_a")
            reverse = dict(group="folder_a", content="cam", mode="before", revision=6)
            self.assertEqual(link.call("move_row", reverse)["revision"], 6)
            self.assertEqual(self.commands[-1], dict(reverse, op="move_row", scene="chorus"))
            link.call("get_context", {})
            self.responses["move_row"] = dict(ok=False, revision=6, error="Scene changed.")
            self.assertFalse(link.call("move_row", reverse)["ok"])

    def test_camera_guard_and_confirmation(self):
        with contextlib.closing(studio.Link(self.root)) as link:
            # Old builds still support other tools, but cannot receive structural writes.
            link.call("get_context", {})
            add = dict(revision=5, group="out", content="ViewColor")
            for name in studio.STRUCTURE_EDITS:
                with self.assertRaisesRegex(studio.LinkError, "does not advertise"):
                    args = dict(revision=5, group="id")
                    if name == "move_row":
                        args.update(content="cam", mode="after")
                    if name == "apply_grade":
                        args.update(source="neutral",frame=0)
                    if name == "edit_beats":
                        args.update(action="bake")
                    if name == "add_artwork":
                        args = dict(revision=5, kind="solid", content="")
                    link.call(name, add if name == "add_effect" else args)
            self.responses["get_context"] = dict(effectTypes=["ViewColor"], targets=["out"],
                feeds=["out", "cam"], supportsCameraFeeds=True, cameraSources=["cam"])
            link.call("get_context", {})
            for name, args in [
                ("add_effect", dict(add, content="custom.shader")),
                ("add_effect", dict(add, group="other")),
                ("add_camera_feed", dict(revision=5, group="other")),
            ]:
                with self.assertRaises(ValueError):
                    link.call(name, args)
            self.assertEqual(self.commands, [{"op":"get_context"}] * 2)
            # Revisions or scene membership can change in the editor after a read.
            self.responses["add_effect"] = dict(ok=False, revision=6, error="Project changed.")
            self.assertFalse(link.call("add_effect", add)["ok"])
            with self.assertRaises(studio.LinkError):
                link.call("add_effect", add)
            # A generic success from an incompatible app cannot confirm an edit.
            for response in [dict(revision=5, group="fx"), dict(revision=6), dict(revision=6, group="other")]:
                self.responses["remove_effect"] = response
                link.call("get_context", {})
                with self.assertRaisesRegex(studio.LinkError, "Missing edit confirmation"):
                    link.call("remove_effect", dict(group="fx", revision=5))

    def test_bounded_inputs(self):
        with contextlib.closing(studio.Link(self.root)) as link:
            link.call("get_context", {})
            for path in ["../cut.json", "file.txt", "c:/cut.json", r"\\host\cut.json",
                         "/cut.json", ".mvstudio-link/x.json", "f:ads.json", "missing.json"]:
                with self.assertRaises(ValueError):
                    link.call("import_timeline", dict(revision=5, path=path))
            for name, args in [
                ("render_range", dict(revision=5, first=5, last=4, width=960)),
                ("render_range", dict(revision=5, first=0, last=720, width=1920)),
                ("preview_frame", dict(revision=5, frame=1, width=1920.0)),
                ("preview_frame", dict(revision=5, frame=1, width=720)),
                ("set_layer", dict(revision=5, layer="a", enabled=0)),
                ("add_effect", dict(revision=5, group="out")),
                ("add_effect", dict(revision=5, group="out", content=" ")),
                ("remove_effect", dict(revision=5, group="fx", content="ViewColor")),
                ("add_camera_feed", dict(group="cam")),
                ("remove_camera_feed", dict(revision=True, group="feed")),
                ("find_controls", dict(content="", frame=23)),
                ("list_instances", dict(channel="note.text", first=-1)),
                ("list_instances", dict(channel="note.text", first=0, group="notes")),
                ("open_scene", dict(scene="verse")),
                ("preview_cache", dict(revision=5, action="flush_all_projects")),
                ("set_preview", dict(revision=5, mode="always")),
                ("capture_workspace", dict(revision=5, path="other.png")),
                ("propose_text", dict(revision=5, title="Teks", channel="a",content="x"*513)),
                ("open_view", dict(frame=0, view="other")),
                ("open_view", dict(frame=720, view="shot")),
                ("apply_draft", dict(revision=5, action="execute")),
                ("save_project", dict(revision=5, path="elsewhere.json")),
            ]:
                with self.assertRaises(ValueError):
                    link.call(name, args)
            link.context_at -= link.CONTEXT_MAX_AGE
            with self.assertRaises(studio.LinkError):
                link.call("save_project", dict(revision=5))
        self.assertEqual(self.commands, [{"op":"get_context"}])

    def test_one_writer_with_probes_and_restart(self):
        with contextlib.closing(studio.Link(self.root)) as a, contextlib.closing(studio.Link(self.root)) as b:
            a.call("get_context", {})
            a.call("save_project", dict(revision=5))
            probe = subprocess.run([sys.executable, "-B", studio.__file__, "--project", str(self.root), "--check"],
                                   capture_output=True, timeout=10, check=True)
            self.assertEqual(len(probe.stdout.splitlines()), 2)
            self.assertTrue((self.dir / (self.token + ".alive")).exists())
            b.call("get_context", {})
            with self.assertRaisesRegex(studio.LinkError, "writer lease"):
                b.call("save_project", dict(revision=5))
            a.close()
            b.call("get_context", {})
            b.call("save_project", dict(revision=5))
            self.assertEqual(sum(c["op"] == "save_project" for c in self.commands), 2)

    def test_session_rotation_and_idle_release(self):
        with contextlib.closing(studio.Link(self.root)) as a, contextlib.closing(studio.Link(self.root)) as b:
            a.call("get_context", {})
            self.token = uuid4().hex
            (self.dir / "session").write_text(self.token)
            with self.assertRaises(studio.LinkError):
                a.call("open_view", dict(view="timeline", frame=27))
            a.call("get_context", {})
            a.WRITER_IDLE = .1
            a.call("open_view", dict(view="timeline", frame=27))
            end = time.monotonic() + 3
            while a.writer is not None and time.monotonic() < end:
                time.sleep(.025)
            self.assertIsNone(a.writer)
            b.call("get_context", {})
            b.call("open_view", dict(view="shot", frame=110))
            self.assertEqual([c["frame"] for c in self.commands if c["op"] == "open_view"], [27, 110])

    def test_stdio_restart_after_writer_exit(self):
        # Abruptly exiting the helper must release both OS locks, even when
        # the Python finally blocks never run and a .writer file remains.
        code = ("import os,sys; sys.path.insert(0,os.getcwd()); import rekala_mcp as m; c=m.Link(sys.argv[1]); "
                "c.call('get_context',{}); c.call('save_project',{'revision':5}); os._exit(0)")
        subprocess.run([sys.executable, "-B", "-c", code, str(self.root)], cwd=Path(__file__).parent,
                       capture_output=True, timeout=10, check=True)
        with contextlib.closing(studio.Link(self.root)) as replacement:
            replacement.call("get_context", {})
            replacement.call("save_project", dict(revision=5))
        self.assertEqual(sum(c["op"] == "save_project" for c in self.commands), 2)


class AuthoringProtocolTests(unittest.TestCase):
    def test_client_lifecycle_and_guidance(self):
        for version in studio._INITIALIZE:
            answer=studio.rpc(None,dict(jsonrpc="2.0",id=0,method="initialize",params=dict(protocolVersion=version)))["result"]
            self.assertEqual(version,answer["protocolVersion"])
            self.assertIn("creative",answer["instructions"])
        self.assertEqual(studio.rpc(None,dict(jsonrpc="2.0",id=0,method="initialize",params={}))["result"]["protocolVersion"],"2025-11-25")
        self.assertIsNone(studio.rpc(None,dict(jsonrpc="2.0",method="notifications/initialized")))
    def test_discovery(self):
        prefix=studio._NAMESPACE
        params={"_meta":{prefix+"protocolVersion":studio._CURRENT,prefix+"clientCapabilities":{}}}
        def run(method):
            return studio.rpc(None,dict(jsonrpc="2.0",method=method,id=1,params=params))
        r=run("server/discover")["result"]
        self.assertIn(studio._CURRENT,r["supportedVersions"])
        self.assertEqual("complete",r["resultType"])
        self.assertIn(prefix+"serverInfo",run("tools/list")["result"]["_meta"])
        params["_meta"][prefix+"protocolVersion"]="9000-01-01"
        self.assertEqual(-32022,run("server/discover")["error"]["code"])
        params.clear()
        self.assertEqual(-32602,run("server/discover")["error"]["code"])
    def test_schema_consistency(self):
        def check(schema):
            for item in schema.get("enum",[]):
                self.assertIsInstance(item,{"integer":int,"string":str,"number":(int,float),"boolean":bool}[schema["type"]])
            for p in schema.get("properties",{}).values():check(p)
            if "items" in schema:check(schema["items"])
        for tool in studio.tools:check(tool["inputSchema"])
    def test_scene_tools(self):
        by_name={t["name"]:t for t in studio.tools}
        for op in ("list_scene_sources","list_scenes","list_controls"):
            self.assertTrue(by_name[op]["annotations"]["readOnlyHint"])
        for op,arguments in (
            ("edit_scene",dict(revision=1,action="resize",duration=31)),
            ("edit_clips",dict(revision=2,frame=0,action="insert",start=31,source="id")),
            ("edit_clips",dict(revision=2,frame=36,action="split_selected",members=["id","other"])),
            ("edit_clips",dict(revision=2,frame=36,action="trim_start",members=["id","other"],offset=-7)),
            ("edit_clips",dict(revision=2,frame=36,action="trim_end",members=["id","other"])),
            ("edit_scene_source",dict(revision=3,action="duration",source="id",duration=74)),
            ("edit_scene_layer",dict(revision=3,frame=0,action="place",source="exterior",start=21,sourceIn=45,duration=130)),
            ("edit_scene_source",dict(revision=4,action="canvas",source="exterior",width=1080,height=1920)),
            ("list_controls",dict(frame=0,mode="summary")),
            ("render_range",dict(revision=3,first=0,last=74,width=1920,fps=30))):
            studio.validate(arguments,by_name[op]["inputSchema"])


if __name__ == "__main__":
    if sys.argv[1:] == ["--contract"]:
        # Read by the Rust integration test. Derive from the actual advertised
        # tools, including annotations, without opening a project or a session.
        print(json.dumps({
            "version": studio._INFO["version"],
            "tools": {t["name"]: t["annotations"]["readOnlyHint"] for t in studio.tools},
            "audio": sorted(set(studio.AUDIO)),
            "video": sorted(set(studio.VIDEO)),
            "media": sorted(set(studio.MEDIA)),
        }))
    else:
        unittest.main()
