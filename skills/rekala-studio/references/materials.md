# Rekala Looks in Rekala Studio

A Rekala Look is a GPU shader with named controls. Use it to define the look of one object, background, transition or effect. Keep timing, transforms, lights, cameras and editable text in the Scene. Prefer a native property or effect if it already produces the intended result.

## Shared materials and mesh slots

Check `get_context.supportsSurfaceMaterials`. For a model's slots, read [the material workflow](surfaces.md) and use `inspect_materials` to discover the actual slots, maps and shader inputs. Include the `materials` definitions, assets, Scenes and Sets together in `compose_project`. Most texture swaps need only a slot override. For custom shading, author a Surface Rekala Look with named inputs and keep the artist's values in a material. The [working project body](../examples/materials/pair.json) uses both a shared material and per-slot keys.

## Create an original look

Choose the reusable operation first. Copy one of the templates below to a fresh file under the project, such as `Source/Looks/Ink.rekalalook`, and edit it there. Declare it under `assets` in a project document or call `import_asset` with the relative path. Alternatively use `create_script(kind="effect", name="Ink", language="wgsl")` for a new asset in a live project. Read its returned `path` before editing that file. Use the active project's revision for each write.

| Kind | Entry point | Placement |
| --- | --- | --- |
| [2D](../assets/looks/2d.rekalalook) | `fn shade(uv:vec2f)->vec4f` | Place the asset on a script layer. Use the native layer transform, `param_` controls and visibility. |
| [Effect](../assets/looks/effect.rekalalook) | `fn shade(uv:vec2f)->vec4f` | In the Scene document add an effect whose `kind` is the asset ID and whose `values.scope` names its owner. Key `param_` controls. |
| [Transition](../assets/looks/transition.rekalalook) | `fn shade(uv:vec2f)->vec4f` | Apply at a cut. Blend `source(uv)` into `incoming(uv)` as `progress()` moves from 0 to 1. |
| [World](../assets/looks/world.rekalalook) | `fn shade(uv:vec2f)->vec4f` | Assign the material to Scene Output. `ray(uv)` gives the world direction for the camera. |
| [Surface](../assets/looks/surface.rekalalook) | `fn shade(v:Surface)->vec4f` | Assign to a model or mesh. `v.point`, `v.normal`, `v.uv`, `v.color` and `albedo(v)` describe the surface. |

## Write the source

Rekala Studio reads a single `// rekala:` line in the first ten lines of a UTF-8 file, then checks your WGSL and compiles it on the selected GPU. Keep the file below 256 KiB. The following effect animates from full color to grayscale when you key Amount from 0 to 1.

```wgsl
// rekala: {"kind":"effect","description":"Blend into grayscale.","parameters":[{"id":"amount","label":"Amount","min":0,"max":1,"default":0.5,"step":0.01}]}
fn shade(uv:vec2f)->vec4f {
    let c = source(uv);
    let rgb = straight(c);
    let y = dot(rgb,vec3f(0.2126,0.7152,0.0722));
    return rgba(mix(rgb,vec3f(y),param_amount()),c.a);
}
```

- Coordinates run from (0, 0) in the upper left to (1, 1) in the lower right. `look.size.xy` is the target size in pixels. `seconds()` reads the current local clock. The editor uses 60 ticks per second.
- `source(uv)` and `incoming(uv)` return premultiplied values. `straight(c)` converts to RGB. `rgba(rgb,alpha)` premultiplies once for output. `subject(uv)` samples the subject mask where supported. Check transparent edges over both light and dark backgrounds.
- Give each parameter a unique ID of 1–64 ASCII letters, digits or underscores. The limit is 128 controls. Access the number through `param_<id>()`. Use readable labels, defaults, bounds and units. Keep IDs and types stable on reload. Rekala Studio adds the entry point, resources and accessors. Avoid declaring your own bindings.
- An object-wide base look or a Scene Output shader uses `material_<id>` and `materialOn`. A model slot assigned through `materials` uses the input IDs in that slot's `values` or `keys`. Read the actual channel IDs from `inspect_materials(group=…)` when making individual edits.

## Light a surface

For a surface that should respond to the lights in a Scene or Set, call `light_at(i, v.point, n)` once for each light. Use a normalized world-space normal `n`. The sample contains a direction pointing toward the light and the RGB radiance after intensity, distance, spotlight falloff and directional shadows. Apply your own shading to that radiance.

```wgsl
let n = normalize(v.normal);
var color = vec3f(look.eye.w);
for (var i=0u; i<u32(look.clock.z); i++) {
  let lamp = light_at(i, v.point, n);
  color += lamp.radiance * max(0., dot(n, lamp.direction));
}
```

For a custom lighting model, `shadow_at(i, v.point, n)` returns a visibility factor from 0 to 1. It returns 1 when the light has no shadow map. The renderer supports up to 32 lights and four shadow-casting directional lights. Avoid multiplying the result of `light_at` by `shadow_at` a second time. Inspect two frames as the light changes and check a shadow edge at full resolution.

## Animate and review

For example, after importing the effect above, merge the following fields into a sparse `read_scene` document. Substitute the real asset ID and keep the version, source and base. Use `propose_scene` once for the related edits.

```json
{"effects":[{"new":"fade","kind":"REPLACE_WITH_ASSET_ID","values":{"scope":"@output"},"keys":{"param_amount":[[0,0],[30,0.5],[60,1]]}}]}
```

Inspect the returned `review` with `review_scene` at the start, middle and end. Check the layer order and `warnings` as well as the image. Review both overlapping cameras and a return cut if the look is shared. Reconcile changes before applying. Use a short export at delivery resolution when authorized.

When editing a look in place, retain a copy of the working source, then call `edit_asset(action="reload", asset=asset_id)` after modifying the imported file. A compiler error points into your WGSL. Fix the offending line and try again. Verify the project revision, parameter IDs, keys and the rendered frame. A valid GPU look does not grant Python permission.

## Projects from earlier versions

A Unity AssetBundle is specific to Unity. For legacy HLSL looks Rekala Studio tries to convert supported single-pass shaders from the original sources in `Source/Materials` using its bundled tools. Keep the recipe, shader and project paths together. Use **File → Rebuild Rekala Looks** after updating the sources. If a look has no source or uses an unsupported pass, use a WGSL look and check it against the original frame. For material slots and lilToon see [model transfer](unity-export.md).
