# Import a composition with native layers

Use `import_composition` to append a package with new sources and files. Importing twice makes two copies. For a new shot assembled from project assets, a staged preview, or a change to existing objects by ID, use [scene documents](documents.md).

## A one-second test

Place UTF-8 JSON in a new project-relative file such as `Authoring/Example.rekalascene`. This public input file is safe to author. Never generate a project manifest.

```json
{
  "version": 1,
  "scenes": [
    {
      "id": "wall",
      "name": "On stage",
      "duration": 60,
      "layers": [
        {"kind":"text","name":"Caption","text":"Hello","values":{"y":0.74}},
        {"kind":"scene","name":"Poster","source":"card","start":6,"sourceIn":6,"duration":42,
         "keys":{"x":[[6,-0.67],[46,0.82]]},"effects":[{"kind":"mono"}]},
        {"kind":"ellipse","name":"Moon","inside":"lens","values":{"afterLayer":-1}},
        {"kind":"camera","id":"lens","name":"Portrait"},
        {"kind":"directional","name":"Key"},
        {"kind":"cube","name":"Tile","keys":{"visible":[[0,1],[12,0],[21,1]],"ry":[[0,4],[59,80]]}}
      ]
    },
    {
      "id":"card","duration":48,"width":640,"height":960,"libraryOnly":true,
      "output":{"values":{"backgroundAlpha":0}},
      "layers":[{"kind":"solid","name":"Shape","values":{"g":0.3}}]
    }
  ]
}
```

1. Inspect the active project and its current duration. Set project format first if asked. Preserve the existing soundtrack.
2. On the same connection call `get_context` immediately before `import_composition(revision=…, path="Authoring/Example.rekalascene")`. Check the revision, project identity and draft. The artist can also import from the Scenes menu.
3. The reply's `group` is the project scene path, or the first unused source if everything was library-only. Query `list_scenes`, `list_scene_sources` and the actual control IDs. Local IDs in the file are for references during import only. The edit is one undo. Imported files can remain on disk after undo.
4. Open the shot and review a still on each side of the cut or toggle. Check that `Tile` disappears at tick 12 and returns at 21. Inspect the nested source through its instance to hear the right part of the project song. Save only the intended work. If a call times out, re-read the project before deciding whether to retry.

## Authoring contract

- All timing uses **60 ticks per second**, including projects that export at fractional or lower frame rates. Each source starts at tick 0. Duration is a count. A 60-tick source ends on 59. `start` and `duration` limit the visible part of a canvas layer. `sourceIn` offsets video or a scene. Key times stay on the containing source clock, including keys outside a trim.
- Supply layers **front to back**. Keep folders organizational. One world per source. Order 3D objects physically unless a deliberate depth override needs `renderLayer`. Use `inside` with a local camera ID and `afterLayer` to put art inside a camera. At −1 it sits behind layer 0. At 0 it sits between 0 and 1. Ordinary 2D objects use a frame height of 2, Y up. A camera's output rectangle uses fractions, with the center at 0.5, 0.5.
- Use `camera` for an independent angle. `feed` with `source` set to a camera ID in the same source repeats its picture. Other kinds include `directional`, `point`, `cube`, `sphere`, `floor`, `cylinder`, `model`, `imagePlane`, `image`, `video`, `ellipse`, `solid`, `text`, `scene` and `script`. A canvas-only shot needs no camera. Set camera `values.backgroundMode` to 1 for an overlay camera in the same scene. Keep the base of a transparent child clear with `output.values.backgroundAlpha` set to 0. Avoid recursive references.
- Set `"plane":true` on a 2D layer such as an image, video, text or linked scene for a world surface. Use `values` for dimensions in meters, `rx`, `ry`, `rz`, opacity and lighting. For a picture try `"values":{"width":2,"height":1,"surfaceFit":1,"round":0.1}`. Verify fields with a real instance. Use a 3D camera in this source. Avoid combining plane mode with camera stacking. See [live screens](scenes.md#put-a-scene-or-picture-into-a-world).
- Supply an optional top-level assets dictionary such as `"assets":{"Hero":"Models/Hero.glb","Sketch":"Fonts/Sketch.rekalafont"}`. Each path is relative to the recipe directory. Use subfolders with ordinary names, never an absolute path, parent directory or link. Use `"asset":"Hero"` on a model and `"font":"Sketch"` on a text layer. Already imported library IDs can be referenced directly. Keep the sources alongside the recipe.
- `values` holds static numbers by local property name. `keys` holds strictly increasing rows `[tick, value]` or `[tick, value, inSlope, outSlope]`. `curves` maps the name to linear, smooth, cubic or hold. Discrete values use hold. Use numbers 0 or 1 for toggles. Give the first key at tick 0 when pre-roll matters. Text belongs in `text`, with `|` for a line break. Name objects for the artist.
- A layer, camera or `output` can have `effects`. Use `{"kind":"mono"}` for a built-in or `{"asset":"ShaderAlias"}` for an effect file. Use `material` for surfaces or skies. Query properties in a small working example before generating many variants. Generated look controls use `param_` for effects and drawings and `material_` on surfaces.
- Unknown fields and out-of-range values reject the import. Clamp **sampled** curves to the declared source and destination ranges before simplifying. An opacity of −0.000034 from a smooth tangent failed a real edit. Round holds to exact integers. Check tick ordering after rounding. Preserve consecutive ticks at hard cuts. Spend extra keys on contacts, lip closure and eyelines. Avoid frame-by-frame keys for straight lines or static intervals.
- Keep assets and code project-owned. GPU materials load automatically. Imported Python files stay off until the artist enables them in Studio. Do not use a project-wide script to schedule scenes or draw an entire video.

## A live screen in a 3D world

Attach a source to a model via the same scene clock. In a recipe, set `"source":"display"` on a `model` or `cube`, where `display` is the ID of a library-only scene. In that scene, author editable text, shapes, video and images. Give it the aspect ratio of the screen. The mesh supplies the UV coordinates. Keep artwork in the project.

For an existing mesh, use `edit_scene_layer` with `action="texture"`, the mesh `group`, a `source` from `list_scene_sources`, the current project frame and revision. The default start is 0. Set `start`, `sourceIn` and `duration` to place it precisely. That window trims the mesh with its texture. Inspect `sceneTexture`, `artSource`, `trim` and `sceneIn` in the controls summary. Use `open_scene` on the mesh group to edit the display with the correct project song. Use `action="unmap"` to restore the original surface and duration. Folders have no timing or rendering behavior.

`textureSlot=-1` applies the source across the model. Choose a zero-based material index for one surface. `screenUnlit=1` is the default with standard materials. A custom surface shader can sample `_Surface` and design its own response to light. A WGSL surface can read its main texture with `albedo(v)`. Keep the source free of a direct or indirect reference to the parent.

## Macro shots and directional shadows

- `near` and `far` are lens distances in meters. For a small opening, try 0.00035 and 8. Move the far plane closer when a very small near value reduces depth precision. Leave the 3D editor view independent.
- Set `shadowStrength` above zero on a directional light. Its position centers the shadow volume. Use `shadowSize` for full width, `shadowDepth` for full depth, `shadowBlur` in map pixels, and `shadowBias` relative to depth. At most four active directional maps are generated in a world. Tighten the projection for close-ups.
- Turn `castShadow` off to exclude a mesh. Mesh shadows use the skinned shape, before arbitrary shader displacement. Standard surfaces receive shadows. Custom GPU materials need to read the shadow maps themselves.
