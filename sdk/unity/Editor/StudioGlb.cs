// Creator SDK | compact GLB 2.0 writer for Rekala Studio. No glTF or JSON package required.
#if UNITY_EDITOR
using System;
using System.Collections;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Text;
using UnityEngine;
using UnityEngine.Rendering;

namespace RekalaStudio.Creator {
    // A small output-only writer. Strings are escaped, numeric arrays go in the binary chunk.
    internal sealed class Doc : Dictionary<string,object> {
        public Doc(params object[] pairs) {
            for(int i=0;i<pairs.Length;i+=2) Add((string)pairs[i],pairs[i+1]);
        }
        public override string ToString(){var b=new StringBuilder(); Encode(b,this); return b.ToString();}
        static void Encode(StringBuilder b,object x) {
            if(x is string text) {
                b.Append('"');
                foreach(char c in text) {
                    if(c=='"'||c=='\\')b.Append('\\').Append(c);
                    else if(c<32)b.Append("\\u").Append(((int)c).ToString("X4"));
                    else b.Append(c);
                }
                b.Append('"');
            } else if(x is Doc fields) {
                b.Append('{');int n=0;
                foreach(var f in fields) {
                    if(n++!=0)b.Append(',');
                    Encode(b,f.Key); b.Append(':'); Encode(b,f.Value);
                }
                b.Append('}');
            } else if(x is IEnumerable items) {
                b.Append('[');int n=0;
                foreach(var item in items){ if(n++!=0)b.Append(','); Encode(b,item); }
                b.Append(']');
            } else if(x is bool flag) b.Append(flag?"true":"false");
            else if(x is int || x is uint) b.Append(Convert.ToString(x,CultureInfo.InvariantCulture));
            else if(x is float v && !float.IsNaN(v)&&!float.IsInfinity(v)) b.Append(v.ToString("R",CultureInfo.InvariantCulture));
            else throw new InvalidDataException("Invalid value in export data: "+x);
        }
    }

    internal sealed class StudioGlb : IDisposable {
        readonly FileStream buffer;
        readonly BinaryWriter bin;
        readonly List<Doc> views=new List<Doc>(), access=new List<Doc>(), nodes=new List<Doc>(),
            meshes=new List<Doc>(),mats=new List<Doc>(),skins=new List<Doc>(),images=new List<Doc>(),textures=new List<Doc>();
        readonly List<int> roots=new List<int>();
        readonly Dictionary<Transform,int> indices=new Dictionary<Transform,int>();
        readonly Dictionary<Texture,int> pictures=new Dictionary<Texture,int>();
        readonly List<Material> slots=new List<Material>();
        readonly Transform origin;
        readonly bool embed;
        readonly Matrix4x4 toRoot;
        readonly Action<string> note;
        long targetBytes, floats;
        int count;
        bool hasBounds;
        internal Bounds bounds;
        internal IReadOnlyList<Material> Slots=>slots;
        internal StudioGlb(Transform root,bool texturesOn,string scratch,Action<string> warning) {
            origin=root;embed=texturesOn;note=warning;
            toRoot=Matrix4x4.Scale(root.localScale)*root.worldToLocalMatrix;
            buffer=new FileStream(scratch,FileMode.CreateNew,FileAccess.ReadWrite,FileShare.None,65536,FileOptions.DeleteOnClose);
            bin=new BinaryWriter(buffer);
            roots.Add(Node(root));
        }
        public void Dispose(){bin.Dispose();}
        static float[] Point(Vector3 v)=>new[]{v.x,v.y,v.z};
        static int Add(List<Doc> list,Doc item){int i=list.Count; list.Add(item);return i;}
        // Studio converts the glTF right-handed coordinate frame by reflecting Z.
        int Node(Transform t){
            var q=t==origin?Quaternion.identity:t.localRotation;
            Vector3 p=t==origin?Vector3.zero:t.localPosition;
            var node=new Doc("name",t.name,"translation",new[]{p.x,p.y,-p.z},
                "rotation",new[]{-q.x,-q.y,q.z,q.w},"scale",Point(t.localScale));
            int index=Add(nodes,node);indices.Add(t,index);
            if(t.childCount!=0)node["children"]=t.Cast<Transform>().Select(Node).ToArray();
            return index;
        }
        void Align(){while(buffer.Position%4!=0)bin.Write((byte)0);}
        int View(long start,int target=0){
            if(buffer.Position>512L*1024*1024)throw new InvalidDataException("GLB exceeds 512 MB. Split the model or reduce textures.");
            var view=new Doc("buffer",0,"byteOffset",checked((int)start),"byteLength",checked((int)(buffer.Position-start)));
            if(target>0)view["target"]=target;
            return Add(views,view);
        }
        static void Finite(float x){
            if(float.IsInfinity(x)||float.IsNaN(x))throw new InvalidDataException("A mesh contains non-finite values.");
        }
        void F(float x){Finite(x);bin.Write(x);}
        void XYZ(Vector3 p){F(p.x);F(p.y);F(-p.z);}
        int Data(int n,string type,Action<int> emit,int component=5126,int target=34962,bool range=false){
            Align();
            long at=buffer.Position;
            for(int i=0;i<n;i++)emit(i);
            if((floats+=(buffer.Position-at)/(component==5123?2:4))>340000000)throw new InvalidDataException("Model exceeds the attribute budget.");
            var d=new Doc("bufferView",View(at,target),"componentType",component,"count",n,"type",type);
            if(range)d["normalized"]=true;
            return Add(access,d);
        }
        int Position(int[] map,Vector3[] a) {
            var lo=Vector3.one*float.PositiveInfinity;var hi=Vector3.one*float.NegativeInfinity;
            int id=Data(map.Length,"VEC3",i=>{
                Vector3 v=a[map[i]];XYZ(v);v.z=-v.z;
                lo=Vector3.Min(lo,v);hi=Vector3.Max(hi,v);
            });
            access[id]["min"]=Point(lo);access[id]["max"]=Point(hi);return id;
        }
        // Expressions on a face often affect fewer than one percent of the mesh.
        // Keep morphs sparse and retain a target even for unaffected submeshes.
        int Delta(int[] map,Vector3[] a,float scale,bool position) {
            int n=0;
            Vector3 lo=Vector3.zero,hi=Vector3.zero;
            foreach(int k in map)if(a[k].sqrMagnitude>1e-24f)n++;
            if(n==0&&!position)return -1;
            if(n*4>=map.Length*3) {
                var dense=new Vector3[a.Length];
                foreach(int k in map)dense[k]=a[k]*scale;
                return position?Position(map,dense):Data(map.Length,"VEC3",j=>XYZ(dense[map[j]]));
            }
            var ac=new Doc("componentType",5126,"count",map.Length,"type","VEC3");
            if(n>0){
                Align();long start=buffer.Position;
                for(int i=0;i<map.Length;i++)if(a[map[i]].sqrMagnitude>1e-24f)bin.Write(i);
                var ids=new Doc("bufferView",View(start),"componentType",5125);
                start=buffer.Position;
                foreach(int k in map)if(a[k].sqrMagnitude>1e-24f) {
                    var v=a[k]*scale;XYZ(v);v.z=-v.z;lo=Vector3.Min(lo,v);hi=Vector3.Max(hi,v);
                }
                ac["sparse"]=new Doc("count",n,"indices",ids,"values",new Doc("bufferView",View(start)));
            }
            if(position){ac["min"]=Point(lo);ac["max"]=Point(hi);}
            return Add(access,ac);
        }
        int Skin(SkinnedMeshRenderer skin,Mesh mesh){
            var bones=skin.bones;var inv=mesh.bindposes;
            var ids=bones.Select(b=>indices[b]).ToArray();
            var index=Data(ids.Length,"MAT4",j=>{
                for(int k=0;k<16;k++)F(inv[j][k]*(((k%4==2)^(k/4==2))?-1:1));
            },5126,0);
            return Add(skins,new Doc("name",skin.name,"joints",ids,"inverseBindMatrices",index));
        }
        int Image(Texture tex){
            if(pictures.TryGetValue(tex,out int image))return image;
            if(tex.dimension!=TextureDimension.Tex2D)throw new InvalidOperationException(tex.name+" needs a 2D base texture.");
            if(SystemInfo.graphicsDeviceType==GraphicsDeviceType.Null)throw new InvalidOperationException("Texture export needs graphics. Run without -nographics.");
            if(tex.width>16384||tex.height>16384||(long)tex.width*tex.height>33554432)
                throw new InvalidDataException("Reduce "+tex.name+" to at most 33,554,432 pixels.");
            var old=RenderTexture.active;bool srgb=GL.sRGBWrite;
            var rt=RenderTexture.GetTemporary(tex.width,tex.height,0,RenderTextureFormat.ARGB32,RenderTextureReadWrite.sRGB);
            Texture2D png=null;
            try{
                GL.sRGBWrite=QualitySettings.activeColorSpace==ColorSpace.Linear;
                Graphics.Blit(tex,rt);RenderTexture.active=rt;
                png=new Texture2D(tex.width,tex.height,TextureFormat.RGBA32,false,false);
                png.ReadPixels(new Rect(0,0,tex.width,tex.height),0,0,false);png.Apply(false);
                var bytes=png.EncodeToPNG();
                Align();long offset=buffer.Position;bin.Write(bytes);
                image=Add(images,new Doc("mimeType","image/png","bufferView",View(offset),"name",tex.name));
                int result=Add(textures,new Doc("source",image));pictures.Add(tex,result);return result;
            }finally{
                RenderTexture.active=old;GL.sRGBWrite=srgb;
                RenderTexture.ReleaseTemporary(rt);if(png)UnityEngine.Object.DestroyImmediate(png);
            }
        }
        int Slot(Material m,bool hasUv) {
            int k=slots.IndexOf(m);
            if(k>=0)return k;
            slots.Add(m);
            var c=Color.white;
            if(m&&m.HasProperty("_BaseColor"))c=m.GetColor("_BaseColor").linear;
            else if(m&&m.HasProperty("_Color"))c=m.GetColor("_Color").linear;
            c=new Color(Mathf.Clamp01(c.r),Mathf.Clamp01(c.g),Mathf.Clamp01(c.b),Mathf.Clamp01(c.a));
            var pbr=new Doc("baseColorFactor",new[]{c.r,c.g,c.b,c.a},"metallicFactor",0,"roughnessFactor",1);
            var rec=new Doc("name",m?m.name:"Default","pbrMetallicRoughness",pbr);
            if(m){
                if(m.IsKeywordEnabled("_ALPHATEST_ON")||m.GetTag("RenderType",false)=="TransparentCutout"){
                    rec["alphaMode"]="MASK";rec["alphaCutoff"]=m.HasProperty("_Cutoff")?Mathf.Clamp01(m.GetFloat("_Cutoff")):.5f;
                }else if(m.renderQueue>=3000||c.a<.9999f)rec["alphaMode"]="BLEND";
                if(embed&&m.mainTexture&&hasUv){
                    pbr["baseColorTexture"]=new Doc("index",Image(m.mainTexture));
                    if(m.mainTextureScale!=Vector2.one||m.mainTextureOffset!=Vector2.zero)
                        note(m.name+" has texture tiling or offset. The Unity look retains it. The GLB uses UV0.");
                }
            }
            return Add(mats,rec);
        }
        internal void Append(Renderer renderer,Mesh mesh){
            SkinnedMeshRenderer skin=renderer as SkinnedMeshRenderer;
            bool skinned=skin&&skin.bones.Length>0;
            var node=nodes[indices[renderer.transform]];
            if(skinned){
                node=new Doc("name",renderer.name+" skin","skin",Skin(skin,mesh));
                roots.Add(Add(nodes,node));
            }
            var primitives=new List<Doc>();
            var desc=new Doc("name",mesh.name,"primitives",primitives);
            node["mesh"]=Add(meshes,desc);
            var materials=renderer.sharedMaterials;
            var pos=mesh.vertices;var normals=mesh.normals;var uv=mesh.uv;
            var colors=mesh.colors;var tangents=mesh.tangents;
            var weights=skinned?mesh.boneWeights:null;
            var world=toRoot*renderer.localToWorldMatrix;
            var maps=new List<int[]>();var shapes=new List<List<Doc>>();
            for(int slot=0;slot<mesh.subMeshCount;slot++){
                int[] ix=mesh.GetIndices(slot);
                if(ix.Length==0)continue;
                var table=new Dictionary<int,int>();var remap=new List<int>();
                for(int i=0;i<ix.Length;i++){
                    if(!table.TryGetValue(ix[i],out int id)){id=remap.Count;table.Add(ix[i],id);remap.Add(ix[i]);}
                    ix[i]=id;
                }
                for(int i=0;i<ix.Length;i+=3)(ix[i+1],ix[i+2])=(ix[i+2],ix[i+1]);
                int[] map=remap.ToArray();int size=map.Length;
                if((count+=size)>5000000)throw new InvalidDataException("Split the model. Rekala Studio accepts five million vertices across material slots.");
                foreach(int k in map){
                    var v=world.MultiplyPoint3x4(pos[k]);
                    if(!hasBounds){bounds=new Bounds(v,Vector3.zero);hasBounds=true;}else bounds.Encapsulate(v);
                }
                var atr=new Doc("POSITION",Position(map,pos));
                if(normals.Length>0)atr["NORMAL"]=Data(size,"VEC3",i=>{
                    var v=normals[map[i]];XYZ(v.sqrMagnitude<1e-12f?Vector3.up:v.normalized);
                });
                if(uv.Length>0||embed)atr["TEXCOORD_0"]=Data(size,"VEC2",i=>{
                    var v=uv.Length>0?uv[map[i]]:Vector2.zero;F(v.x);F(1-v.y);
                });
                if(colors.Length>0)atr["COLOR_0"]=Data(size,"VEC4",i=>{
                    Color v=colors[map[i]];F(Mathf.Clamp01(v.r));F(Mathf.Clamp01(v.g));F(Mathf.Clamp01(v.b));F(Mathf.Clamp01(v.a));
                });
                if(tangents.Length>0&&normals.Length>0)atr["TANGENT"]=Data(size,"VEC4",i=>{
                    Vector4 t=tangents[map[i]]; Vector3 v=t;
                    XYZ(v.sqrMagnitude<1e-12f?Vector3.right:v.normalized);F(t.w<0?-1:1);
                });
                if(skinned){
                    atr["JOINTS_0"]=Data(size,"VEC4",i=>{
                        var b=weights[map[i]];
                        void Joint(int j,float w){
                            if(w>0&&(j<0||j>=mesh.bindposeCount))throw new InvalidDataException("Invalid joint on "+mesh.name);
                            bin.Write((ushort)(w>0?j:0));
                        }
                        Joint(b.boneIndex0,b.weight0);Joint(b.boneIndex1,b.weight1);
                        Joint(b.boneIndex2,b.weight2);Joint(b.boneIndex3,b.weight3);
                    },5123);
                    atr["WEIGHTS_0"]=Data(size,"VEC4",i=>{
                        var b=weights[map[i]];var sum=b.weight0+b.weight1+b.weight2+b.weight3;
                        if(sum<=0||Mathf.Min(Mathf.Min(b.weight0,b.weight1),Mathf.Min(b.weight2,b.weight3))<0)
                            throw new InvalidDataException("Unweighted or negative vertex on "+mesh.name);
                        F(b.weight0/sum);F(b.weight1/sum);F(b.weight2/sum);F(b.weight3/sum);
                    });
                }
                var primitive=new Doc("attributes",atr,"indices",Data(ix.Length,"SCALAR",i=>bin.Write(ix[i]),5125,34963),
                    "material",Slot(slot<materials.Length?materials[slot]:null,uv.Length>0));
                primitives.Add(primitive);
                if(mesh.blendShapeCount>0){
                    var targets=new List<Doc>();primitive["targets"]=targets;shapes.Add(targets);maps.Add(map);
                }
            }
            if(mesh.blendShapeCount==0)return;
            var names=new string[mesh.blendShapeCount];
            var dv=new Vector3[pos.Length];var dn=new Vector3[pos.Length];
            for(int s=0;s<names.Length;s++){
                names[s]=mesh.GetBlendShapeName(s);
                int frame=mesh.GetBlendShapeFrameCount(s)-1;
                float weight=mesh.GetBlendShapeFrameWeight(s,frame);
                if(weight<=0)throw new InvalidDataException("Use positive final weight for "+names[s]);
                mesh.GetBlendShapeFrameVertices(s,frame,dv,dn,null);
                for(int j=0;j<maps.Count;j++){
                    var map=maps[j];int nv=normals.Length==0?-1:Delta(map,dn,100/weight,false);
                    var d=new Doc("POSITION",Delta(map,dv,100/weight,true));
                    if(nv>=0)d["NORMAL"]=nv;
                    if((targetBytes+=(long)map.Length*(nv>=0?24:12))>1200000000)
                        throw new InvalidDataException("Too much morph data. Split the face from the body.");
                    shapes[j].Add(d);
                }
            }
            desc["extras"]=new Doc("targetNames",names);
        }
        internal void Write(string file){
            Align();long n=buffer.Length;
            Doc gltf=new Doc("asset",new Doc("version","2.0","generator","Rekala Studio Creator SDK"),
                "scene",0,"scenes",new[]{new Doc("nodes",roots)},"nodes",nodes,"meshes",meshes,
                "materials",mats,"buffers",new[]{new Doc("byteLength",(int)n)},"bufferViews",views,"accessors",access);
            if(skins.Count>0)gltf["skins"]=skins;
            if(images.Count>0){gltf["images"]=images;gltf["textures"]=textures;}
            byte[] json=Encoding.UTF8.GetBytes(gltf.ToString());
            int length=(json.Length+3)&~3;
            if(length>64*1024*1024||length+28+n>512L*1024*1024)throw new IOException("Model exceeds Rekala Studio size limits.");
            using(var output=new BinaryWriter(File.Open(file,FileMode.CreateNew))){
                output.Write(0x46546c67);output.Write(2);output.Write((int)(28+length+n));
                output.Write(length);output.Write(0x4e4f534a);output.Write(json);
                for(int j=json.Length;j<length;j++)output.Write((byte)32);
                output.Write((int)n);output.Write(0x004e4942);bin.Flush();buffer.Position=0;
                buffer.CopyTo(output.BaseStream);
            }
        }
    }
}
#endif
