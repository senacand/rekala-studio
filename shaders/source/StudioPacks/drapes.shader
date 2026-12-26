Shader "Hidden/RekalaStudio/Packs/drapes" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"
            #include "FullFrame.hlsl"
            float _P_open, _P_depth, _P_folds, _P_gold, _P_red, _P_green, _P_blue, _P_speed, _P_phase;

#include "Velour.hlsl"
float4 Pixel(float4 pos:SV_POSITION):SV_Target{
    float t=_P_phase+_P_speed*_Seconds;
    return StudioDrape(pos.xy/_Size.xy,_P_open,_P_depth,_P_folds,t,_P_gold,float3(_P_red,_P_green,_P_blue));
}
            ENDHLSL
        }
    }
    Fallback Off
}
