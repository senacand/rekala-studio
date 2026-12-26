# Model and stage a location

A request for a 3D environment can start with an empty asset bin. Design a location that serves the song or the lesson. Make a quick camera move through it before polishing details. If the artist supplied illustrations, preserve their character design and build a world for them. Use the brief to decide how much screen time to give the world. Avoid adding a plot or unrelated slogans on the strength of a visual reference alone.

## Reuse a location as a Set

A Set puts real objects and lights in the surrounding world. A camera in the scene can walk through the room, and a lamp in the Set can light a performer outside it. Use a nested scene for an independently framed picture. Folders only organize rows.

In Studio use **Sets → New Set** or select the existing 3D objects and choose **Create Set from selection** from the context menu. Keep the camera in the scene. Drag the Set into each shot or another Set. Select its row to move one placement. Double-click it to edit the shared objects. Check all the shots that use it after a change.

### Build a room and two placements in one edit

Use the version and base from a fresh `read_project`. These are the sections to supply to `compose_project`. The skill's Python helper also accepts `studio.edit(read, action="preview", scenes=shots, sets=rooms)`. Each new source has a project-wide alias. Objects have aliases local to their source.

```json
{
  "scenes": [
    {"new":"wide","name":"Wide","duration":240,"layers":[
      {"new":"lens","kind":"camera"},
      {"new":"left","kind":"set","source":"@alcove","values":{"x":-1.3}},
      {"new":"right","kind":"set","source":"@alcove","values":{"x":1.3,"phase":30}}
    ]}
  ],
  "sets": [
    {"new":"alcove","name":"Lamp and plinth","duration":60,"layers":[
      {"new":"floor","kind":"plane","values":{"sizeX":2.5,"sizeY":3}},
      {"new":"lamp","kind":"point","values":{"y":1.6,"z":-0.8,"intensity":3,"radius":4}},
      {"new":"plinth","kind":"cube","keys":{"x":[[0,-0.2],[30,0.2],[59,-0.2]]}}
    ]}
  ]
}
```

- The Set repeats at the end of its own `duration` in ticks. Edit the Set’s duration to change the cycle for all copies. A placement’s `duration` controls how long that copy stays in its parent.
- Use `phase` (Loop offset) to choose a copy’s first sample. At parent tick 40 the left instance reads tick 40 and the right one reads tick 10. The editor adjusts the offset on a split or left trim so the animation continues.
- Keep walls, props and lighting in separate layers so the artist can change them.
- For a floor without an image, `plane` starts facing up with `rx=90`. Use `sizeX` and `sizeY` for its two side lengths and `lit` to control lighting. Choose `floor` for a slab with thickness.
- A Set has no camera, feed, soundtrack, output effects or canvas. A picture, title, video or nested scene goes on a 3D plane. Keep sound in the parent scene. `preview.values.ambient` changes the working view. The scene supplies ambient light in the shot. Cyclic references are rejected.
- For an existing location, call `edit_scene_layer(action="extract_set", frame=frame, members=ids, name="Room")` on the current timeline. Keep cameras out of the selection and separate any sound first. This preserves the source clock and returns a replacement placement. For a blank Set, `edit_scene_source(action="create_set", name="Room", duration=300)` returns its source ID. Place that source with `edit_scene_layer(action="place_set", source=id, frame=frame)`. Supply the current revision on edits.
- `list_scene_sources` marks definitions with `isSet` and lists their instances. Open an ID with `open_scene`, then check `get_context.editingSet`. `read_project` separates `scenes` and `sets`. Use `read_scene(source=id)` to edit the definition, or edit the placement in its parent's document. A new single-source document can use `source="new"` and `isSet=true`.
- Inspect the shared source with `review_set(source=setId,frames=[0,30,59])`. For a view of the origin from above, supply `eye=[0,6,0], aim=[0,0,0], fov=42`. Adjust the viewpoint for your model. Check each parent with `review_scene` across the loop boundary. Only the parent can show how the environment interacts with the rest of that shot. Export a scene containing the Set.

## Pick the right unit of work

- A singular form, such as a sculpted stair or a fluted column, can be generated in Blender, made by the agent as vertex and index arrays in a binary glTF writer, or modeled by the artist. A reusable GLB is ordinary project media. Keep its generator or .blend file next to the song's source assets.
- Divide by what a human might want to adjust. A riser, front lip, curved backdrop, light rig and sign merit independent controls when their timing or placement differs. Join static trim that will always move together. Repeat the same asset in Studio where useful. Name the instances, group by purpose and make the controls for interesting changes easy to find.
- Put actual camera motion, lighting, visibility and timing on Studio tracks. For changing topology or a genuinely novel behavior, consider a reusable object with public parameters. A highlight painted into a texture travels with the object. Give the artist a real light for a moving highlight.
- A partial drawing can sit behind a physical edge. Check the **widest** frame, each turn and the close-up. Move the edge or lens if the illustration seems sliced off or the foreground covers the face. Keep words in the clear for the held part of each syllable.

## Reproducible example

The accompanying [Blender example](../scripts/bay.py) builds one beveled arch with four materials, a centred pivot and a two-metre floor module. It contains no music or characters. Use the technique for the chosen design. Choose shapes and materials for the piece at hand.

1. Create an `Inputs` folder inside a test project. Use a new output name. From a separate Blender process run the following command. The sample refuses to run in the interactive editor or overwrite the file.

   ```text
   blender --background --factory-startup --python-exit-code 1 --python "<skill>/scripts/bay.py" -- "<project>/Inputs/Bay.glb"
   ```

2. With the project's visible editor and stdio connection selected, use [the connection checks](connection.md). Run `get_context` just before **each** write, verify saved state and project identity, and pass the current revision on operations requiring it. In a new blank project, add a 120-frame scene with `edit_scene(action="add",name="Walk",duration=120)`. Enter the returned placement with `open_scene` and frame zero in Preview. On a real song, use its actual source and frame range.
3. Call `import_asset(path="Inputs/Bay.glb")` once. Pass the returned `group` as `asset` to `edit_asset(action="place",asset=assetId)` ten times. Each call returns its own object ID. Put those ten IDs into `edit_folder(action="create",name="Stone arches",members=ids)`. Set each Z position with `edit_track(action="static",channel=prop,value=z)`, from 0 through 18 in steps of 2. Place the camera in the same scene. Other locations can be independent child scenes.
4. Use `create_object(kind="camera",name="Glide")` and three point lights. Sample a cool entrance at (−0.15, 2.5, −1.65) with radius 8 and intensity 4, a warm lamp at (0.25, 2.63, 9.3) with radius 9 and intensity 5 and a moving light between them. Check the current ranges and IDs with `list_properties`. Animate the camera on the following **project ticks** for a clip starting at zero.

| Frame | x, y, z | aimX, aimY, aimZ | bank | fov |
|---:|---|---|---:|---:|
| 0 | −1.58, 0.93, −3.72 | 0.38, 2.52, 2.46 | 5 | 55 |
| 68 | 0.08, 1.66, 1.22 | −0.08, 2.05, 6.1 | 0 | 53 |
| 119 | 1.3, 2, 4.7 | −0.04, 2.77, 9.56 | −7 | 47 |

5. For each row send channel keys such as `{"channel":"<cameraId>.aimZ","frame":68,"value":6.1}` in `propose_keys`. Inspect the proposal and verify the number of keys. Keep approved changes using `apply_draft(action="keep")`, save and review the shot in motion. In this example the near pillars cross the frame faster than the far floor markings. A 30 fps export of frames 0 through 119 on Studio's 60 Hz clock has 60 frames.

## Format checks

- Export uncompressed, triangulated GLB 2.0 with its single embedded buffer. Embed PNG or JPEG base colour textures and use the first UV set. Preserve normals on curved surfaces. Avoid depending on an external URI, a procedural Blender material, or arbitrary game shaders in the general renderer.
- Check the material's **Principled BSDF → Base Color**. In a Blender 5.3 test, changing viewport colour alone produced a grey GLB. Verify the Shot, including lighting and any intentional tint. Keep a small gap between coincident surfaces.
- Blender's exporter handles Z-up to glTF Y-up. Studio reverses glTF's Z axis when loading. Check the front of a sign and the position of an asymmetric prop before repeating it. Use metres and give each model a pivot at its expected rotation axis or contact point.
- Verify the loaded asset with `list_assets` and the placed instances with `list_controls(frame=…,mode="summary")`. Set up under [native assets and objects](workspace.md#assets-and-objects). Keep the generator outside the playback path. Preserve the Studio-assigned asset ID on revisions via the catalog copy and `edit_asset(action="reload",asset=id)`. Test with a copy first if other scenes use the same asset.
- Check [lens and motion choices](optics.md) against the delivered aspect ratio. Inspect one unblurred frame to distinguish texture or model problems from effects. Return temporary changes to their original state.
