# Rekala Studio Creator for Unity

Use this optional Unity Editor extension to transfer a 3D model into Rekala Studio. The exported Scene contains the model, its rig and material settings. The person editing the Scene can use Rekala Studio on a machine without Unity.

## Install in the source project

1. Open the Unity project that contains the model. Verify that the materials look correct there. Install the model's shader packages in that project if needed.
2. In Unity, choose **Assets → Import Package → Custom Package…**. Select the `.unitypackage` in this directory and import its five files. If you are working from the repository, you can instead copy this directory's **Editor** folder to **Assets/Rekala Studio Creator/Editor**. Use one method.
3. Wait for Unity to compile the scripts. Choose **Tools → Rekala Studio → Export model…**. If the menu is missing, check the Console for compile errors.

Tested with Unity 6 and lilToon 2.4.1. The exporter reads the properties of materials on the selected model. The extension contains no models and does not install shaders.

## Export and import

1. In the Hierarchy, select the root GameObject that contains the renderers and the complete skeleton. Click **Use selection** in the exporter. To export a prefab, place an instance in a Scene first.
2. Check the mesh, bone and blendshape counts. Leave **Include lilToon shading and textures** on for lilToon models. Leave **Embed base textures in the GLB** on for a textured fallback. Only include hidden meshes if they belong in the export.
3. Choose a destination folder. Resolve any errors, then click **Export model**. The exporter creates a new subfolder and keeps any previous exports. **Show in folder** opens the result.
4. Transfer that whole subfolder. In Rekala Studio, open a project, choose **File → Import scenes…**, then select the `.rekalascene` file. Open the imported Scene from **Scenes**.
5. Select the model, test a bone and blendshape in the Inspector and check the camera output. Check fine hair, eye highlights and the edges of translucent surfaces. Adjust lighting for the new Scene.

## What's in the folder

| File | Contents |
| --- | --- |
| `.rekalascene` | An editable Scene that links the model and its optional material. |
| `.glb` | Meshes, rest transforms, skin weights, blendshapes and optional base textures. Importing only this file skips the enhanced lighting and material setup. |
| `.rekalalook` | A material description and embedded PNG textures, included when requested. Rekala Studio shades these materials on the GPU. |
| `Export report.json` | Counts, warnings and export information for diagnosing differences. |

## Limits

The highest level of detail is exported. Skinning uses up to four weights per vertex. Multi-frame blendshapes use the final frame with linear weighting and start neutral. Animation controllers, animation clips, particle systems, game scripts and custom render passes stay in Unity. Use Rekala Studio keyframes for animation.

The native renderer implements a subset of lilToon. Some shader features have no equivalent and custom Unity shader programs cannot run in the editor. For a different shader, check the base color and texture in the GLB or create a WGSL surface in Rekala Studio. The material archive contains data only. Include the original texture and model notices when your asset license requires them.

## Editor scripts

The extension exposes an editor-only C# API in `RekalaStudio.Creator`. Use the folder returned by the report. Its name may have a suffix if another export exists.

```csharp
var options = new RekalaStudio.Creator.ExportOptions { includeMaterials = true };
var report = RekalaStudio.Creator.StudioExporter.Check(root, options);
if (!report.Ready) {
    Debug.LogError(string.Join("\n", report.errors));
    return;
}
var result = RekalaStudio.Creator.StudioExporter.Export(root, destination, options);
Debug.Log(result.folder);
```
