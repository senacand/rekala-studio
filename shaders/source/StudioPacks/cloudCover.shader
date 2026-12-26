Shader "Hidden/RekalaStudio/Packs/cloudCover" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"
            #include "FullFrame.hlsl"
            float _Scene_speed, _Scene_phase, _Scene_horizon, _Scene_scale, _Scene_direction, _Scene_elevation, _Scene_amount, _Scene_haze, _Scene_dusk, _Scene_exposure;

#include "Sky.hlsl"
float4 Pixel(float4 pos:SV_POSITION):SV_Target{
    float3 d=ViewRay(pos);
    float t=(_Seconds*_Scene_speed+_Scene_phase)*.058;
    float h=d.y+_Scene_horizon;
    float2 q=(d.xz/max(.075,h+.31))*_Scene_scale+float2(t,.12*t);
    float angle=radians(_Scene_direction);
    float3 light=normalize(float3(sin(angle),_Scene_elevation,cos(angle)));
    float2 offset=light.xz*.122;
    float dist=length(light-d);
    float field=Clouds(q);
    float cap=Clouds(q+offset);
    float a=smoothstep(.51-.34*_Scene_amount,.72-.32*_Scene_amount,field);
    float rim=saturate((field-cap)*4.)*smoothstep(.4,.8,field);
    float3 sky=lerp(float3(.73,.92,.98),float3(.133,.44,.8),saturate(1.55*h));
    float3 cloud=lerp(float3(.68,.8,.93),float3(.95,.997,1.),saturate(.14+.61*field+rim));
    float3 c=lerp(sky,cloud,a)*lerp(float3(1,1,1),float3(.62,.42,.66),_Scene_dusk);
    c+=_Scene_dusk*float3(.57,.21,.087)*bell(h*3.3);
    c+=float3(1.,.92,.84)*(bell(dist*3.)*(.26+.37*rim)+bell(dist*12.)*.94);
    float haze=exp(-max(.0,h)*6.)*_Scene_haze;
    c=lerp(c,lerp(float3(.899,.955,.99),float3(.8,.65,.68),_Scene_dusk),saturate(haze));
    return float4(c*_Scene_exposure,1.);
}
            ENDHLSL
        }
    }
    Fallback Off
}
