# Rekala Studio 0.10.0 for Windows

[Build from source](../README.md#build-from-this-checkout) · [Windows packaging](../README.md#assemble-a-windows-build) · [Release review](release-review.md)

Run the installer to set up Rekala Studio for your Windows account. The default folder is `%LOCALAPPDATA%\Programs\Rekala Studio`. To upgrade, close Rekala Studio and select its existing folder. Setup removes the three obsolete Pillow files when their contents match the earlier release and its installed manifest. If setup cannot verify a file, it leaves it in place and shows the path. Back up that file before moving it, or install into an empty folder.

For the portable ZIP, extract the entire folder into a fresh location before opening `Rekala Studio.exe`.

## Editing and menus

- Drag a title, move a 3D object or adjust its scale in the Inspector to see the preview update as you move. Press **Esc** during a drag to cancel, or use **Undo** after releasing the button.
- The pointer stays an arrow over clips and 2D objects. A resize cursor identifies an edge or handle. A grabbing cursor appears while moving an object.
- Right-click the time ruler to open playback and range controls at the pointer. The playhead stays in place.
- Hover over an item with a chevron to open its submenu after the Windows menu delay. Click the item or press **Enter** to open it immediately. **Esc** goes back one level. Click the original menu button again to close the entire menu.
- Move diagonally toward a submenu to reach it without opening the rows you cross. To return, point at a different row in the parent menu. The old submenu closes immediately. If you pause over a row on the diagonal, it takes focus after 220 ms.

## Try the material editor

1. In a new empty project, run the [two-performer example](../skills/rekala-studio/references/surfaces.md) using the included [example files](../skills/rekala-studio/examples/materials). Play the Scene. The performers share a jacket material. Only the orange jacket lights up.
2. In **Sets**, open **Performers**. Select **Left performer** and go to **Materials → Clothing**. **Concert jacket** has two users. The fabric and emission settings under **This slot only** belong to the left performer.
3. Select the **Emission** track. Scrub to frame 22 to see the jacket light up. Change its value to adjust that keyframe. Undo the edit before continuing.
4. Right-click the layer and choose **Find 2 uses**. Pick **Right performer**. Its jacket still uses the shared fabric. Right-click a transform property to find the same property on the other performer.
5. To change the shared settings, choose **Edit shared**. To give one slot its own material, choose **Make independent**.

[Dark workspace](images/ui-dark.png) · [Light workspace](images/ui-light-settings.png) · [Compact workspace](images/ui-narrow.png)

## Try it with an agent

Reconnect an existing client after updating. Open the project, choose **Connect MCP** and use the local configuration shown for this build. Check that the client reports version **0.10.0**. Give the agent the [Rekala Studio skill](../skills/rekala-studio/SKILL.md).

The live connection, review files and workspace captures now stay in the local Windows account profile. To get a document inline, use `read_scene` or `read_project`. To save editable files in **Scene Edits**, use `export_document` with the current context and revision.

**Example prompt**

> Open the Performers Set and inspect both Clothing slots. Give the right performer an emission animation that peaks halfway between the left performer's flashes. Keep the shared material unchanged. Show me both performers at a peak and a low point before applying the edit.

For automation, the [material reference](../skills/rekala-studio/references/surfaces.md) explains the shader inputs, material assets and per-slot overrides in a single `compose_project` document. The [runnable example](../skills/rekala-studio/examples/materials/preview.py) starts in an empty project.

## Earlier 0.10.0 validation

These results describe local tests before the source release. For the current checkout, run the [verification commands](parity.md).

| Area | Result |
| --- | --- |
| Identity | The Windows app and local MCP service report 0.10.0. The service lists 109 tools. |
| Architecture | The headless core, MCP and desktop checks passed, including 32 UI kit tests and examples and 43 Python bridge tests. See the [developer instructions](../AGENTS.md), [architecture](architecture.md) and [component gallery](design-system.md). |
| GPU | 243 tests passed on DirectX 12 and 243 on Vulkan. Both runs used the same GeForce RTX 5080. The video export check used H.264 NVENC. |
| Desktop | The layout, editor, material, pin, drag and video exercises passed. Five Windows tests covered closing, saving, discarding changes, project folders and resizing. |
| Live editing | In a 98-layer Scene on DirectX 12, the preview updated 32–36 times per drag. Across four drags the median time from edit to preview texture was 15–17.5 ms. The 95th percentile was 18.5–23.2 ms. Measurements stop before display. |
| Menus | The dark and light exercises covered diagonal travel, return to parent menus, keyboard navigation, search and undo. The transition picker was checked again after the popup opacity fix. |
| Compatibility | All 68 original workflow checks passed on the test executable before the final picker opacity adjustment. The [test notes](parity.md) describe fixture adaptations and debug-only switches. |
| Sharing | The example was saved, exported, imported into another project and reopened. The canvas images matched at frames 0, 22, 60 and 96. |
| Packaging | The extracted setup and portable ZIP matched across 1,982 files. The upgrade checks on an archived copy covered rollback, locked and modified files, and a second run. The app and installer are unsigned. The full Windows install, upgrade and uninstall still need separate testing. See the [release review](release-review.md). |

The packaged editor passed three workflows on each graphics backend using the bundled runtime and public MCP tools. One created a project, previewed and applied an edit, exercised undo and redo, mixed audio and exported video. Another tested two performers sharing materials, including a shader switch and independent overrides. The third tested custom Rekala Looks and verified that a compiler error preserved the keyframes.

For visual comparisons, see the [workspace screenshots](design-system.md) and [test procedure](parity.md). GPU sampling, lighting and text spacing can differ.

## Compatibility

- A Unity AssetBundle requires the source assets or a new export with the [Creator SDK](../sdk/unity/README.md). Check the output of custom shaders. Unity-specific passes and callbacks may need a separate implementation.
- Approve Python scripts only when you trust their source. Approval lasts for the open session. Changes to the script require a new review. The bundled Python runtime omits the optional Pillow module `ImageMath`.
- These builds were tested on Windows x64. GPU and encoder results only cover the hardware used here.
