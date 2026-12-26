Shader "Hidden/RekalaStudio/Packs/blinds" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"
            #include "FullFrame.hlsl"
            float _P_angle, _P_shift, _P_count, _P_shear, _P_gap, _P_softness, _P_reach, _P_warmth, _P_gain, _P_mix, _P_speed, _P_phase;

float4 Pixel(float4 pos:SV_POSITION):SV_Target{
    float2 uv=pos.xy/_Size.xy;
    float4 ink=srcAt(uv);
    float2 p=(uv-.5)*float2(2*_Size.z,-2);
    float a=radians(_P_angle);
    float2 q=mul(float2x2(cos(a),-sin(a),sin(a),cos(a)),p);
    float s=q.y+_P_shift+.033*sin(_Seconds*_P_speed+_P_phase);
    float across=abs(frac((s+q.x*_P_shear*s)*.5*_P_count)-.5);
    float blur=max(.0001,_P_softness*.174+abs(fwidth(across)));
    float coat=1.-smoothstep(.5*_P_gap-blur,.5*_P_gap+blur,across);
    float left=1.-smoothstep(_P_reach-.28,_P_reach+.28,q.x);
    float sun=coat*left;
    float3 tint=lerp(float3(.41,.78,1.),float3(1.,.68,.38),_P_warmth);
    float3 shade=ink.rgb*lerp(float3(.62,.51,.48),float3(.42,.51,.72),_P_warmth);
    float3 light=ink.rgb+(1.-ink.rgb)*tint*_P_gain;
    float3 color=lerp(shade,light,sun);
    return float4(lerp(ink.rgb,color,_P_mix),ink.a);
}
            ENDHLSL
        }
    }
    Fallback Off
}
