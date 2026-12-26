#if UNITY_EDITOR
using System;
using System.IO;
using UnityEditor;
using UnityEngine;

namespace RekalaStudio.Creator {
    public sealed class StudioExportWindow : EditorWindow {
        const string FolderKey="RekalaStudio.Creator.LastExportFolder";
        [SerializeField] GameObject root;
        [SerializeField] ExportOptions opts=new ExportOptions();
        [SerializeField] Vector2 scroll;
        string folder,done,error;
        ExportReport report;
        static Color Orange=>EditorGUIUtility.isProSkin?new Color32(255,120,87,255):new Color32(185,51,20,255);
        static Color Teal=>EditorGUIUtility.isProSkin?new Color32(142,233,220,255):new Color32(0,87,79,255);

        [MenuItem("Tools/Rekala Studio/Export model…")]
        [MenuItem("GameObject/Rekala Studio/Export model…",false,49)]
        public static void Open(){
            var window=GetWindow<StudioExportWindow>();
            window.titleContent=new GUIContent("Rekala Studio");
            window.root=Selection.activeGameObject;
            window.Refresh();
            window.Show();
        }
        void OnEnable(){
            minSize=new Vector2(406,410);
            folder=EditorPrefs.GetString(FolderKey,Environment.GetFolderPath(Environment.SpecialFolder.MyDocuments));
            Undo.undoRedoPerformed+=Refresh;
        }
        void OnDisable(){Undo.undoRedoPerformed-=Refresh;}
        void OnHierarchyChange(){report=null;Repaint();}
        void OnProjectChange(){report=null;Repaint();}
        void Refresh(){error=done=null;report=null;Repaint();}
        static void Heading(string text,Color color,int size=13){
            var style=new GUIStyle(EditorStyles.boldLabel){fontSize=size,wordWrap=true};
            style.normal.textColor=color;
            GUILayout.Label(text,style);
        }
        static void Info(string body){GUILayout.Label(body,EditorStyles.wordWrappedLabel);}
        void OnGUI(){
            using(var layout=new EditorGUILayout.VerticalScope(new GUIStyle{padding=new RectOffset(14,14,13,12)})){
                Heading("Export model to Rekala Studio",Orange,18);
                Info("Open the exported .rekalascene in Rekala Studio to get an editable Scene with a camera, light and model.");
                GUILayout.Space(11);
                using(var panel=new EditorGUILayout.ScrollViewScope(scroll)){
                    scroll=panel.scrollPosition;
                    DrawModel();
                    if(!String.IsNullOrEmpty(error))EditorGUILayout.HelpBox(error,MessageType.Error);
                    if(!String.IsNullOrEmpty(done)){
                        GUILayout.Space(10);
                        Heading("Model exported",Teal);
                        Info(done);
                        if(GUILayout.Button("Show in folder"))EditorUtility.RevealInFinder(done);
                    }
                }
                GUILayout.Space(10);
                using(new EditorGUILayout.HorizontalScope()){
                    GUILayout.Label(String.IsNullOrEmpty(folder)?"Choose a folder":folder,EditorStyles.wordWrappedLabel,GUILayout.ExpandWidth(true));
                    if(GUILayout.Button("Browse…",GUILayout.Width(87)))PickFolder();
                }
                Info("Each export creates a new folder. Earlier exports stay intact.");
                GUILayout.Space(6);
                using(new EditorGUI.DisabledScope(report==null||!report.Ready||EditorApplication.isCompiling||
                                                  EditorApplication.isPlayingOrWillChangePlaymode)){
                    if(GUILayout.Button("Export model",GUILayout.Height(33)))Export();
                }
            }
        }
        void DrawModel(){
            Heading("Model root",Teal);
            EditorGUI.BeginChangeCheck();
            using(new EditorGUILayout.HorizontalScope()){
                root=EditorGUILayout.ObjectField(root,typeof(GameObject),true) as GameObject;
                using(new EditorGUI.DisabledScope(!Selection.activeGameObject))
                    if(GUILayout.Button("Use selection",GUILayout.Width(101))){root=Selection.activeGameObject;GUI.changed=true;}
            }
            Info("Choose the object that contains the meshes and skeleton. Its pivot becomes the model’s origin.");
            GUILayout.Space(11);
            opts.includeMaterials=EditorGUILayout.ToggleLeft("Include lilToon shading and textures (.rekalalook)",opts.includeMaterials);
            opts.embedImages=EditorGUILayout.ToggleLeft("Embed base textures in the GLB",opts.embedImages);
            if(opts.includeMaterials) Info("Rekala Studio reads supported lilToon settings. Other shaders use the base color and texture from the GLB.");
            opts.includeHidden=EditorGUILayout.ToggleLeft("Include hidden meshes",opts.includeHidden);
            opts.seconds=EditorGUILayout.IntField("Scene duration (seconds)",opts.seconds);
            if(EditorGUI.EndChangeCheck())Refresh();
            GUILayout.Space(10);
            using(new EditorGUILayout.HorizontalScope()){
                Heading("Export check",Teal);
                if(GUILayout.Button("Check again",GUILayout.Width(100)))Refresh();
            }
            if(report==null&&string.IsNullOrEmpty(error)){
                try{report=StudioExporter.Check(root,opts);}catch(Exception ex){error=ex.Message;}
            }
            if(report==null)return;
            if(root){
                Info($"{report.meshes} meshes    {report.triangles:N0} triangles    {report.slots} materials");
                Info($"{report.joints} joints    {report.shapes} blendshapes");
            }
            foreach(var e in report.errors)EditorGUILayout.HelpBox(e,root?MessageType.Error:MessageType.Info);
            foreach(var n in report.notes)EditorGUILayout.HelpBox(n,MessageType.Warning);
        }

        bool PickFolder(){
            var next=EditorUtility.OpenFolderPanel("Export model",Directory.Exists(folder)?folder:"","");
            if(String.IsNullOrEmpty(next))return false;
            folder=next;
            EditorPrefs.SetString(FolderKey,folder);
            Refresh();
            return true;
        }
        void Export(){
            try{
                if(!Directory.Exists(folder)&&!PickFolder())return;
                done=error=null;
                report=StudioExporter.Export(root,folder,opts,(title,pct)=>EditorUtility.DisplayProgressBar("Rekala Studio",title,pct));
                done=report.folder;
                scroll.y=float.MaxValue;
            }catch(Exception ex){
                error=ex.Message;
                Debug.LogException(ex);
                scroll.y=float.MaxValue;
            }finally{
                EditorUtility.ClearProgressBar();
                Repaint();
            }
        }
    }
}
#endif
