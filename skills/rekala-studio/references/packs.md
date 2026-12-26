# Studio packs and sound-driven animation

Decide the image, motion and timing first. Use a pack item when its behavior fits. Change its design, timing or context to suit the piece. Skip the shelf when a primitive, custom drawing, shader, mesh or a new technique is a better fit. Keep elements the artist will adjust separate and editable.

The GUI path is **Effects → Packs**. Choose a cover to browse that collection. Hover to preview an item, drag to its destination or select the target and double-click the item. Right-click for placement options. **Add example** inserts a whole editable shot. Each addition is one undo step.

## Find ingredients

- `list_packs()` lists collections and items. Filter by `source="paper"` or `query="rain"`. `kind="pack_foldedNote"` requests the full item record including parameter suffixes, ranges, defaults, timing and any constituent effects. Copy IDs exactly.
- Use `apply_pack_item` at the current playhead. For each write, check `get_context` again through the same connection, confirm project, scene, playhead and artist activity, and pass the reviewed `revision` and current `frame`. Examples below omit revision. One second is 60 project ticks at any export rate.
- For an editable four-second study use the `example` ID in a collection record. Supply only kind, frame and revision. On an empty project it creates the first timeline. Otherwise it adds a scene layer at the playhead, limited by the remaining timeline. Open this layer to inspect the independent sources. Each example chooses a wide, tall or square layout at insertion time.
- A single item needs an open scene. `edit_scene(action="add")` starts the first one. Creation returns a `group` ID. Read the new control or the owner's effects before writing keys. Link to the existing scene or make a copy deliberately. A catalog ID is a recipe, never an instance ID or a file to overwrite.

| Collection | ID | Ideas to try |
|---|---|---|
| Paper theatre | `paper` | Turn footage into a paper slip, write on a logo, hang ink stars in front of a folded 3D dart. |
| Through glass | `glass` | Aim a camera through a peephole, follow a color, build a working phone with a scene on its display. |
| Lost signal | `signal` | Wrap a line of text around a dial, pull apart its printing plates or interrupt a feed. |
| Skylight | `sky` | Change the light through blinds, fly through rain in 3D or key the sky separately from a title. |
| Heart club | `heart` | Build a stage from a heart light, a chain of pearls, ribbons and moving footlights. |
| Velvet orbit | `velvet` | Fan playing cards into depth, light a metallic edge or close the curtains on a cut. |

## Destinations

| Item kind | What to supply and what to edit |
|---|---|
| `2d` | Optional `name` and `duration`. Place, crop or trim the new layer. Its procedural fields use `param_`. |
| `type` | Optional `content`, up to 512 characters. Use `\|` for a line break. Read the live text and its attached effects. |
| `mesh` | A 3D object in the current world. Add or choose a camera to see it on the canvas. Edit the mesh controls directly. Duration gates visibility. |
| `surface`, `world` | For a surface supply a mesh or model ID in `group`. The sky goes on Scene Output. Read the current material and keys before replacing it with `enabled=true`. Material controls use `material_`. Key Use material instead of setting duration. |
| `effect`, `stack` | Supply a target `group` from `get_context.targets`. The returned group identifies the first pass. Compare `read_control(group=owner).effects` before and after, then adjust the actual passes. |
| `transition` | Supply `outgoing` and/or `incoming` layer IDs. Both for a join, one for an edge. Inspect `list_transitions` for the resulting transition, length and alignment. The returned boundary string is not a rig. |

An explicit duration limits the edit to a window. With no override, a title’s preset length times its entrance. The title can stay visible afterward. Stacks with a defined duration write on and off keys. Check the layer trim, the relevant enabled channel and surrounding frames. Use `set_layer_transition` to refine the join.

## Recipes

**A note on a prop.** Place `apply_pack_item(kind="pack_phone",frame=f)` in a lit world, then inspect its dimensions and camera framing. Create a 9:16 source with `edit_scene_source`. Open a placement and add `apply_pack_item(kind="pack_incoming",frame=f,content="Ready?")`. Animate the actual words and timing in that source. Apply `edit_scene_layer(action="texture",source=sourceId,group=phoneId,frame=f)` in the parent. The first material slot is the glass. A temporary placement can be removed while retaining the source. Keep the editable screen source available in Scenes. For a shortcut to inspect the wiring, use the Through glass example in a scratch project.

**A color pass.** Use `apply_pack_item(kind="pack_lockOn",group=cameraId,frame=f)`. Set the target color with `edit_track(action="color",channel=fx+".param_trackR",content="#DF3940",frame=f)`. The picker beside a red channel edits the same RGB group. Right-clicking green or blue also works. The displayed image includes the grade. Camera tracking samples the ungraded input. Limit `param_trackRange` and adjust `param_trackX` and `param_trackY` to isolate one patch. A weighted center averages matches and falls back to the manual coordinates if none match. For a manual shot set `param_follow` to zero. Check seeks in both directions. Color follow is also available on Peephole, Heart burst and Neon echo.

**A voice message.** Add `apply_pack_item(kind="pack_voiceNote",frame=f,duration=180)` for three seconds. The profile comes from the Level keys. Played controls progress. Without a soundtrack, key the level by hand. To resample, right-click Level → Animate from soundtrack or use `edit_track(action="sound",channel=id+".param_level",first=f,last=f+179,low=0,high=1,spacing=3)` after reviewing the current keys. Replacing keys in the range requires `enabled=true`. This measures the pinned guide recording before gain and mute. To sample speech alone, [pin an isolated stem](audio.md#recordings-and-the-music-guide) and mute its duplicate sound. Restore the previous guide after sampling. Changing audio does not silently regenerate keys.

**A restrained accent.** Mark a short In/Out range over a layer. On its continuous scale property try quiet 1, loud 1.06 and spacing 5. The equivalent sound edit uses inclusive project ticks, even in a trimmed scene. Check property limits and shared source uses before committing. The editor writes ordinary keys with boundary guards so adjacent motion stays in place. Thin or reshape the keys when the gesture needs art direction.

See [tools](tools.md) for review and undo, [compositions](compositions.md) for reusable native shots and [materials](materials.md) for new GPU primitives.
