Shader "Hidden/RekalaStudio/Packs/vellum" {
    SubShader {
        Cull Off
        HLSLINCLUDE
        #pragma target 4.5
        #include "Finish.hlsl"
        float _P_grain, _P_width, _P_fill, _P_turn, _P_warmth;
        float4 Finish(Fragment i):SV_Target{
            float4 baseLit=Surface(i);
            if(_Lighting<.5)return baseLit;
            float2 st=plane(i.uv-.5,_P_turn);
            float scale=clamp(_P_width,.01,6.);
            float2 fibre=st*float2(400.,940.)/scale;
            float grain=(finishHash(floor(fibre))-.5)*.28;
            grain+=.12*(finishNoise(fibre*float2(.021,.37))-.5);
            float sheet=saturate(max(fwidth(fibre.x),fwidth(fibre.y))*.29);
            float ridge=exp(-abs(st.y)*58.)*(.07+.15*sign(st.y));
            float3 paper=baseLit.rgb*float3(1.+.072*_P_warmth,1.,1.-.21*_P_warmth);
            paper=lerp(paper,sqrt(saturate(paper))*.74+.24,_P_fill);
            paper*=(1.+_P_grain*(grain*(1.-sheet)+ridge));
            return finishColor(baseLit,paper);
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
