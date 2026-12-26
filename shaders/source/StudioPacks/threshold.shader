Shader "Hidden/RekalaStudio/Packs/threshold" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"
            #include "FullFrame.hlsl"
            float _P_openDoor, _P_flip, _P_flareGain, _P_hazeGain, _P_focus;

#define openDoor (_P_openDoor)
#define flareGain (_P_flareGain)
#define hazeGain (_P_hazeGain)
#define focus (_P_focus)

float4 Pixel(float4 pos:SV_POSITION):SV_Target{
    float2 uv=pos.xy/_Size.xy;
    float4 frag=0;
    float2 asp=float2(_Size.z,1),p=(uv-.5)*2.*asp;
    float4 src=srcAt(uv); float3 color=src.rgb;

    float3 black=float3(.013,.014,.031);
    color=srcLod(uv,focus*3.1).rgb;
    float inner=1.1-1.21*openDoor;
    if(_P_flip>.5)uv.x=1.-uv.x;
    float left=uv.x-inner+.038*p.y;
    float right=1.0-uv.x+lerp(-.04,.09,smoothstep(.86,1.,openDoor))-.028*p.y;
    float3 wall=black+float3(.049,.061,.096)*(.84+.16*sin(5.7*p.y+2.2*p.x));
    float inside=smoothstep(-.012,.012,min(left,right));
    wall+=smoothstep(-.09,0.0,left)*float3(.10,.105,.13);
    wall+=float3(.51,.39,.26)*band(left+.013,109.0);
    wall+=float3(.29,.23,.22)*band(left+.063,83.0);
    wall+=float3(.26,.18,.085)*band(right+.016,110.0);
    float latch=length((float2(left+.085,p.y+.39))*float2(2.6,1.0));
    wall=lerp(wall,float3(.19,.159,.148)+.085*sin(29.0*p.y+25.0*left),1.0-smoothstep(.096,.123,latch));
    color=lerp(wall,color,inside);
    color+=float3(.78,.52,.29)*band(min(left,right),14.0)*(.34+.78*flareGain)*openDoor;
    float haze=hazeGain*.32*inside;
    color=lerp(color,float3(1.0,.91,.78),haze);
    color+=.046*float3(1.0,.65,.42)*bell((p.x+1.0)*.9)*openDoor;

    frag=float4(lerp(color,src.rgb,smoothstep(.86,1.,openDoor)),src.a);

    return frag;
}
            ENDHLSL
        }
    }
    Fallback Off
}
