# Reusable materials and mesh slots

Check `get_context.supportsSurfaceMaterials` and `tools/list` on the connected editor. This workflow requires Rekala Studio 0.10 with `inspect_materials`. If either is missing, check that the app and server match. The earlier Unity player uses its own model and shader workflow.

Use one `compose_project` document for related media, materials, assignments and animation. A **Surface Rekala Look** (`.rekalalook`) defines how a mesh is shaded and which controls appear in the Inspector. A **material** (`.rekalamat`) chooses that shader and sets shared input values. A **slot** is a named part of a mesh. Any number of slots can share a material. Each placement can override textures or animate the shader's controls for one slot.

## Inspect before writing

Use `inspect_materials` with one selector per call. Keep the project and proposal consistent throughout the edit.

| Request | Read |
| --- | --- |
| `{}` | Built-in shader IDs, available models, shaders and reusable materials. |
| `{"path":"Source/Signal/Player.glb"}` | Slot IDs and names, original factors, images and UV sets before import. Works for GLB and VRM. Import FBX first. |
| `{"asset":"MODEL_ID"}` | Slot definitions on an imported model. Prefer stable IDs such as `slot0`. An exact, unique slot name also works. |
| `{"path":"Source/Signal/Signal.rekalalook"}` or `{"shader":"toon"}` | `inputs.textures` and `inputs.parameters` with IDs, semantic roles, defaults, descriptions, types, options and ranges. |
| `{"group":"LAYER_ID","slot":"Clothing","frame":22}` | Original binding plus the resolved texture IDs and values, local controls, channel IDs, key counts and locks at the given source tick. Omit `slot` to see all slots. |
| `{"material":"MATERIAL_ID"}` | Shader, shared settings, stored shader IDs and all uses by source, layer and slot. Check this before a shared edit. |

For a proposal add `proposal` to each request. Use `limit` and `offset` for a long list. Continue at the returned `next` while it is nonnegative. IDs and filenames in these examples belong to the example project. Discover the IDs for the actual project.

## Build a working example

Connect an empty, saved project and stop playback. From the skill directory, run the following with Python 3.11 or later. The project folder must match your live MCP session. If you use a registered project endpoint, omit `--runtime` and its argument.

```powershell
$project = Read-Host 'Full path to the open project folder'
$runtime = Read-Host 'Full path to the Rekala Studio Runtime folder'
python -I -B examples/materials/preview.py "$project" --runtime "$runtime"
```

The [example program](../examples/materials/preview.py) creates original geometry, images and a shader under `Source/Signal`. It reads the model slots and shader inputs, then sends [this complete project body](../examples/materials/pair.json) through `Session.edit`. The helper supplies `version` and `base` from the read and sends the current revision. When using MCP directly, merge the body with those two fields from `read_project().document`. Pass that document, the read's `revision` and `action="preview"` to `compose_project`.

Open the returned review image. The left jacket should be coral with a bright print at ticks 22 and 60. The right jacket should stay turquoise. At tick 0 the left print should be dark. Verify the camera frames the pair, then inspect the Set with `review_set` if you need another angle. The default run leaves a proposal, and the input files stay in the project. Use `--apply` on the first run for an authorized live build. Save the applied project to write the material files. Do not rerun the generator on a populated project.

### How the document works

1. Under `assets`, give each input file an alias and a project-relative path. A generated image or custom shader can be included in the same transaction as the model.
2. Under `materials`, define each reusable material once. Use `new` for a unique alias, `name` for its Inspector label, and `shader` for `lit`, `toon`, `unlit`, a project shader ID or an earlier asset alias like `@vinyl`. Bind images under `textures` and static values under `values`. Reuse an existing material ID directly. To edit all users, put `id` in the definition instead of `new`.
3. In each model layer, key `materials` by slot ID or unique name. Leave unrelated slots out. A string assigns the shared material. An object can also contain local `textures`, `values`, `keys` and `curves`. Keys are on the owning Scene or Set timeline at 60 ticks per second. Color keys take arrays of three or four channels as declared.
4. Reuse `created.assets`, `created.materials`, `created.sources` and `created.layers[sourceId]` from the result. Their keys start with `@`. Later edits use the resulting stable IDs, not aliases from a previous request.

For example, this is the slot binding on the first performer in the runnable example. The second performer uses just `"Clothing":"@hoodie"`.

```json
{
  "Clothing": {
    "material": "@hoodie",
    "textures": {"fabric": "@coral"},
    "keys": {"emission": [[0,0],[22,1.2],[42,0.2],[60,1.4],[96,0],[120,0]]}
  }
}
```

Check the proposal before committing. The following snippet continues from `result` returned by the example's `build(studio)`, with the same `Session` open.

```python
ids = result["created"]
token = result["proposal"]
source = ids["sources"]["@duo"]
first = ids["layers"][source]["@first"]
jacket = ids["materials"]["@hoodie"]
assert studio.materials(material=jacket, proposal=token)["total"] == 2
slot = studio.materials(group=first, slot="Clothing", frame=22, proposal=token)["slots"][0]
assert slot["resolvedTextures"]["fabric"] == ids["assets"]["@coral"]
assert slot["overrides"]["emission"][0]["keys"] == 6
picture = studio.inspect_set(result, source=source, frames=[0,22],
                             eye=[2.8,1.8,-5.9], aim=[0,1,0], fov=25)
print(picture["output"])
```

Open the image. To revise the preview, use `studio.read("full", proposal=token)` and send a small document against that read. For example, pass `materials=[{"id":jacket,"values":{"shine":0.14}}]` with `action="preview"` to `studio.edit`. Review the new result. To commit use `studio.finish(latest, action="apply")` or `compose_project` with only the latest revision, proposal and action. Use `"discard"` to abandon a preview. Follow the user's instructions on when to apply. A commissioned first cut can go straight to `apply` followed by review.

## Decide what should change

| Intent | Declarative edit | Inspector |
| --- | --- | --- |
| Change every use | Top-level `materials` entry with `id` and only the changed fields | Assets → select the material, or **Edit shared** in Materials |
| Change a single map or animate one part | Patch the chosen layer's `materials` entry. On a bound slot omit `material` to keep the current assignment. | Model → Materials → select slot → change a texture or choose **Override property** and key the value |
| Give one slot a separate material | Define `{"new":"solo","copy":"MATERIAL_ID"}` and assign `"@solo"` to that slot in the same document | **Make independent** |
| Restore one input | Use `null` at the individual texture or value ID. Resetting a value also removes its local keys. | Reset next to that input |
| Restore the imported surface | Set the entire slot entry to `null`. This removes the binding and its overrides. | Choose **Original** |

For one isolated change, `edit_material` also accepts `action`, the current `revision` and optional `preview:true`. Choose `create` with a name, `edit_shared` with a material ID, `assign` with group + slot + material, or `independent`, `override` or `reset` with group + slot. Use `patch` for the fields being changed. Finish even a small material preview through `compose_project`. Never write the project's saved `.rekalamat` files directly. Use `.rekalapackage` for transfers that need referenced images, shader sources and inactive maps.

## Author a Surface Rekala Look

Start from the [tested WGSL source](../examples/materials/Signal.rekalalook). The first line is `// rekala: ` followed by a single JSON object with `kind:"surface"`, `textures` and `parameters`. Set `timeDependent` to false for a shader driven entirely by user controls and lights. Use stable IDs, concise labels, useful descriptions, defaults and ranges. Independent textures can represent masks, layers or any other maps your shader samples. Declare zero to eight texture inputs. Up to 128 scalar parameter channels are available. A color consumes three or four.

- Use `role` to match a custom input to `baseColorTexture`, `normalTexture`, `metallicRoughnessTexture`, `emissiveTexture` or `occlusionTexture`. Shaders can use any set of map names. Keep the map and `baseColorFactor` separate. Provide a nonzero light color if you expect emission strength to be visible. Imported models can have a black `emissiveFactor`.
- A texture defaults to `source` for the glTF roles. Other defaults are `white`, `black`, `transparent` and `flatNormal`. A local binding of `source` requests the model's map even if the shared material chose an image. A local `null` restores inheritance from the material.
- In `fn shade(v:Surface)->vec4f`, `sample_fabric(v)` reads the map with its assigned UVs. Use `tex_fabric(uv)` for explicit coordinates and `uv_fabric(v)` to retrieve them. Use the declared ID in place of `fabric`. Only UV0 and UV1 are available. Read a number with `param_shine()` and a color with `param_tint()`. Return `rgba(rgb,alpha)` for premultiplied output.
- When switching shaders, compatible controls follow their ID first, then a unique semantic role. Unmatched settings and keys stay with the old shader for switching back. Inspect the result after a switch. A control that is present in the schema still needs to contribute to the shader output.
- Use `edit_asset(action="reload",asset=shader_id)` after changing an existing source. Reload updates inherited labels, defaults and ranges. Keep the same input IDs. A unique compatible role also lets you rename an ID. Rekala Studio checks active and stored overrides. If a changed input would lose a texture or a key, correct the declaration or import a separate shader. Locked overrides must be unlocked before resetting them.
- Prefer a new project-relative source path for a different shader. Keep the source and reference textures in the project. Verify an assignment on the actual model before reusing it across shots.
