#ifndef STUDIO_SCREEN
#define STUDIO_SCREEN
struct ScreenPoint {
    float4 pos : SV_POSITION;
    float2 uv : TEXCOORD0;
};
ScreenPoint Full(uint id : SV_VertexID) {
    ScreenPoint o;
    o.uv=float2((id<<1)&2,id&2);
    o.pos=float4(o.uv*float2(2,-2)+float2(-1,1),0,1);
    return o;
}
Texture2D _Source;
SamplerState sampler_Source;
float4 _Size;
float4 Read(float2 p){return _Source.SampleLevel(sampler_Source,p,0);}
float4 Copy(ScreenPoint i):SV_Target {return Read(i.uv);}
float4 _A, _B, _C, _D;
float _Seconds,_Tick;
float Hash(float2 x,float3 basis){
    float3 q=frac(x.xyx*basis);
    q+=dot(q,q.yzx+33.33);
    return frac((q.x+q.y)*q.z);
}
#endif
