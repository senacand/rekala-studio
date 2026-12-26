Shader "Hidden/RekalaStudio/Packs/petalSheen" {
    SubShader {
        Cull Off
        HLSLINCLUDE
        #pragma target 4.5
        #include "Finish.hlsl"
        float _P_softness, _P_bloom, _P_tint, _P_speed, _P_phase;
        float4 Finish(Fragment i):SV_Target{
            float4 baseLit=Surface(i);
            if(_Lighting<.5)return baseLit;
            float3 v=normalize(_Eye-i.pos);
            float3 n=glossNormal(i,v);
            float t=_P_speed*_Seconds+_P_phase;
            float rim=pow(1.-saturate(dot(n,v)),lerp(6.,1.15,_P_softness));
            float3 key=normalize(float3(-.72,.68+.31*sin(t*1.64),-.52));
            float3 sheen=normalize(key+v);
            float wrap=pow(saturate(dot(n,sheen)),23.);
            float3 tint=lerp(float3(.43,.78,1.),float3(1.,.42,.23),_P_tint);
            float striae=cos(i.uv.x*114.+3.*sin(i.uv.y*8.))*(1.-saturate(fwidth(i.uv.x)*28.));
            float3 col=baseLit.rgb*(.95+.05*striae+.11*sin(t+i.uv.y*11.));
            col+=_P_bloom*(tint*(rim*.68+wrap*.41)+.13*sqrt(saturate(baseLit.rgb)));
            return finishColor(baseLit,col);
        }
        ENDHLSL

        Pass {
            ZTest LEqual ZWrite On
            HLSLPROGRAM
            #pragma vertex World
            #pragma fragment Finish
            ENDHLSL
        }

        Pass {
            ZTest LEqual ZWrite Off
            Blend SrcAlpha OneMinusSrcAlpha, One OneMinusSrcAlpha
            HLSLPROGRAM
            #pragma vertex World
            #pragma fragment Finish
            ENDHLSL
        }
    }
    Fallback Off
}
