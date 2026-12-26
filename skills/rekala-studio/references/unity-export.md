# Transfer a model into Rekala Studio

When the artist has the original Unity project and needs lilToon materials, offer the optional **SDK/Unity** Creator package from the desktop distribution. In Unity, select the model root and use **Tools → Rekala Studio → Export model…**. Keep the exported folder intact. Import the **.rekalascene** with `import_composition`, then read back the new source, model and material controls. Inspect a close-up and a changed expression before reusing the model. The accompanying MVL1 material stores property values and embedded PNGs. This workflow does not need Unity at playback.

Prefer a self-contained GLB with a skin and morph targets when the model needs pose or expression controls. Use the model that the artist supplied, or create your own geometry. A model can be part of a reusable Set or an independent layer. Keep lighting, cameras and timing in the Rekala Studio project.

1. In the source tool, choose the intended model root. Include all deform bones, the rest pose, material slot order, normals, UVs and base textures. Apply a deliberate unit conversion once. Leave the original model intact.
2. Place a portable GLB, VRM or FBX under the project. For a multi-shot build use a project document to import the asset and create the model, camera and light together. For a single check, import the file and place the returned asset ID.
3. Inspect the model's controls with `list_properties`. Compare the rest pose, a turned joint and one expression. Verify scale and front direction using `review_scene(view="3d",...)` before adjusting the shot camera. Inspect the actual camera image as well.
4. Recreate procedural pose or controller behavior as editable animation. Source-tool constraints, scripts, shader passes and physics do not automatically transfer.

## Shared materials and mesh slots

Check `get_context.supportsSurfaceMaterials`. For a model's slots, read [the material workflow](surfaces.md) and use `inspect_materials` to discover the actual slots, maps and shader inputs. Include the `materials` definitions, assets, Scenes and Sets together in `compose_project`. Most texture swaps need only a slot override. For custom shading, author a Surface Rekala Look with named inputs and keep the artist's values in a material. The [working project body](../examples/materials/pair.json) uses both a shared material and per-slot keys.

## Unity materials

Unity can be used for authoring. Rekala Studio runs its own renderer. Embedded GLB materials are the starting point. Use [a WGSL surface](materials.md) for an original finish.

For existing Unity material looks, keep the source files under `Source/Materials` in the project, including the referenced `.mat`, textures and Unity `.meta` files. Preserve GUIDs and relative paths. Rekala Studio reads the slot table and available data. It implements a subset of lilToon shading on the GPU. It cannot run arbitrary Unity shaders or read texture data hidden only inside an AssetBundle. Inspect eye highlights, outlines, transparent hair, normals and shadow color before judging the result.

For a character, check at least one close-up and a full pose, both in motion and at rest. Compare the shot at the intended delivery resolution with the artist's reference. Avoid describing a visually approximate material as identical to the Unity original.
