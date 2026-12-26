Shader "Hidden/RekalaStudio/Packs/monitor" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"
            #include "FullFrame.hlsl"
            float _P_paneID, _P_paneFade, _P_amount, _P_phase, _P_speed;

#define t (_P_phase+_Seconds*_P_speed)
#define paneID (_P_paneID)
#define paneFade (_P_paneFade)
#define amount (_P_amount)

float4 Pixel(float4 pos:SV_POSITION):SV_Target{
    float2 uv=pos.xy/_Size.xy;
    float4 frag=0;
    float2 asp=float2(_Size.z,1),p=(uv-.5)*2.*asp;
    float4 src=srcAt(uv); float3 color=src.rgb;

    float3 black=float3(.013,.014,.031);
    float fadeMix=1.0;
    float live=.84+.10*sin(paneID*4.1+floor(t*5.4));
    color*=live;
    color+=step(.917,hash(float2(floor(p.y*71.0),paneID+floor(t*15.0))))*float3(.013,.049,.083);
    if(paneFade>0.0){
       float off=clamp(paneFade*fadeMix,0.0,1.0);
       color=lerp(color,black,off);
       color+=float3(.94,.95,1.0)*bell(p.y*119.0)*4.0*off*(1.0-off);
    }

    frag=float4(lerp(src.rgb,color,amount),src.a);

    return frag;
}
            ENDHLSL
        }
    }
    Fallback Off
}
