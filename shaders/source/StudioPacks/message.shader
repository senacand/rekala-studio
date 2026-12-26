Shader "Hidden/RekalaStudio/Packs/message" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"
            #include "FullFrame.hlsl"
            float _P_padX, _P_padY, _P_round, _P_side, _P_corner, _P_red, _P_green, _P_blue, _P_alpha, _P_shine;

float4 Pixel(float4 pos:SV_POSITION):SV_Target{
    float2 uv=pos.xy/_Size.xy;
    float4 ink=srcAt(uv);
    float2 p=LocalPoint(uv)*540;
    float2 ext=(_LayerSize.z>0?_LayerSize.xy:float2(_Size.z*2,2))*270+float2(_P_padX,_P_padY);
    float sm=min(ext.x,ext.y),r=min(sm,_P_round);
    // A single continuous distance field, including the flatter bottom corner.
    // No extra patch below the baseline when the bubble is tilted or resized.
    float facing=lerp(-1,1,_P_side);
    if(p.y>0&&p.x*facing>0)r=lerp(r,min(.14*r,6),_P_corner);
    float2 d=abs(p)-ext+r;
    float edge=min(max(d.x,d.y),0.)+length(max(d,0.))-r;
    float a=1-smoothstep(0,max(.5,fwidth(edge)),edge+.3);
    float3 tint=float3(_P_red,_P_green,_P_blue);
    tint*=1+_P_shine*(-.14*p.y/ext.y-.18*p.x/ext.x);
    float opacity=(_LayerSize.z>0?_LayerSize.z:1.);
    float body=a*_P_alpha*(1.-saturate(ink.a/max(opacity,.00001)))*opacity;
    float alpha=ink.a+body;
    return float4((ink.rgb*ink.a+tint*body)/max(alpha,1.e-5),alpha);
}
            ENDHLSL
        }
    }
    Fallback Off
}
