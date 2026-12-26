# Declarative editing over MCP

Use declarative editing by default. Read the current project, Scene or Set in JSON format. Describe the intended changes in a version 2 document and send related edits together. Rekala Studio validates the document and creates editable layers, keys, materials and links. You can generate the JSON in any language. The artist can edit the result without running your authoring program.

Choose the scope for the entire request. For example, moving one keyframe is a small adjustment. Retiming a whole camera move calls for a Scene document, even if every keyframe is on one track. Fix validation errors in the document. Use a separate editing tool only for a small adjustment or a step the document cannot express. After a separate write, read the updated state before composing further edits.

To bend a layer, include `pins` beside its `values` and `keys`. See [Puppet pins](puppet.md) for a complete layer, bind coordinates and channel names. To bring an existing Scene or Set into another project with its media, [use a package](packages.md) and read the destination IDs before composing.

## Shared materials and mesh slots

Check `get_context.supportsSurfaceMaterials`. For a model's slots, read [the material workflow](surfaces.md) and use `inspect_materials` to discover the actual slots, maps and shader inputs. Include the `materials` definitions, assets, Scenes and Sets together in `compose_project`. Most texture swaps need only a slot override. For custom shading, author a Surface Rekala Look with named inputs and keep the artist's values in a material. The [working project body](../examples/materials/pair.json) uses both a shared material and per-slot keys.

## Pick the scope

| Goal | Read | Change and finish |
| --- | --- | --- |
| Start a project, add media or edit several Scenes and Sets together | `read_project` | `compose_project` with `action="apply"` or `"preview"`. Finish a preview with `compose_project`. |
| Edit one Scene or Set | `read_scene(source=id)` | `propose_scene`, then `apply_scene` to apply or discard. |
| Find controls before creating a layer | `read_project(kind="point")`, or another kind | Use the returned names, ranges, defaults and example. For media or a rig include `asset`. |
| Make one small, isolated correction | `get_context`, `scene_overview`, `review_audio` as needed | Use a focused command or a sparse document. Include the correction in the document if it belongs to a larger edit. |

Scene and Set authoring share the same transaction so you can create a world and place it immediately. A Scene composes an image. A Set contributes objects and lights to its parent's 3D world. The first new **Scene** in a blank project becomes main. A Set can exist before any Scene.

## Try an editable four-second project

Read [duet.json](../examples/duet/duet.json) and [preview.py](../examples/duet/preview.py). Two placements of one bouncing ball alternate for two seconds. A close-up follows for two more. The shared Set animates the ball and a point light. No downloaded assets or project scripts are required.

With a separate blank project open, saved and connected, use the packaged Python or your own MCP client. In PowerShell, set `$studio` to the folder containing the executable, `$skill` to this skill's folder and `$project` to the open project folder.

```powershell
& "$studio\Runtime\python.exe" -I -B -X utf8 "$skill\examples\duet\preview.py" $project --runtime "$studio\Runtime"
```

Open the printed JPEG. The first two frames show the right ball high, then the left. Ticks 119 and 120 straddle the cut. To keep this sample choose **Edit → Review project proposal** or use the returned proposal through MCP. The example's `--apply` flag puts the cut on the timeline directly and leaves it unsaved. Use this example only in a blank project dedicated to the test.

## Send the edit yourself

1. Verify the linked directory, identity, pending work and revision in `get_context`. Ask for `read_project()`. For existing work request `mode="structure"` for IDs, `"compact"` for animation, `"full"` for all values or `"schema"` for controls. For a large response, filter by source or group first. To save a local JSON copy, use `export_document(scope="project", mode="compact", revision=revision)` with a fresh context. The document and notes persist under `Scene Edits/` and may sync with the project.
2. Build a new object with `version` and `base` copied from `read.document`. Merge in the desired body, for example the contents of `duet.json`. `revision` goes on the tool request. The app owns the project file.
3. Immediately before writing, check `get_context` on the same connection. If the revision or project has changed, read again. For a commissioned first cut send `compose_project(revision=read.revision, action="apply", document=body)`. This is one Undo. For an alternative use `action="preview"`. Large edits can use `path` instead of `document` with UTF-8 JSON inside the project folder. [Session.edit](../scripts/author.py) handles both sizes.
4. Check `unchanged` and `reverted` first. An edit with no changes may have no new preview. Otherwise open the image returned by `result.reviewTool` using `result.review` as its arguments. Include `proposal` on additional reads for a staged version. See [Review the correct picture](#review-the-correct-picture). Check a musical edit with [audio](audio.md) as well.
5. To revise a preview, pass the proposal token on **both** the new read and the new preview request. Inspect the new result. To finish, send only `revision`, `proposal` and `action="apply"` or `"discard"` to `compose_project`. Use `apply_scene` instead for a proposal created with `propose_scene`. A direct apply has no pending step. Recheck, then `save_project` when authorized.

For one new source read `read_scene(source="new")`. Keep its `version`, `base` and `source`. Include `isSet:true` for a Set. Use `propose_scene` with the revision, inspect and call `apply_scene`. Read [single-source edits](documents.md) for a complete correction.

## Describe only what should change

- `assets` maps local names to project-relative files. `scenes` and `sets` list definitions. Use `new` for a new alias, `source` for an existing source ID and `id` for an existing layer. Use `@name` in references within a request. Layer aliases are local to their source. The result's `created` map gives real IDs for later edits.
- `kind="scene"` places a composition. `kind="set"` shares geometry and lights. Each Set placement can have its own transform and `values.phase` in ticks. Put 2D content in a Set on a 3D plane. Put cameras and audio in Scenes. See [Sets](sets.md).
- Time is local to each source. There are 60 ticks per second at every export rate. A layer starting at 120 with duration 60 occupies ticks 120–179. `values` holds static properties. `keys` maps a property to an ordered array of `[tick,value]` or `[tick,value,easing]` entries. A supplied track replaces that whole track. Read it before changing a single key. Omitted properties stay as they are. Inspect the schema for ranges and animation support.
- For custom visuals, use [Rekala Looks](materials.md#author-an-original-look), generated media or focused scripted objects with named controls when native layers cannot express the behavior. Python project code needs the user's session approval. Generating the JSON externally does not install a script.

## Review the correct picture

| Question | Call |
| --- | --- |
| What will the audience see? | `review_scene(source=sceneId, frames=[0,30,59])` |
| What does this Scene look like from above? | `review_scene(source=sceneId, view="3d", frame=0, eye=[0,6,0], aim=[0,0,0], fov=42)` |
| How does the shared Set move in isolation? | `review_set(source=setId, frames=[0,30,59], eye=[0,1.1,-4.2], aim=[0,1.1,0], fov=38)` |

Use IDs from the reply. For Duet inspect `created.sources["@wide"]` for the pair and `created.sources["@bounce"]` for one ball. The main timeline contains two composited Scene clips. Inspect the source that owns the 3D objects. A parent's 3D view cannot look through a flat composition into another world.

Both 3D tools take eye and aim points in the requested world's coordinates, +Y up. Set vertical `fov` and `roll` in degrees. Omit all four to fit the sampled poses. Keep the returned angle for follow-ups. A `baseline` reuses the original viewpoint and ticks. If `proposalScope` is `set` or `scene` use `apply_scene` to finish. A multi-source preview reports `project` even if it recommends `review_set`. Finish it with `compose_project`. For the artist's final framing always check Scene output too. [Review details](review.md).

If validation fails, read the reported path and schema and correct the small part that failed. If the response to a write is lost, inspect context and the current project or proposal before doing anything else. Never replay a creation request blindly. See [project authoring](project.md) for timing generators, reuse, asset paths and revisions.
