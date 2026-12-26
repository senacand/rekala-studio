// SPDX-License-Identifier: MPL-2.0
#if UNITY_EDITOR
using System;
using System.IO;
using System.Linq;
using UnityEngine;
using UnityEditor;
using UnityEngine.Rendering;
using RekalaStudio.Creator;

// Runs only in a disposable kit project. Never shipped inside the unitypackage.
public static class PackageCheck {
    static void Check(bool ok,string message){ if(!ok)throw new InvalidOperationException(message); }
    const string sdk="Assets/Rekala Studio Creator";
    public static void Package(){
        var path=Path.GetFullPath("Rekala-Studio-Creator-"+StudioExporter.Version+".unitypackage");
        // Never include an example .mat created during QA or the project test scripts.
        var files=new[]{
            "Editor/RekalaStudio.Creator.Editor.asmdef","Editor/MaterialArchive.cs",
            "Editor/StudioGlb.cs","Editor/StudioExporter.cs","Editor/StudioExportWindow.cs"
        }.Select(f=>sdk+"/"+f).ToArray();
        Check(files.All(File.Exists),"Incomplete SDK staging directory");
        UnityEditor.AssetPackage.Package.Export(new UnityEditor.AssetPackage.ExportPackageParameters(
            files,path,"",ExportPackageOptions.Default));
        Debug.Log("Rekala Studio SDK packaged "+path);
    }
    public static void Run(){
        Check(File.Exists(".rekala-sdk-staging"),"Use a disposable test project.");
        Check(Shader.Find("lilToon"),"Install lilToon in the test project.");
        Package();
        Exercise();
    }
    public static void Exercise(){
        var dir=Path.GetFullPath("Smoke-"+DateTime.UtcNow.ToString("yyyyMMdd-HHmmss"));
        Directory.CreateDirectory(dir);
        File.Copy("Newsprint.rekalalook",Path.Combine(dir,"Newsprint.rekalalook"));
        var obj=new GameObject("Beat box");
        var folder="Assets/Test"+Guid.NewGuid().ToString("N");
        AssetDatabase.CreateFolder("Assets",Path.GetFileName(folder));
        Material Paint(string name,Color c){
            var mat=new Material(Shader.Find("lilToon")){name=name};
            mat.SetColor("_Color",c);
            mat.SetFloat("_AsUnlit",.95f);
            mat.SetFloat("_LightMinLimit",.85f);
            AssetDatabase.CreateAsset(mat,folder+"/"+name+".mat");return mat;
        }
        Color C(string hex){ColorUtility.TryParseHtmlString("#"+hex,out var c);return c;}
        var dark=Paint("Night",C("283044"));var red=Paint("Coral",C("FF6C45"));var sky=Paint("Teal",C("67DCCC"));
        var cream=Paint("Paper",C("F8EDD6"));var panel=Paint("Inset",C("141824"));
        Transform Piece(string label, Vector3 p,Vector3 size,Material m,PrimitiveType type=PrimitiveType.Cube){
            var go=GameObject.CreatePrimitive(type);
            go.name=label;go.transform.SetParent(obj.transform,false);
            go.transform.localPosition=p;go.transform.localScale=size;
            go.GetComponent<MeshRenderer>().sharedMaterial=m;return go.transform;
        }
        Piece("Body",Vector3.zero,new Vector3(2.5f,1.46f,.42f),dark);
        Piece("Cover",new Vector3(0,0,-.225f),new Vector3(2.43f,1.4f,.045f),cream);
        Piece("Display",new Vector3(-.43f,.31f,-.27f),new Vector3(1.33f,.55f,.05f),panel);
        for(int i=0;i<15;i++){
            float h=.08f+.285f*Mathf.Pow(Mathf.Sin(i*.42f),2);
            Piece("Meter "+i,new Vector3(-1f+i*.081f,.31f,-.311f),new Vector3(.048f,h,.044f),i==12?red:sky);
        }
        Piece("Wheel",new Vector3(.735f,.31f,-.32f),new Vector3(.55f,.11f,.55f),red,PrimitiveType.Cylinder).localRotation=Quaternion.Euler(90,0,0);
        Piece("Dial",new Vector3(.795f,.445f,-.438f),new Vector3(.04f,.16f,.025f),cream).localRotation=Quaternion.Euler(0,0,-23);
        for(int i=0;i<8;i++)Piece("Pad "+i,new Vector3(-.952f+i*.275f,-.53f,-.3f),new Vector3(.216f,.17f,.12f),i%3==0?red:dark);
        // A two-joint ribbon with a narrow sparse target, UVs and two material slots.
        var a=new GameObject("Left").transform;var b=new GameObject("Right").transform;
        a.SetParent(obj.transform,false);b.SetParent(a,false);b.localPosition=new Vector3(.43f,-.223f,-.28f);
        var r=new GameObject("Level").AddComponent<SkinnedMeshRenderer>();r.transform.SetParent(obj.transform,false);
        var mesh=new Mesh{name="Signal"};
        var v=new Vector3[34];var uv=new Vector2[v.Length];var w=new BoneWeight[v.Length];
        var tri=new int[96];
        for(int i=0;i<17;i++){
            for(int j=0;j<2;j++){
                int k=2*i+j;v[k]=new Vector3(-1.06f+.1325f*i,-.3375f+j*.20f,-.307f);
                uv[k]=new Vector2(i/16f,j);w[k]=new BoneWeight{boneIndex0=i<9?0:1,weight0=1};
            }
            if(i<16){int t=i*2;Array.Copy(new[]{t,t+1,t+2,t+1,t+3,t+2},0,tri,i*6,6);}
        }
        mesh.vertices=v;mesh.uv=uv;mesh.subMeshCount=2;
        mesh.SetTriangles(tri.Take(48).ToArray(),0);mesh.SetTriangles(tri.Skip(48).ToArray(),1);
        mesh.RecalculateNormals();mesh.RecalculateTangents();mesh.bindposes=new[]{a.worldToLocalMatrix,b.worldToLocalMatrix};
        mesh.boneWeights=w;
        var d=new Vector3[v.Length];d[7]=new Vector3(0,.53f,0);mesh.AddBlendShapeFrame("Pulse",100,d,null,null);
        var e=v.Select(point=>new Vector3(0,.08f,0)).ToArray();mesh.AddBlendShapeFrame("Lift",100,e,null,null);
        var tex=new Texture2D(8,8);tex.SetPixels(Enumerable.Range(0,64).Select(i=>i<32?C("45A19A"):C("86FFE2")).ToArray());tex.Apply();
        AssetDatabase.CreateAsset(tex,folder+"/texture.asset");
        var stripe=new Material(Shader.Find("lilToon")){name="Mint"};
        stripe.SetTexture("_MainTex",tex);stripe.SetFloat("_AsUnlit",1f);
        AssetDatabase.CreateAsset(stripe,folder+"/Mint.mat");
        r.bones=new[]{a,b};r.rootBone=a;r.sharedMesh=mesh;r.sharedMaterials=new[]{stripe,red};
        obj.transform.SetPositionAndRotation(new Vector3(22,0,0),Quaternion.Euler(0,33,0));
        AssetDatabase.SaveAssets();
        var opt=new ExportOptions{seconds=2};
        var rejected=StudioExporter.Check(r.gameObject,opt);
        Check(!rejected.Ready&&rejected.errors.Any(x=>x.Contains("Include")),"Missing parent diagnostic");
        var ok=StudioExporter.Check(obj,opt);
        Check(ok.Ready&&ok.joints==2&&ok.shapes==2&&ok.slots==6,ok.ToString()+" / "+ok.slots);
        var result=StudioExporter.Export(obj,dir,opt);
        Check(File.Exists(Path.Combine(result.folder,"Beat box.rekalalook")),"Missing Unity material");
        Check(!File.Exists(Path.Combine(result.folder,"images.tmp")),"Leaked scratch file");
        opt.includeMaterials=false;
        var second=StudioExporter.Export(obj,dir,opt);
        Check(second.folder!=result.folder&&!File.Exists(Path.Combine(second.folder,"Beat box.rekalalook")),"Folder collision");
        Check(obj.transform.position.x==22&&r.bones[1]==b&&r.sharedMesh==mesh,"Touched source");
        File.WriteAllText("LastSmoke.txt",dir);
        Debug.Log("Rekala Studio SDK PASS "+dir);
    }
}
#endif
