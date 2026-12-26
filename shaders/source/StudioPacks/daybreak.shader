Shader "Hidden/RekalaStudio/Packs/daybreak" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"
            #include "FullFrame.hlsl"
            float _Scene_sun, _Scene_clouds, _Scene_direction, _Scene_elevation, _Scene_horizon, _Scene_exposure, _Scene_disk, _Scene_red, _Scene_green, _Scene_blue, _Scene_phase, _Scene_speed;

#include "Sky.hlsl"
float4 Pixel(float4 pos:SV_POSITION):SV_Target{
    float3 ray=ViewRay(pos);
    float altitude=ray.y+_Scene_horizon;
    float clock=(_Scene_phase+_Seconds*_Scene_speed)*.024;
    float day=_Scene_sun;
    float theta=radians(_Scene_direction);
    float3 light=normalize(float3(sin(theta),_Scene_elevation,cos(theta)));
    float dist=length(light-ray);
    float2 u=ray.xz/(max(.07,altitude)+.16);
    float field=Clouds(u*float2(1.34,2.12)+float2(clock,.12*clock));
    float weather=smoothstep(.262,.84,field+altitude*.18)*smoothstep(-.04,.24,altitude);
    float low=exp(-3.32*max(altitude-.046,0.));
    float3 evening=lerp(float3(.066,.078,.208),float3(.563,.632,.764),low);
    float3 morning=lerp(float3(.358,.59,.78),float3(1.,.784,.632),low);
    float3 c=lerp(evening,morning,day);
    c+=lerp(float3(.058,.087,.148),float3(1.,.608,.345),day)*.42*exp(-3.*dist);
    c-=weather*lerp(float3(.106,.088,.11),float3(.144,.132,.122),day)*_Scene_clouds;
    c+=lerp(float3(.108,.095,.159),float3(.116,.093,.079),day)*exp(-2.14*dist*dist);
    c+=smoothstep(.382,.41,field)*low*day*.034*_Scene_clouds*smoothstep(.0,.15,altitude);
    c=lerp(c,lerp(float3(.138,.17,.293),float3(.64,.567,.657),day),.86*smoothstep(.0,.56,-altitude));
    c+=.048*float3(.31,.56,1.)*cos(3.1*ray.x-3.*altitude);
    c+=float3(1.,.89,.69)*(1.-smoothstep(_Scene_disk,_Scene_disk+.004,dist))*_Scene_disk*35.;
    return float4(c*float3(_Scene_red,_Scene_green,_Scene_blue)*_Scene_exposure,1.);
}
            ENDHLSL
        }
    }
    Fallback Off
}
