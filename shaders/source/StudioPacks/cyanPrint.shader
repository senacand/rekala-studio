Shader "Hidden/RekalaStudio/Packs/cyanPrint" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"
            #include "FullFrame.hlsl"
            float _P_speed, _P_phase, _P_amount, _P_red, _P_green, _P_blue, _P_grain, _P_mix;

#include "Subject.hlsl"
#define amount (_P_amount)
#define speed (_P_speed)

float4 Pixel(float4 pos:SV_POSITION):SV_Target{
    float2 uv=pos.xy/_Size.xy;
    float4 frag=0;
    float2 asp=float2(_Size.z,1),p=(uv-.5)*2.*asp;
    float4 src=srcAt(uv); float3 color=src.rgb;

    float grain=(hash(pos.xy+floor((_Seconds*speed+_P_phase)*24))-.5);
    float2 at=.5+(uv-.5)*.93;
    float a=alphaAt(at), b=alphaAt(at+float2(amount/_Size.z,.003));
    float3 field=lerp(float3(.036,.249,.424),float3(.15,.76,.882),.46+.35*uv.y+.14*p.x);
    field+=.115*bell(length(p)*.88);
    float3 card=lerp(field,float3(.055,.18,.35),.89*b);
    card=lerp(card,float3(_P_red,_P_green,_P_blue),a);

    frag=lerp(src,float4(card+grain*_P_grain,1),_P_mix);

    return frag;
}
            ENDHLSL
        }
    }
    Fallback Off
}
