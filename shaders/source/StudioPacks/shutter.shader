Shader "Hidden/RekalaStudio/Packs/shutter" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"
            #include "FullFrame.hlsl"
            float _P_blink, _P_white, _P_veil, _P_noiseGain, _P_speed, _P_phase;

#define t (_P_phase+_Seconds*_P_speed)
#define blink (_P_blink)
#define white (_P_white)
#define veil (_P_veil)
#define noiseGain (_P_noiseGain)

float4 Pixel(float4 pos:SV_POSITION):SV_Target{
    float2 uv=pos.xy/_Size.xy;
    float4 frag=0;
    float2 asp=float2(_Size.z,1),p=(uv-.5)*2.*asp;
    float4 src=srcAt(uv); float3 color=src.rgb;

 float j=floor(t*24.0);
 float grain=(hash(pos.xy+float2(j*7.17,j*2.139))-.5)*noiseGain;

    float3 black=float3(.013,.014,.031);
 float shutter=abs(p.y-.11*blink)+.16*p.x*p.x;
 color=lerp(color,black,blink*smoothstep(1.22-1.54*blink,1.52-1.54*blink,shutter));
 color+=float3(.99,.91,.85)*white*(1.0-.72*color);
 color=lerp(color,float3(.018,.027,.047),veil);

    frag=float4(color+grain*.022,src.a);

    return frag;
}
            ENDHLSL
        }
    }
    Fallback Off
}
