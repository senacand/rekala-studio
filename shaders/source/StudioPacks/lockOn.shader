Shader "Hidden/RekalaStudio/Packs/lockOn" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"
            #include "FullFrame.hlsl"
            float _P_x, _P_y, _P_radius, _P_marker, _P_pan, _P_placeX, _P_placeY, _P_zoom;

#include "Match.hlsl"
float4 Pixel(float4 pos:SV_POSITION):SV_Target{
    float2 uv=pos.xy/_Size.xy,asp=float2(_Size.z,1.);
    float2 p=(uv-.5)*2.*asp;
    float2 target=FollowColor(float2(_P_x,_P_y));
    float2 place=lerp(target,float2(_P_placeX,_P_placeY),_P_pan);
    float2 sampleAt=target+(p-place)/_P_zoom;
    float4 base=cropLod(.5+.5*sampleAt/asp,0);
    float2 q=p-place;
    float r=length(q);
    float a=atan2(q.y,q.x+1.e-5);
    float w=max(.001,2./_Size.y);
    float corner=abs(frac((a+.785398)/1.570796)-.5);
    float edge=1.-smoothstep(.003,.003+w,abs(r-_P_radius));
    float3 tint=float3(.23,.91,.96);
    float highlight=max(edge*smoothstep(.19,.21,corner),
        (1.-smoothstep(.002,.002+w,min(abs(q.x),abs(q.y))))*(1.-smoothstep(.014,.014+w,r)));
    float ink=_P_marker*highlight;
    float alpha=ink+base.a*(1.-ink);
    return float4((base.rgb*base.a*(1.-ink)+ink*tint)/max(.00001,alpha),alpha);
}
            ENDHLSL
        }
    }
    Fallback Off
}
