Shader "Hidden/RekalaStudio/Packs/boughs" {
    SubShader {
        Cull Off
        HLSLINCLUDE
        #pragma target 4.5
        #include "Finish.hlsl"
        float _P_scale, _P_hardness, _P_warmth, _P_speed, _P_phase;
        float4 Finish(Fragment i):SV_Target{
            float4 baseLit=Surface(i);
            if(_Lighting<.5)return baseLit;
            float time=_Seconds*_P_speed+_P_phase;
            float2 q=(i.pos.xz+i.pos.y*float2(.35,-.67))*_P_scale;
            q+=float2(.14*sin(time+.7*q.y),.19*cos(.86*time+q.x));
            float large=finishNoise(q);
            float small=finishNoise(q*3.1+float2(.19*time,.35));
            float detail=finishNoise(q*10.+small*.44);
            float light=large*.46+small*.31+detail*.23;
            float width=.013+.13*(1.-_P_hardness)+.28*fwidth(light);
            float shade=smoothstep(.52-width,.52+width,light);
            float3 ambient=baseLit.rgb*float3(.63,.73,.88);
            float3 sun=baseLit.rgb*float3(1.38,1.28,1.-_P_warmth*.12)+float3(.25,.16,.09)*_P_warmth;
            return finishColor(baseLit,lerp(ambient,sun,shade));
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
