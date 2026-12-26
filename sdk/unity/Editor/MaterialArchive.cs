#if UNITY_EDITOR
using System;
using System.IO;
using System.Collections.Generic;
using System.Security.Cryptography;
using System.Text;
using UnityEditor;
using UnityEngine;
using UnityEngine.Rendering;

namespace RekalaStudio.Creator {
    // Collect only data the native renderer consumes. The archive has no paths,
    // scripts, AssetBundles, compiled platform shaders or Unity object references.
    internal sealed class MaterialArchive : IDisposable {
        const int MiB = 1 << 20;
        static readonly string[] Scalars = {
            "_LightMinLimit", "_LightMaxLimit", "_AsUnlit", "_ShadowBorder", "_ShadowBlur",
            "_Shadow2ndBorder", "_Shadow2ndBlur", "_Shadow3rdBorder", "_Shadow3rdBlur",
            "_ShadowBorderRange", "_UseShadow", "_ShadowStrength", "_AAStrength", "_ShadowMainStrength",
            "_ShadowEnvStrength", "_MonochromeLighting", "_UseMain2ndTex", "_Main2ndTexBlendMode",
            "_Main2ndTex_Cull", "_UseBumpMap", "_BumpScale", "_UseMatCap", "_MatCapBlend",
            "_MatCapBlendMode", "_UseRim", "_AlphaMaskMode", "_RimBorder", "_RimBlur",
            "_RimFresnelPower", "_RimEnableLighting", "_UseReflection", "_Metallic", "_Smoothness",
            "_Cull", "_OutlineWidth", "_OutlineEnableLighting", "_OutlineFixWidth", "_AlphaMaskScale",
            "_AlphaMaskValue", "_UseEmission", "_Cutoff"
        };
        static readonly string[] Colors = {
            "_Color", "_ShadowColor", "_Shadow2ndColor", "_Shadow3rdColor", "_ShadowBorderColor",
            "_Color2nd", "_MatCapColor", "_RimColor", "_OutlineColor", "_EmissionColor"
        };
        static readonly string[] Textures = {
            "_MainTex", "_ShadowStrengthMask", "_Main2ndTex", "_MatCapTex", "_MatCapBlendMask",
            "_BumpMap", "_AlphaMask", "_OutlineWidthMask", "_MetallicGlossMap", "_SmoothnessTex",
            "_ReflectionColorTex"
        };
        readonly List<Doc> images = new List<Doc>();
        readonly Dictionary<Texture,string> known = new Dictionary<Texture,string>();
        readonly FileStream payload;
        long totalPixels;

        MaterialArchive(string file) {
            payload = new FileStream(file,FileMode.CreateNew,FileAccess.ReadWrite,FileShare.None,
                                     65536,FileOptions.DeleteOnClose|FileOptions.SequentialScan);
        }
        public void Dispose() => payload.Dispose();

        static string Family(Material material) {
            if(!material || !material.shader) return "GLB";
            var source = material.shader.name;
            if(source.StartsWith("Hidden/",StringComparison.Ordinal)) source = source.Substring(7);
            if(!source.StartsWith("lilToon",StringComparison.Ordinal)) return "GLB";
            if(source.Contains("Fur") || source.Contains("Gem") || source.Contains("FakeShadow")
               || source.Contains("OutlineOnly") || source.Contains("Refraction")) return "GLB";
            var variant = source.Contains("Cutout") ? "Cutout" :
                          source.Contains("Transparent") || material.renderQueue>=3000 ? "Transparent" : "";
            if(source.Contains("Outline") || (material.HasProperty("_UseOutline") &&
               material.GetFloat("_UseOutline")>.5f)) variant += "Outline";
            return variant.Length==0 ? "lilToon" : "lilToon/"+variant;
        }
        internal static bool Supports(Material material) => Family(material)!="GLB";

        Doc Capture(Material m) {
            var shader = Family(m);
            var slot = new Doc("name",m?m.name:"Default","shader",shader);
            if (shader=="GLB") return slot;
            var values = new Doc();
            var colors = new Doc();
            var textures = new Doc();
            var transform = new Doc();
            foreach(var key in Scalars) if(m.HasProperty(key)) values[key] = m.GetFloat(key);
            foreach(var key in Colors) {
                if(!m.HasProperty(key)) continue;
                var c=m.GetColor(key);
                colors[key]=new[]{c.r,c.g,c.b,c.a};
            }
            foreach(var key in Textures) {
                if(!m.HasProperty(key)) continue;
                var texture=m.GetTexture(key);
                if(!texture) continue;
                textures[key]=Image(texture);
                var scale=m.GetTextureScale(key);
                var offset=m.GetTextureOffset(key);
                transform[key]=new[]{scale.x,scale.y,offset.x,offset.y};
            }
            slot["values"]=values;
            slot["colors"]=colors;
            slot["textures"]=textures;
            slot["uv"]=transform;
            return slot;
        }

        string Image(Texture tex) {
            if(known.TryGetValue(tex,out string key)) return key;
            if(tex.dimension!=TextureDimension.Tex2D || SystemInfo.graphicsDeviceType==GraphicsDeviceType.Null)
                throw new InvalidDataException("Export 2D textures with graphics enabled.");
            var pixels=checked((long)tex.width*tex.height);
            if(tex.width>8192 || tex.height>8192 || pixels>32*MiB)
                throw new InvalidDataException("Reduce "+tex.name+" to 8192 pixels per side and 32 megapixels or less.");
            totalPixels+=pixels;
            if(images.Count>=256 || totalPixels>128*MiB)
                throw new InvalidDataException("Use fewer or smaller textures. Each Rekala Look supports 256 images and 128 megapixels in total.");

            var previous=RenderTexture.active;
            bool srgb=GL.sRGBWrite;
            bool color=tex.isDataSRGB;
            var mode=color?RenderTextureReadWrite.sRGB:RenderTextureReadWrite.Linear;
            var rt=RenderTexture.GetTemporary(tex.width,tex.height,0,RenderTextureFormat.ARGB32,mode);
            Texture2D png=null;
            try {
                GL.sRGBWrite=color&&QualitySettings.activeColorSpace==ColorSpace.Linear;
                Graphics.Blit(tex,rt);
                RenderTexture.active=rt;
                png=new Texture2D(tex.width,tex.height,TextureFormat.RGBA32,false,!color);
                png.ReadPixels(new Rect(0,0,tex.width,tex.height),0,0,false);
                var sourcePath=AssetDatabase.GetAssetPath(tex);
                if(!String.IsNullOrEmpty(sourcePath) && AssetImporter.GetAtPath(sourcePath) is TextureImporter importer
                   && importer.textureType==TextureImporterType.NormalMap) {
                    // Normalize Unity's RG and DXT5nm encodings to a single RG pair.
                    var p=png.GetPixels32();
                    for(int i=0;i<p.Length;i++){
                        p[i].r=(byte)((p[i].r*p[i].a+127)/255);
                        p[i].a=255;
                    }
                    png.SetPixels32(p);
                }
                png.Apply(false);
                var bytes=png.EncodeToPNG();
                if(bytes==null || bytes.Length>128*MiB || payload.Length+bytes.Length>512*MiB)
                    throw new InvalidDataException("Reduce the material textures. Rekala Look supports 128 MiB per image and 512 MiB per file.");
                key="$map:"+images.Count.ToString(System.Globalization.CultureInfo.InvariantCulture);
                string hash;
                using(var sha=SHA256.Create()) hash=BitConverter.ToString(sha.ComputeHash(bytes)).Replace("-","").ToLowerInvariant();
                images.Add(new Doc("offset",checked((int)payload.Position),"length",bytes.Length,"sha256",hash));
                payload.Write(bytes,0,bytes.Length);
                known.Add(tex,key);
                return key;
            } finally {
                RenderTexture.active=previous;
                GL.sRGBWrite=srgb;
                RenderTexture.ReleaseTemporary(rt);
                if(png) UnityEngine.Object.DestroyImmediate(png);
            }
        }

        internal static void Write(string folder,string name,IReadOnlyList<Material> materials) {
            using(var archive=new MaterialArchive(Path.Combine(folder,"images.tmp"))) {
                var slots=new List<Doc>();
                foreach(var m in materials) slots.Add(archive.Capture(m));
                var header=new Doc("kind","unity","description","Materials for "+name,
                    "materialFormat","rekala/png-v1","materials",slots,"images",archive.images,"parameters",new Doc[0]);
                var bytes=Encoding.UTF8.GetBytes(header.ToString());
                if(bytes.Length>2*MiB || 8+bytes.Length+archive.payload.Length>512*MiB)
                    throw new InvalidDataException("Split the materials across smaller models.");
                using(var output=new BinaryWriter(File.Open(Path.Combine(folder,name+".rekalalook"),FileMode.CreateNew,FileAccess.Write))) {
                    output.Write(new byte[]{77,86,76,49}); // MVL1
                    output.Write(bytes.Length);
                    output.Write(bytes);
                    output.Flush();
                    archive.payload.Position=0;
                    archive.payload.CopyTo(output.BaseStream);
                }
            }
        }
    }
}
#endif
