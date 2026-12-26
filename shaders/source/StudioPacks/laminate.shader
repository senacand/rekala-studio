Shader "Hidden/RekalaStudio/Packs/laminate" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"
            #include "FullFrame.hlsl"
            float _P_width, _P_tint, _P_shine, _P_angle, _P_glint, _P_speed, _P_phase, _P_mix;

// The source alpha is the cutter. Look up a reduced alpha neighborhood,
// including a second ring for the polished lip. Transparent gaps stay clear.
float4 Pixel(float4 pos:SV_POSITION):SV_Target{
    float2 uv=pos.xy/_Size.xy;
    float4 ink=srcAt(uv);
    float2 unit=_P_width/1080.*float2(1./_Size.z,1.);
    float level=max(0.,log2(max(.01,unit.y*_Size.y*.32)));
    float2 xy=(uv-.5)*float2(_Size.z,1.);
    float sweep=dot(xy,float2(cos(radians(_P_angle)),sin(radians(_P_angle))))-_P_glint+.62*sin(_P_phase+_P_speed*_Seconds);
    float sheen=.15*exp(-48.*sweep*sweep)+.26*exp(-167.*abs(sweep+.082));
    float wide=0.,narrow=0.,light=0.;
    if(ink.a<.999){
        [unroll]for(int i=0;i<12;i++){
            float t=(i+.25)*.52359878;
            float2 d=float2(cos(t),sin(t));
            float outer=cropLod(uv+d*unit,level).a;
            float inner=cropLod(uv+d*unit*.55,max(0.,level-.62)).a;
            wide=max(wide,outer);narrow=max(narrow,inner);
            light+=outer*(d.x-d.y);
        }
    }
    float opacity=_LayerSize.z>0?saturate(_LayerSize.z):1.;
    float outside=saturate(max(wide,narrow)*1.8/max(opacity,.001));
    float lip=saturate(wide-narrow)*outside;
    float3 glass=lerp(float3(.28,.54,.78),float3(.88,.97,1.),saturate(.46+light*.17));
    float gleam=_P_shine*(sheen+.47*lip);
    float add=outside*saturate(_P_tint+gleam)*max(0.,opacity-ink.a);
    float4 c=float4(ink.rgb+_P_shine*sheen,ink.a+add);
    c.rgb=(c.rgb*ink.a+(glass+gleam)*add)/max(.0001,c.a);
    return lerp(ink,c,_P_mix);
}
            ENDHLSL
        }
    }
    Fallback Off
}
