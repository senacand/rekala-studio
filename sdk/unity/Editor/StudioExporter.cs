#if UNITY_EDITOR
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text;
using UnityEditor;
using UnityEngine;
using UnityEngine.Rendering;

namespace RekalaStudio.Creator {
    /// <summary>Editor-only, model handoff to the standalone Rekala Studio editor.</summary>
    [Serializable] public sealed class ExportOptions {
        public bool includeMaterials=true, embedImages=true, includeHidden;
        public int seconds=5;
    }
    public sealed class ExportReport {
        public readonly List<string> errors=new List<string>(),notes=new List<string>();
        public int meshes,slots,joints,shapes;
        public long triangles;
        public string folder;
        public bool Ready=>errors.Count==0;
        internal readonly List<KeyValuePair<Renderer,Mesh>> sources=new List<KeyValuePair<Renderer,Mesh>>();
        internal void Warn(string note){if(!notes.Contains(note))notes.Add(note);}
        internal void Fail(string issue){if(!errors.Contains(issue))errors.Add(issue);}
        public override string ToString()=>String.Join("\n",errors.Concat(notes));
    }
    public static class StudioExporter {
        public const string Version="0.10.3";
        static bool Shown(Renderer r,Transform root){
            if(!r.enabled||r.forceRenderingOff)return false;
            for(var t=r.transform;t&&t!=root;t=t.parent)if(!t.gameObject.activeSelf)return false;
            return true;
        }
        public static ExportReport Check(GameObject root,ExportOptions options){
            var result=new ExportReport();
            if(!root){result.Fail("Choose a scene object or prefab root.");return result;}
            if(options==null)throw new ArgumentNullException(nameof(options));
            if(options.seconds<1||options.seconds>600)result.Fail("Choose 1 to 600 seconds for the preview scene.");
            var all=root.GetComponentsInChildren<Transform>(true);
            if(all.Length>16384)result.Fail("Choose a hierarchy with fewer than 16,384 nodes.");
            if(all.Any(x=>Mathf.Abs(x.localScale.x*x.localScale.y*x.localScale.z)<1e-18f))result.Warn("Zero scale can hide geometry. Check transforms before export.");
            var used=new HashSet<Transform>();var slots=new HashSet<Material>();
            var lods=new HashSet<Renderer>();
            foreach(var group in root.GetComponentsInChildren<LODGroup>(true)){
                var levels=group.GetLODs();
                var finest=levels.Length>0?levels[0].renderers:Array.Empty<Renderer>();
                foreach(var level in levels.Skip(1))foreach(var r in level.renderers)if(r&&!finest.Contains(r))lods.Add(r);
                if(levels.Length>1)result.Warn("The export uses the highest level of detail.");
            }
            int skipped=0,unsupported=0;
            foreach(var r in root.GetComponentsInChildren<Renderer>(true)){
                if(lods.Contains(r))continue;
                if(!options.includeHidden&&!Shown(r,root.transform)){skipped++;continue;}
                var skin=r as SkinnedMeshRenderer;
                Mesh m=skin?skin.sharedMesh:r is MeshRenderer?r.GetComponent<MeshFilter>()?.sharedMesh:null;
                if(!m){
                    if(skin||r is MeshRenderer)result.Fail("Missing mesh on "+r.name+".");
                    else unsupported++;
                    continue;
                }
                if(m.vertexCount<1||m.subMeshCount<1||Enumerable.Range(0,m.subMeshCount).All(i=>m.GetIndexCount(i)==0)){
                    result.Warn("Skipped empty mesh "+r.name+".");continue;
                }
                // For imported meshes, Unity permits Editor reads of non-readable data outside play mode.
                if(!m.isReadable&&EditorApplication.isPlaying)result.Fail("Exit Play mode before reading "+r.name+".");
                var materials=r.sharedMaterials;
                if(materials.Length>m.subMeshCount)result.Warn(r.name+" uses extra material passes. Only the submesh slots transfer.");
                for(int i=0;i<m.subMeshCount;i++){
                    if(m.GetIndexCount(i)==0)continue;
                    if(m.GetTopology(i)!=MeshTopology.Triangles)result.Fail("Triangulate "+m.name+" before export.");
                    result.triangles+=m.GetIndexCount(i)/3;
                    Material mat=i<materials.Length?materials[i]:null;slots.Add(mat);
                    if(!mat&&options.includeMaterials)result.Fail(r.name+" needs a material in slot "+i+" or choose geometry only.");
                    if(mat&&options.includeMaterials){
                        if(!mat.shader||mat.shader.name.Contains("InternalErrorShader")||ShaderUtil.ShaderHasError(mat.shader))
                            result.Fail("Repair the shader on "+mat.name+" or export geometry only.");
                        if(!MaterialArchive.Supports(mat))
                            result.Warn(mat.name+" uses "+(mat.shader?mat.shader.name:"an unavailable shader")+". Rekala Studio uses the GLB base color and texture for this slot.");
                    }
                    if(mat&&mat.mainTexture&&!m.HasVertexAttribute(VertexAttribute.TexCoord0))result.Warn(r.name+" has no UV0. Check texture placement.");
                }
                result.shapes+=m.blendShapeCount;
                if(skin){
                    var bones=skin.bones;
                    if(bones.Length>0){
                        if(bones.Length!=m.bindposeCount)result.Fail("Check the bind poses for "+r.name+".");
                        foreach(var b in bones){
                            if(!b){result.Fail(r.name+" has an unassigned bone.");continue;}
                            if(!b.IsChildOf(root.transform))result.Fail("Include "+b.name+" in the selected root. "+r.name+" needs that bone.");
                            used.Add(b);
                        }
                        if(bones.Distinct().Count()!=bones.Length)result.Fail("Remove duplicate joints on "+r.name+".");
                        if(!m.HasVertexAttribute(VertexAttribute.BlendWeight))result.Fail("Missing bone weights on "+r.name+".");
                        if(m.skinWeightBufferLayout==SkinWeights.Unlimited)result.Warn("Rekala Studio keeps the four largest weights per vertex.");
                    }else if(m.bindposeCount>0)result.Fail("Missing skeleton on "+r.name+". Expand optimized bones and select the rig root.");
                    for(int s=0;s<m.blendShapeCount;s++){
                        if(m.GetBlendShapeFrameCount(s)>1)result.Warn("For multi-frame blendshapes, Rekala Studio uses the final frame with linear weights.");
                        if(skin.GetBlendShapeWeight(s)!=0)result.Warn("The rig opens with neutral blendshapes. Animate expressions in Rekala Studio.");
                    }
                }
                result.sources.Add(new KeyValuePair<Renderer,Mesh>(r,m));result.meshes++;
            }
            if(skipped>0)result.Warn("Skipped "+skipped+" hidden renderer(s). Turn on Include hidden to export them.");
            if(unsupported>0)result.Warn("Skipped "+unsupported+" non-mesh renderer(s), such as particles, sprites or trails.");
            if(result.meshes==0)result.Fail("Select a root with a MeshRenderer or SkinnedMeshRenderer.");
            result.slots=slots.Count;result.joints=used.Count;
            if(used.Count>2200||result.shapes>2000)result.Fail("Split the rig. Rekala Studio accepts 2,200 joints and 2,000 shapes per model.");
            if(all.Length+result.meshes>16384)result.Fail("Split the transform hierarchy for Rekala Studio.");
            if(options.includeMaterials&&slots.Count>128)result.Fail("Merge materials or split the model. A Rekala Look supports 128 slots.");
            if(root.GetComponentInChildren<Animator>(true)||root.GetComponentInChildren<Animation>(true))
                result.Warn("Animation clips and controllers stay in Unity. Rekala Studio imports the pose and editable rig.");
            if(root.GetComponentsInChildren<MonoBehaviour>(true).Any(m=>!m))
                result.Warn("Some behaviours are missing. Check the model in Unity before exporting.");
            return result;
        }

        static string SafeName(string label){
            var s=new string(label.Select(c=>char.IsLetterOrDigit(c)||c=='-'||c=='_'||c==' '?c:'_').Take(43).ToArray()).Trim();
            if(string.IsNullOrEmpty(s))s="Model";
            if(System.Text.RegularExpressions.Regex.IsMatch(s,@"^(COM\d|LPT\d|PRN|AUX|CON|NUL)$",System.Text.RegularExpressions.RegexOptions.IgnoreCase))s="Model "+s;
            return s;
        }
        static void SaveText(string path,Doc value)=>File.WriteAllText(path,value.ToString(),new UTF8Encoding(false));
        static void Scene(string folder,string name,Bounds bounds,ExportOptions opt,ExportReport report){
            var files=new Doc("Mesh",name+".glb");
            var item=new Doc("kind","model","name",name,"asset","Mesh");
            if(opt.includeMaterials){files["Finish"]=name+".rekalalook";item["material"]="Finish";}
            // Preserve physical dimensions. Reframe camera to the selected object's bounds.
            var c=bounds.center;var r=Mathf.Max(.05f,bounds.extents.magnitude);
            if(c.magnitude+3*r>117f){
                float scale=100f/(c.magnitude+3*r);
                if(scale<.00001f)throw new InvalidDataException("Move the pivot closer and check model units.");
                item["values"]=new Doc("scale",scale);r*=scale;c*=scale;
                report.Warn("Preview uses a smaller Scale to fit the Rekala Studio camera range. GLB units are unchanged.");
            }
            var lens=new Doc("x",c.x,"y",c.y+.22f*r,"z",c.z-2.85f*r,"aimX",c.x,"aimY",c.y,"aimZ",c.z,"fov",46);
            var layers=new[]{new Doc("kind","camera","name","Preview camera","values",lens),item,
                             new Doc("kind","directional","name","Key light")};
            var scene=new Doc("id","display","name",name,"duration",opt.seconds*60,"layers",layers);
            SaveText(Path.Combine(folder,name+".rekalascene"),new Doc("version",1,"assets",files,"scenes",new[]{scene}));
        }

        public static ExportReport Export(GameObject root,string parent,ExportOptions options,Action<string,float> progress=null){
            var result=Check(root,options);
            if(!result.Ready)throw new InvalidOperationException(result.ToString());
            if(string.IsNullOrWhiteSpace(parent))throw new ArgumentException("Choose an output folder.");
            parent=Path.GetFullPath(parent);
            if((parent.TrimEnd('\\','/')+Path.DirectorySeparatorChar).StartsWith(
                Path.GetFullPath(Application.dataPath)+Path.DirectorySeparatorChar,StringComparison.OrdinalIgnoreCase))
                throw new IOException("Choose a folder outside Unity Assets.");
            string name=SafeName(root.name);Directory.CreateDirectory(parent);
            string folder=Path.Combine(parent,name);
            for(int i=2;Directory.Exists(folder)||File.Exists(folder);i++)folder=Path.Combine(parent,name+" "+i);
            string tmp=Path.Combine(parent,".mvexport-"+Guid.NewGuid().ToString("N"));
            Directory.CreateDirectory(tmp);
            try{
                Bounds bounds;Material[] ordered;
                using(var model=new StudioGlb(root.transform,options.embedImages,Path.Combine(tmp,"mesh.bin"),result.Warn)){
                    for(int i=0;i<result.sources.Count;i++){
                        var pair=result.sources[i];
                        progress?.Invoke("Writing "+pair.Key.name,.7f*i/result.meshes);
                        model.Append(pair.Key,pair.Value);
                    }
                    bounds=model.bounds;ordered=model.Slots.ToArray();
                    model.Write(Path.Combine(tmp,name+".glb"));
                }
                if(options.includeMaterials){
                    progress?.Invoke("Packing material textures",.75f);
                    MaterialArchive.Write(tmp,name,ordered);
                }
                progress?.Invoke("Writing editable preview",.95f);
                Scene(tmp,name,bounds,options,result);
                var slots=ordered.Select((m,i)=>new Doc("index",i,"material",m?m.name:"Default","shader",m&&m.shader?m.shader.name:"")).ToArray();
                SaveText(Path.Combine(tmp,"Export report.json"),new Doc("sdk",Version,"unity",Application.unityVersion,
                    "meshes",result.meshes,"joints",result.joints,"blendshapes",result.shapes,"slots",slots,"notes",result.notes));
                Directory.Move(tmp,folder);
                result.folder=folder;
                return result;
            }finally{
                // Remove only files this invocation may have created in its new staging directory.
                if(Directory.Exists(tmp)){
                    foreach(var f in new[]{name+".glb",name+".rekalalook",name+".rekalascene","Export report.json","mesh.bin"}){
                        var file=Path.Combine(tmp,f);
                        if(File.Exists(file))File.Delete(file);
                    }
                    if(!Directory.EnumerateFileSystemEntries(tmp).Any())Directory.Delete(tmp,false);
                }
            }
        }
    }
}
#endif
