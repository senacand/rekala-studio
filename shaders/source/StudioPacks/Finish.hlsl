#include "../StudioLit.hlsl"
float _Seconds, _Tick;
float _P_mix;
float finishHash(float2 p){
    float3 p3=frac(p.xyx*float3(.1031,.1030,.0973));
    p3+=dot(p3,p3.yzx+33.33);
    return frac((p3.x+p3.y)*p3.z);
}
float2 plane(float2 coord,float angle){
    float s,c;sincos(radians(angle),s,c);
    return mul(float2x2(c,-s,s,c),coord);
}
float4 finishColor(float4 original,float3 styled){
    return float4(lerp(original.rgb,styled,_P_mix),original.a);
}
float3 glossNormal(Fragment i,float3 v){
    float3 n=i.normal*rsqrt(max(1.e-6,dot(i.normal,i.normal)));
    return dot(n,v)<0?-n:n;
}
float finishNoise(float2 q){
    float2 i=floor(q),f=smoothstep(0,1,frac(q));
    return lerp(lerp(finishHash(i),finishHash(i+float2(1,0)),f.x),
                lerp(finishHash(i+float2(0,1)),finishHash(i+1),f.x),f.y);
}
