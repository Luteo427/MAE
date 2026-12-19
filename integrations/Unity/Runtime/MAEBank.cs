using System;
using System.IO;
using System.Runtime.InteropServices;
using UnityEngine;

namespace MAE {
    public sealed class MAEBank : MonoBehaviour {
        [Tooltip("Bank path relative to StreamingAssets")] public string bankFile = "Main.maebank";
        public ushort liveUpdatePort;
        private ulong context;
        internal static class Native {
            [DllImport(Library, CallingConvention=CallingConvention.Cdecl)] internal static extern int mae_named_parameter(ulong c,ulong id,[MarshalAs(UnmanagedType.LPUTF8Str)] string name,float value);
            const string Library = "mae";
            [DllImport(Library, CallingConvention=CallingConvention.Cdecl)] internal static extern int mae_live(ulong c,ushort port);
            [DllImport(Library, CallingConvention=CallingConvention.Cdecl)] internal static extern ulong mae_open([MarshalAs(UnmanagedType.LPUTF8Str)] string path);
            [DllImport(Library, CallingConvention=CallingConvention.Cdecl)] internal static extern int mae_close(ulong c);
            [DllImport(Library, CallingConvention=CallingConvention.Cdecl)] internal static extern int mae_update(ulong c);
            [DllImport(Library, CallingConvention=CallingConvention.Cdecl)] internal static extern ulong mae_play(ulong c,[MarshalAs(UnmanagedType.LPUTF8Str)] string path,float value);
            [DllImport(Library, CallingConvention=CallingConvention.Cdecl)] internal static extern int mae_stop(ulong c,ulong id);
            [DllImport(Library, CallingConvention=CallingConvention.Cdecl)] internal static extern int mae_parameter(ulong c,ulong id,float p);
            [DllImport(Library, CallingConvention=CallingConvention.Cdecl)] internal static extern int mae_position(ulong c,ulong id,float x,float y,float z);
            [DllImport(Library, CallingConvention=CallingConvention.Cdecl)] internal static extern int mae_snapshot(ulong c,uint index);
            [DllImport(Library, CallingConvention=CallingConvention.Cdecl)] internal static extern int mae_global(ulong c,[MarshalAs(UnmanagedType.LPUTF8Str)] string name,float value);
            [DllImport(Library, CallingConvention=CallingConvention.Cdecl)] internal static extern IntPtr mae_error();
        }
        public bool Load() {
            if(context!=0) return true;
            if(Application.platform!=RuntimePlatform.WindowsPlayer && Application.platform!=RuntimePlatform.WindowsEditor) return false;
            context=Native.mae_open(Path.Combine(Application.streamingAssetsPath,bankFile));
            if(context==0) Debug.LogError(Marshal.PtrToStringAnsi(Native.mae_error()),this);
            if(context!=0 && liveUpdatePort!=0 && Native.mae_live(context,liveUpdatePort)==0) Debug.LogWarning("MAE live port unavailable",this);
            return context!=0;
        }
        void Update(){if(context!=0) Native.mae_update(context);}
        void OnDisable(){if(context!=0){Native.mae_close(context);context=0;}}
        public ulong Play(string path,float parameter=0){return isActiveAndEnabled && Load()?Native.mae_play(context,path,parameter):0;}
        public bool Stop(ulong id){return context!=0 && Native.mae_stop(context,id)!=0;}
        public bool SetNamedParameter(ulong id,string name,float value){return context!=0 && Native.mae_named_parameter(context,id,name,value)!=0;}
        public bool SetParameter(ulong id,float value){return context!=0 && Native.mae_parameter(context,id,value)!=0;}
        public bool SetPosition(ulong id,Vector3 relative){return context!=0 && Native.mae_position(context,id,relative.x,relative.y,relative.z)!=0;}
        public bool SetGlobal(string name,float value){return Load() && Native.mae_global(context,name,value)!=0;}
        public bool Recall(uint index){return Load() && Native.mae_snapshot(context,index)!=0;}
    }
}
