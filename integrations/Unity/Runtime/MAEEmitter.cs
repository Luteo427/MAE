using UnityEngine;
namespace MAE {
    public sealed class MAEEmitter : MonoBehaviour {
        public MAEBank bank;
        public Transform listener;
        public string eventPath = "event:/Music/First light";
        [Range(0,1)] public float parameter;
        public bool playOnEnable = true;
        private ulong voice;
        void OnEnable(){if(playOnEnable) Play();}
        public void Play(){Stop();if(bank!=null){voice=bank.Play(eventPath,parameter);Update();}}
        public void Stop(){if(bank!=null && voice!=0) bank.Stop(voice);voice=0;}
        void OnDisable(){Stop();}
        void Update(){
            if(bank==null || voice==0) return;
            if(!bank.SetParameter(voice,parameter)){voice=0;return;}
            if(listener!=null) bank.SetPosition(voice,Quaternion.Inverse(listener.rotation)*(transform.position-listener.position));
        }
    }
}
