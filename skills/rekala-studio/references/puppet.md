# Animate a drawing with Puppet pins

Use pins for a bend inside an image, a live text layer, a shape, a video, a nested Scene or artwork on a 3D plane. Use a transform to move the entire layer. Use bone channels for a skinned model. To give two crossing arms independent timing and clean silhouettes, separate the arms into layers before pinning. A camera or a mesh's screen texture cannot take pins directly.

## See the artwork first

Inspect the source at rest. Identify what must stay still, what moves, and where it bends. Anchor the pot, hinge or shoulder. Pick a second point at a petal, page corner or wrist. For a cutout, place pins inside opaque regions. The still-image solver uses transparency to distinguish nearby parts. Video uses a stable mesh across frames, so the pins follow layer coordinates. For a subject travelling across a video, see `track_video` in [editing tools](editor.md).

## Add the rig and animation together

Use [declarative editing](declarative.md) and the current `read_project` or `read_scene` response. This is a **layer fragment** for a Scene of at least 61 ticks. In a project proposal, put the file inside the project and set `assets.flower` to its relative path. When editing a single Scene with an existing image, use its asset ID.

```json
{
  "new": "plant",
  "name": "Window plant",
  "kind": "image",
  "asset": "@flower",
  "pins": [
    {"id": "base", "name": "Pot", "bind": [0.5, 0.82]},
    {"id": "tip", "name": "Bloom", "bind": [0.34, 0.24]}
  ],
  "values": {"pin_base_stiff": 1, "pin_base_radius": 0.32, "pin_tip_stiff": 0.9},
  "keys": {
    "pin_tip_x": [[0, 0.34], [24, 0.2], [60, 0.34]],
    "pin_tip_angle": [[0, 0], [29, -15], [60, 0]]
  }
}
```

Bind points refer to the whole, uncropped artwork. `[0,0]` is the top left, `[1,1]` the bottom right. Each pin has a stable ID, unique ignoring case, up to 24 ASCII letters, digits, underscores or hyphens. Names can be up to 32 characters. Choose at most 24 pins per layer, at least 0.002 apart. All times use the **source Scene or Set clock**, 60 ticks per second. Keys are targets, not offsets. The angle trails the position by five ticks here.

| Property | Range and meaning |
| --- | --- |
| `pin_tip_x`, `pin_tip_y` | −4 to 5. At rest they equal the bind point. |
| `pin_tip_angle` | Degrees clockwise, −3600 to 3600. |
| `pin_tip_scale` | 0.01 to 8, starts at 1. |
| `pin_tip_radius` | Reach, 0.01 to 2 in units of the artwork's shorter side. |
| `pin_tip_stiff` | 0 to 1. Raise it to keep a face or logo rigid near this pin. |
| `pin_tip_depth` | Overlap, −10 to 10. Higher draws in front when parts of this layer fold over each other. |
| `puppetMix` | 0 for the original shape, 1 for the full pose. One value for the layer. |

## Revise and check

Read the layer and its existing timing. With an existing layer, use `id`. Omit `pins` to adjust motion alone. Sending `pins` replaces the full list. Kept IDs preserve their animation. A renamed ID is a different pin. Removing a pin removes its curves. `pins: []` clears the whole rig. Merge keys that should stay when replacing a channel's key list. `values`, `keys` and `curves` work as for other properties.

For one change in an open source, call `edit_puppet` with a fresh `revision` and the layer's `group`. Use `action="add", pin="tip", points=[0.34,0.24], name="Bloom"` and then `action="key", pin="tip", frame=24, points=[0.2,0.32]`. The first later pose also keys the initial position at layer start. `reset` keys the original position, scale and angle at that time. `rename` takes a name. `remove` deletes one pin and `clear` deletes all pins. Read the updated revision after each edit.

Open the returned preview using `reviewTool` and `review`. Look at the rest pose, the widest bend, at least one in-between and the return. Check for sliding anchors, cropped tips, a stretching face or one limb pulling another. Adjust reach or add one support pin and compare. For a Set, inspect both `review_set` and the parent Scene's shot. To show the artist the controls, select the layer with `select_objects` and call `set_editor_view(mode="puppet", enabled=true, pin="tip", frame=currentFrame, revision=currentRevision)`. Use the paused editor frame here. This changes the view only. First open the layer’s own Scene or Set. Use `open_view(view="scene")` for a 3D plane or `open_view(view="canvas")` for 2D artwork. With a 3D plane, the left side shows the original artwork for pin placement. Check the result in the Scene using `review_scene` or `review_set`. A narrow viewer can hide the second pane.

[Download Wildflowers](https://www.rekala.app/docs/downloads/Wildflowers.rekalapackage) and [import a copy](packages.md) in a test project to inspect two offset flower animations, a fixed pot and their editable keys.
