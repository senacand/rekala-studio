Shader "Hidden/RekalaStudio/Packs/hairline" {
    SubShader {
        Cull Off
        HLSLINCLUDE
        #pragma target 4.5
        #include "Finish.hlsl"
        float _P_rough, _P_metal, _P_turn, _P_warmth, _P_polish;
        float4 Finish(Fragment i):SV_Target{
            float4 baseLit=Surface(i);
            if(_Lighting<.5)return baseLit;
            float3 v=normalize(_Eye-i.pos);
            float3 r=reflect(-v,glossNormal(i,v));
            float2 q=plane(r.xy,_P_turn);
            float width=lerp(.022,.17,_P_rough);
            float2 uv=plane(i.uv,_P_turn)*1240.;
            float scratch=finishHash(floor(float2(uv.x*.016,uv.y)))-.5;
            q.y+=scratch*(.008+.096*_P_rough)*(1.-saturate(fwidth(uv.y)*.19));
            float band=1.-smoothstep(.06,.06+width,abs(q.y+.35));
            float edge=smoothstep(.81-width,.88,abs(q.y+.15*q.x));
            float shine=(.56*band+.48*edge+.34*exp(-8.*abs(q.x-.47)))*_P_polish;
            float3 metal=lerp(float3(.52,.66,.82),float3(1.,.69,.43),_P_warmth);
            float3 col=baseLit.rgb*lerp(1.,.44+(.91+.31*q.y)*metal,_P_metal);
            col+=shine*lerp(float3(1.,.99,.97),metal,_P_metal);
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
