# Author a whole film from code

Use this workflow when an artist asks you to make a complete video or revise a sequence of shots. The artist can watch the first cut before giving notes. You can do your own preview, correction and delivery without a human reviewing each shot.

## Write the production in the artist's folder

1. Check [the connection](connection.md). Confirm the exact folder, project ID and revision with `get_context`. For an empty project launch the player with `-newProject` and `-connect` or use **File → New project**. The form appends the name to the parent location. Pass the complete folder to the CLI. Keep the window visible when the artist is working alongside you.
2. Put your own source files, shot modules, asset builders and cue data under `Source/` inside the project. Match the structure to the idea. For example, one file can generate a 3D set, another can solve a performer's poses, and a third can turn a vocal score into lettering and cuts. Use any authoring tools available to you. Python outside Studio has all its usual capabilities.
3. Listen to the recording and inspect supplied art. Decide which moments deserve a different angle, location, lighting treatment, motion language or silence. Test a difficult moment early. Then build the entire commissioned cut. A working test shot is a starting point.
4. Use `read_project`. Write a Python function that returns the scene and asset data below. Loops, math, measured motion, generated geometry, typography and original GPU shaders are all available. Use `compose_project(action="apply")` for a first cut that the artist has asked you to build. Studio validates the whole edit and gives the artist one Undo.
5. Inspect the rendered pictures and the sound. Correct the project by stable ID. Save the authorized work with `save_project`. Watch transitions in motion, particularly when two correct stills hide an awkward cut. If the artist asked for a preview first, leave the last proposal pending.

Keep project Python extensions separate from the authoring program. An authoring program talks to Studio through MCP. Its output remains editable when it exits. A runtime Python extension runs inside the artist's workflow each session and needs their approval. Never grant that approval yourself. A Rekala Look runs on the GPU.

## Keep the artist in the loop

On a fresh project the artist can be looking at a blank canvas while you are already reviewing the performance. A staged edit leaves the live timeline alone. Discarding it removes the chance to open the comparison. Tell the artist which project to look at and whether a picture is a pose test or part of the cut.

- For a temporary study, save a useful review sheet under `Review/` and show it in the conversation. Keep rig tests, color charts and scratch layers out of the cut.
- For a commissioned first cut, apply the first real passage when it works. Keep the music in the parent once. Keep stable IDs from `created` and continue with sparse edits for the other shots. One brief can lead to several edits, with a separate Undo for each. If the artist asked for one atomic edit or a preview first, keep the work staged and show the review sheets instead.
- Before navigating, read `get_context`. If this is your new project and the artist has left it on a blank starting frame, use `open_view(view="canvas", frame=tick)` on a populated part of the main cut. Wait for a live picture at that tick and revision. Use `capture_workspace` to check what is actually visible. Do not keep switching scenes while someone is editing.

## Use one clock for the performance

Mark actual word onsets, holds, silences and contacts in absolute song time. Derive beats from the absolute origin to avoid drift. At 132 BPM, repeatedly adding 27 ticks drifts almost half a second in 100 beats. Use `beat(i,132,origin)` or measured cues. The edit clock is always **60 ticks per second**. Output fps only changes the video samples.

- Let one accent drive a camera cut, the hand reaching a prop, a light pulse and the second half of a line. Offset individual events on purpose. Check the sound and images on both sides.
- Use separate motion and vocal clocks for a speed change. A held vowel continues on the song clock even if the body and camera slow down. Pin consonants, eyelid closures, changes of grip and fast attacks before reducing a track.
- Place a full song once in the main scene as an audio layer with `audio.guide=true`. Put each linked shot on a scene layer. For a placement starting at `a`, `sourceTick = parentTick - a + sourceIn`. Repeat this conversion down the placement path. A source ID reviews the isolated source. Its placement path gives you the parent clock and audible mix.
- Use one object with repeated visibility keys whenever it reappears. Build multiple camera rows for independent lenses and angle changes. Animate `enabled` for camera cuts. For an object that can be trimmed, use `start` and `duration`. A shot of length 60 has ticks 0 through 59. Keep a single continuous curve through any beat that should have no cut.

## Share 3D objects across shots

Use the project's `sets` array for a [reusable 3D Set](sets.md). Put a `kind="set"` layer in each shot and refer to the shared source by ID or `@alias`. `studio.edit` accepts a `sets` argument alongside `scenes`. To keep cameras, canvas and sound together in a reusable framed shot, use a scene.

## Discover the real controls

Call `read_project(kind="camera")` to see an example, exact key names, defaults, units, options and timing rules before adding a camera. `read_project(kind="model",asset=id,query="mouth")` finds matching pose channels on a cataloged model. Use `limit` up to 128 and pass `next` as `offset` until it is -1. For a material, add `material=id`. For an effect, supply its actual effect ID as `kind`. Look for `timing.gate` and `timing.trim`. This lookup leaves the live edit and any pending proposal alone.

For the contents of an existing project choose a read size.

| Question | Read |
| --- | --- |
| Where are my sources and assets? | `read_project()` returns an index, the main ID and a small editable document. |
| What is linked and animated? | `read_project(mode="structure")` or `scene_overview(source="main",mode="outline")`. |
| What is the animation? | `read_project(mode="compact")`. For a large response, use the local export below. Summarize by scene, control or time. Avoid pasting the whole file into chat. |
| What does this layer expose? | `read_scene(source=id,group=layerId,mode="schema")`. Use the labels to find a particular joint or parameter. |
| What will the viewer see? | Use `review_scene` and `review_audio`. The document alone cannot answer this. |

To save a large document, get a fresh `revision` from `get_context`, then call `export_document(scope="project", mode="compact", revision=revision)`. This writes two new files under `Scene Edits/`, even for a draft. They may sync with the project. The relative `path` points to the editable JSON. The relative `metadataPath` holds the index, assets or control notes. The Python helper `session.read("compact", file=True)` requests that export and loads both files automatically. Only the editable document is sent to `compose_project`. If a document exceeds 16 MiB, work per source or group.

## Make the first edit

Keep `version` and `base` exactly as returned in `read_project().document`. The following JSON is the **body** to merge into those two fields. Send `revision`, `action` and `document` to `compose_project`. This example needs no media files.

```json
{
  "format": {"width": 1920, "height": 1080, "fps": 30},
  "scenes": [
    {
      "new": "film", "name": "Pair", "duration": 240,
      "layers": [
        {"new": "front", "kind": "scene", "source": "@stage", "duration": 120},
        {"new": "reprise", "kind": "scene", "source": "@stage", "start": 120, "duration": 120,
         "values": {"scale": 1.18}}
      ],
      "transitions": [{"from": "@front", "to": "@reprise", "kind": "mix", "duration": 12}]
    },
    {
      "new": "stage", "name": "Orbit", "duration": 120,
      "layers": [
        {"new": "title", "kind": "text", "text": "ORBIT",
         "values": {"y": -0.49, "width": 2.4, "height": 0.32, "weight": 900},
         "keys": {"visible": [[0, false], [8, true], [67, false], [85, true]]}},
        {"new": "lens", "kind": "camera",
         "keys": {"fov": [[0, 54, [0.25, 0.1, 0.25, 1]], [119, 42]]}},
        {"new": "key", "kind": "directional", "values": {"rx": 42, "ry": -25}},
        {"new": "orb", "kind": "sphere", "values": {"y": 0.82, "r": 1, "g": 0.24, "b": 0.08},
         "keys": {"x": [[0, -1], [55, 1], [119, -1]]}}
      ],
      "effects": [{"new": "print", "kind": "grain", "values": {"scope": "@lens", "strength": 0.08}}]
    }
  ]
}
```

- The first new Scene in an empty project becomes the main scene. Other Scenes go into the Scenes library. [Sets](sets.md) go into the Sets library even when created before any Scene. To include it, add a `kind="scene"` layer with its `source` in the parent. Define parents and children in any order. Cycles and placements beyond the child length fail validation.
- Use `new` without the @ when declaring a name. `@stage` in `source` means a scene in this request. Object names such as `@lens` are local to one source. `@output` refers to that source's Scene Output. `layers` run front to back. Omitted fields, layers and scenes stay as they were. Use the explicit `remove` list to delete layers. Supplying `folders`, `order` or `transitions` replaces the corresponding list.
- For files add a top-level `"assets":{"song":"Source/mix.wav","room":"Source/room.glb","ink":"Source/ink.rekalalook"}`. Bind `"asset":"@room"` to a model, `"asset":"@song"` to audio and `"kind":"@ink"` to an effect look. A material look uses `"material":"@ink"` on an appropriate surface. A font uses `font`. Use file types and entry points that match each slot. Never put paths in `asset` itself.
- Use project-relative paths without symlinks or parent traversal. A project document uses files under the project root in place. For a large video, use `import_asset(background=true)` first. Reuse existing asset IDs, including external videos. Check [media status](video.md#resolve-media-issues) before planning a replacement. The normal importer may leave cached or copied media files on disk after a preview, rejected edit or Undo. The project library and timeline only change on apply.
- Read `created.sources["@stage"]` and `created.layers[sourceId]["@orb"]` for stable IDs. Store them alongside your generator. Very large replies omit these maps. Use a structure read to recover IDs. Use `source:"main"` or the source ID and each object's `id` for subsequent edits. Running the same `new` rows twice creates additional objects.

## Generate a performance

The optional [session helper](../scripts/author.py) uses public stdio tools and writes a large document as a new JSON file automatically. Use `runtime=` with the trusted player's Runtime folder or rely on the project registration. Put the skill's scripts directory on the authoring process's import path. The [score helper](../scripts/score.py) accepts arbitrary Python functions.

```python
from math import pi, sin
from score import beat, sample, switches
from author import Session

# A steady camera, a light accent and a moving prop share a measured beat.
a, attack, b = (beat(i, 132) for i in (4, 6, 8))

def motion(t):
    u = (t - a) / (b - a)
    return {"x": 1.15 * sin(2*pi*u), "ry": 240*u, "y": .73 + .14*sin(4*pi*u)}

prop = dict(new="token", kind="cube", name="Token",
            **sample(a, b, motion, {"x":.002, "y":.002, "ry":.2}, keep=[attack]))
light = dict(new="sun", kind="directional",
             keys={"intensity":[[0,.7],[attack-a-1,.7],[attack-a,1.6],[attack-a+8,.7]]})
camera = dict(new="camera",kind="camera")
shot = dict(new="study", name="Accent", duration=b-a, layers=[camera, light, prop])

# project and runtime are verified absolute folder paths.
with Session(project, runtime=runtime) as studio:
    read = studio.read()
    if read["index"] or read.get("pending"):
        raise ValueError("This example needs an empty timeline.")
    result = studio.edit(read, action="apply", scenes=[shot])
    image = studio.inspect(result, frames=[1,attack-a-1,attack-a,b-a-1])
    print(image["output"])
    # Inspect or copy this temporary JPEG while connected.
```

Use `sample` for a camera path, IK solution, procedural drift or a measured envelope. It evaluates the function once per source tick and emits ordinary linear tracks. Set an error tolerance in each control's units. Inspect the result at delivery resolution. For continuous rotation, unwrap angles before reducing them. For abrupt handoffs, split the move into sections or key a hold. Use `switches([(0,8),(30,42)],length=60)` for a returning switch. Send booleans for a toggle. Use named eases or custom Béziers for a few expressive poses. See [key and media fields](documents.md).

## Run the complete example

[Side A](../examples/side_a/direct.py) uses [parametric models](../examples/side_a/deck.py) and an [original instrumental](../examples/side_a/cut.py). It creates one main edit and five source scenes. Test it in a **new disposable project** with no imported assets. The bundled interpreter includes NumPy. In PowerShell, after setting the paths in [connection](connection.md), set `$skill` to the folder containing this skill's SKILL.md.

```powershell
& $python -I -B (Join-Path $skill 'examples/side_a/direct.py') $project --runtime $runtime --action apply
```

The script leaves the edit in memory. Inspect the JPEG sheets and the first six seconds of audio in the printed Review folder, then save a result you want to keep. The `Bindings.json` file in that review folder maps the original aliases to the generated scene, asset and layer IDs. Read the current project and check those IDs before revising an object. IDs from a discarded proposal no longer resolve. In preview mode, pass `--action preview` instead. The script prints the proposal ID. For the next artist, use your own score and set. The important pattern is that the record, arm, lights, camera switches, title, graphics, clock and audio stay editable.

## Direct a new effect

For a treatment the catalog can't produce, [make a Rekala Look](materials.md). Keep its shader and recipe with the project. Compile it, then declare it once in `assets`, for example `{"ink":"Source/Newsprint.rekalalook"}`. The SDK's Newsprint effect has controls named `mix`, `frequency` and `angle`. The following row in the scene's `effects` array animates a print pass on a flat layer named `@left`.

```js
{"new":"dots","kind":"@ink","values":{"scope":"@left","param_frequency":18},
 "keys":{"param_mix":[[0,0],[18,1]],"param_angle":[[0,-15],[23,25]]}}
```

Use `@output` to print the entire picture, or point `scope` at one camera. For a different look, read the actual parameter names with `read_project(kind=effectAssetId)`. If the import is staged, include its proposal ID. Check the affected layer, a neighbor that should stay clean, and a decoded export frame.

## Review and correct

For a full export, [check the encoded movie](video.md#check-the-encoded-movie). A matching soundtrack tells you that the mix landed correctly. Look and listen to judge whether the artist's mouth, typography and cuts land with it.

- Inspect the first result even if the tool reports success. Send the returned `review` object to `reviewTool`. For a Scene this is `review_scene`. For a Set use `review_set`. Choose exact ticks around every important event. Review children in their parent context. Listen with `review_audio` over the same placements. For a finale or a complex cut, check a short real-time render when permitted. Look at the decoded output, including the held frame before and after the cut.
- In your authoring program, `studio.inspect(result, frames=[...])` returns `output`. `studio.listen(result, first, last)` returns `path`. Copy temporary review files before closing the connection if you need to open them later. Check no more than 480 ticks at a time for audio.
- A direct edit returns `applied=true`. Read again before revising. For example, send just `scenes=[{"source":sourceId,"layers":[{"id":id,"keys":{"x":[[0,0],[50,.7]]}}]}]`. A supplied track replaces all of its keys. Preserve artist changes you did not author. To remove every key give `keys.x=[]` and `values.x` for the resulting constant. Check `unchanged` before looking for a new review request.
- To try an alternative without changing the live timeline, use `action="preview"`. The editor keeps one proposal. Check `get_context.proposalScope`. Pass its ID to `read_project` for staged data, to `read_scene` for a particular staged source, and to both review tools. To correct it, use its ID on the fresh read and on `compose_project`. Each successful correction supplies a new ID. An unchanged correction leaves the same proposal pending. Returning to the live state clears it.
- To finish an existing preview send only `revision`, `proposal` and `action="apply"` or `"discard"` to `compose_project`. In Python use `studio.finish(result,action="apply")`. The artist can open **Edit → Review project proposal** if they want to compare. No window needs to open for the agent to work. A separate scene proposal uses `apply_scene`.
- For an error such as `scenes[2].layers[0].values.fov`, repair that path in the generator. Use `read_project(kind="camera")` for the actual bounds. Check the revision again. A human edit, expired token or timeout requires inspecting the current state before doing anything further. Never transplant an old edit onto a fresh base blindly.
- For a large film, generate files and process them locally. Studio accepts up to 16 MiB per project JSON file. Stage the overview and linked shots together, then add dense curves in smaller batches if needed. Each application has its own Undo. Use actual asset IDs and preserve generated source files so the artist can revisit a motion or look later.
