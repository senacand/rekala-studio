// Cameras can supply tagged 3D subjects. Flat sources use their alpha.
// A luma key works for opaque photos and video with no separate mask.
Texture2D<float4> _Subject, _CameraSource;
SamplerState sampler_Subject;
float _P_matte, _P_threshold, _P_softness;
float alphaAt(float2 st){
    float coverage=_Subject.SampleLevel(sampler_Subject,st,0).a;
    float4 c=srcLod(st,0);
    float v=dot(c.rgb,float3(.2126,.7152,.0722));
    float light=smoothstep(_P_threshold-_P_softness,_P_threshold+_P_softness,v);
    return _P_matte<.5?coverage:(_P_matte>1.5?1.-light:light)*c.a;
}
