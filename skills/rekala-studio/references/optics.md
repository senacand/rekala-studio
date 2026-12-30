# Optics and motion

## Start with the visible result

Describe what happens on the note in one line. If the brief asks for fidelity, check the supplied recording against the official words and supplied art before drafting a visual concept. Extra slogans on instrumental passages are still editorial additions. Preserve the meaning of repeated lines. Use expression, light, movement, scale and typography for variation.

For 2D and 3D together, compare a wide and close shot with all overlays temporarily out of the way in a preview. A round graphic rotating parallel to the picture gives few depth cues. Place the singer in the set with an image plane when useful. Give the camera something to pass in front of, a fixed surface or edge at the singer and distant geometry. Moving sideways changes their alignment. Key the position and aim of the actual camera to demonstrate the space. Look for skidding feet, a flat cutout turning sideways, abrupt vanishing into a wall, and letters or props crossing the eyes. Render a moving passage to check. Do not leave test visibility keys or altered mute states in the project.

Need a physical location? [Model and stage a location](sets.md) covers original meshes, editable camera paths and a working Blender example.

## Operate the lens

Check the target's `list_properties(group=camera)` first. Check near and far clipping before adjusting blur in a macro or expansive shot. Native cameras support these fields.

| Control | Meaning |
|---|---|
| `backgroundMode` | Hold choice. 0 follows the scene sky or background. 1 skips the sky and shows layers below the camera through empty pixels. 2 uses the solid scene color. A feed always inherits the source camera setting. |
| `defocus` | Maximum depth blur in reference pixels at 1080 lines. Zero disables the pass. |
| `focusDistance` | Metres along the camera axis. Zero follows the aim point. |
| `focusRange` | Half-width of the in-focus band in metres. |

A camera 3 m from a foreground edge and 8 m from a subject can shift focus by keying distance 3 → 8 across the push. Try defocus 14 and a range of 0.15. Measure the actual shot first. Focus runs in **Shot** before camera effects, feeds, 2D layers, Scene Output effects and the transition. It uses visible 3D depth. Transparent planes count from half opacity. It approximates silhouettes with screen samples, so inspect strong foreground blur against a bright background.

## Find or add an effect

1. Call `get_context` and check that `workspace` is true, the project ID matches and the playhead is in the intended placement. Use the read-only `list_effects` for available IDs and `list_effects(kind="smoke")` for a descriptor. The returned parameters have local IDs, start values, steps and ranges. Only Python extensions need the artist’s approval. On an older adapter, use the advertised `effectTypes` and read the existing effect's controls.
2. Check `read_control` for any lens or output effects already doing the job. For an independent new pass refresh `get_context`, check for unsaved human edits and target locks, then call `add_effect(revision=r,group=target,content="smoke")`. Take the instance ID from the returned `group`. A 2D layer effect processes its own pixels. Use a camera to leave subsequent overlay lettering alone and Scene Output for the final stack. Check the effect in the owner’s Inspector. For novel pixel behavior, [build a reusable shader](materials.md).
3. Read the actual channel IDs from `list_properties`. `enabled` switches the instance, `scope` routes to a scene target, and lower `order` values render first. Select a scope using the listed options. Key only parameters that need to move. A smooth two-frame fade-out, sustain and return are separate keys. First and last keys extend to the source edges.
4. For each write get the current context again. Review `propose_keys` at project ticks, then `apply_draft`, save and inspect at the target frame and on both sides. A camera's feeds inherit the pass. A linked source shares every key across its placements.

## Blur that follows motion

Discover the effect with `list_effects(kind="motionBlur")`. Put it on the layer whose movement should blur. On a video it follows movement inside the footage. On a nested Scene it follows that Scene’s picture. For a 3D shot, put it on the camera to leave titles above it sharp. Use Scene Output only when the whole composite should participate.

Use the raw units from `parameters` when writing a document. The Inspector converts Blur and Blend to percentages.

| Inspector | Document field | Values |
|---|---|---|
| Blur | `shutter` | 0–360 degrees. 180 is 50% of a project frame. |
| Blend | `strength` | 0–1. At 0 the original image stays sharp. The default is 1. |
| Direction | `direction` | 0 Both, 1 Backward, 2 Forward. Both centers the streak. Backward trails behind. Forward leads. |
| Quality | `samples` | Integer from 2 to 32. Fast uses 8, Balanced uses 16 and High uses 32. Higher values smooth gaps in long streaks. |

Some earlier versions only support trailing blur. If `direction` is missing from the live definition, omit it. When revising an effect, read its current direction first.

For example, add this effect to the `effects` array alongside a moving layer declared as `"new":"title"` in a 60-tick Scene. It trails the first move and centers the second. The artist can edit all four controls and their keys.

```json
{
  "new": "trail", "kind": "motionBlur",
  "values": {"scope": "@title", "samples": 20, "shutter": 270},
  "keys": {
    "strength": [[0, 0], [6, 1], [42, 1], [50, 0]],
    "direction": [[0, 1], [30, 0]]
  }
}
```

Review a moving frame, the next hold, any reversal and both sides of a cut. Compare several adjacent frames on footage and nested Scenes. Motion estimates can struggle where subjects cross. Lower Blend over a difficult overlap or isolate the moving layer. Use `directionalBlur` when a still image needs a deliberate streak.

## Effects to try

Use the few controls that produce the intended motion. Treat these as examples. If a desired visual needs its own behavior, create or import a reusable object or effect with human-readable controls. Keep shot choreography in the keyframes.

| Effect | Starting point |
|---|---|
| `smoke` | Center 0.5, 0.9 puts the plume near the floor. Adjust width and height independently. Shape the falloff with softness, change curl with turbulence and animate strength to clear the face. |
| `particles` | Angle is clockwise from up. With low sparkle and high softness it reads like dust. Animate trail and speed or drift for streaks. Edge reduces particles in the center. Seed is a held integer. |
| `directionalBlur` | Distance at 1080-line scale. Angle is clockwise from right. Bias of zero is centered. For a whip, ramp strength up and back down over a few frames following the real move. |
| `zoomBlur` | Place x and y on the subject. Distance is a signed fraction. Keep the musical landing sharp. |
| `streak` | Threshold isolates highlights. Choose angle and reference-pixel length before increasing strength. |
| `rays` | Place the center on the actual light. Distance controls reach. High thresholds leave space around dark silhouettes. |
| `ripple` | Key radius from the origin outwards. Width and radius use frame height. Distance sets signed displacement in reference pixels. |
| `halftone` | Dot spacing scales with frame height. Check fine dots at delivery size. Color keeps original hue and RGB sets ink. |

For these effects (0,0) is the upper left. Smoke and particles evaluate seconds as `sourceFrame / 60 * speed + phase`. For an exact freeze, reverse, speed ramp or loop, set speed to zero and key phase directly. A changing speed multiplies elapsed time and can cause a jump. A trim retains the source clock. Verify repeated seeks at the same frame and a short export, particularly across a linked cut or transition.
