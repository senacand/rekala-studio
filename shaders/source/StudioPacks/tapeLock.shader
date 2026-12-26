Shader "Hidden/RekalaStudio/Packs/tapeLock" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"
            #include "FullFrame.hlsl"
            float _P_breakup, _P_noise, _P_fringe, _P_light, _P_speed, _P_phase;

float4 Pixel(float4 pos:SV_POSITION):SV_Target{
    float2 uv=pos.xy/_Size.xy;
    float2 p=(uv-.5)*float2(2*_Size.z,-2);
    float t=_P_phase+_Seconds*_P_speed;
    float tear=hash(float2(floor(p.y*307.0),floor(t*45.0)));
    float part=hash(float2(floor(p.y*13.0),floor(t*22.0)));
    float flutter=_P_breakup*(.75+.5*part);
    float2 st=uv;
    st.x+=flutter*((part-.5)*.045+(tear-.5)*.012)*.39;
    float2 shift=float2(flutter*(.027+.011*tear)*.25*_P_fringe,0);
    float4 center=cropLod(st,0),a=cropLod(st+shift,0),b=cropLod(st-shift,0);
    float3 ghost=float3(1.,.055,.46)*a.a+float3(.03,.7,1.)*b.a;
    float glow=_P_light*(.23*srcLod(st,log2(_Size.y/40.)).a+.051*srcLod(st,log2(_Size.y/16.)).a);
    float scan=1.-_P_noise*(.016-.016*sin(p.y*853.)+.11*flutter*tear);
    float3 signal=lerp(center.rgb,float3(a.r,center.g,b.b),saturate(flutter));
    float3 color=signal*scan*center.a+(1.-center.a)*(glow+flutter*.83*ghost);
    float alpha=saturate(max(center.a,max(color.r,max(color.g,color.b))));
    return float4(color/max(.001,alpha),alpha);
}
            ENDHLSL
        }
    }
    Fallback Off
}
