Shader "Hidden/RekalaStudio/Packs/roomBloom" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"
            #include "FullFrame.hlsl"
            float _P_day, _P_focus, _P_strength, _P_corner, _P_aberration;

float3 smudge(float2 st,float lod){
 float2 k=.0021*exp2(lod-2.0)*float2(1./_Size.z,1.0);
 return .25*(srcLod(st+float2(1.0,.6)*k,lod).rgb+srcLod(st+float2(-.6,1.0)*k,lod).rgb+
         srcLod(st+float2(-1.0,-.6)*k,lod).rgb+srcLod(st+float2(.6,-1.0)*k,lod).rgb);
}

float4 Pixel(float4 pos:SV_POSITION):SV_Target{
    float2 uv=pos.xy/_Size.xy;
    float4 frag=0;

        float2 p=(uv-.5)*2.*float2(_Size.z,1);
        float rx=length(p);
        float4 src=srcLod(uv,_P_focus*3.1);
        float3 color=src.rgb;
        float2 split=(uv-.5)*2*_P_aberration;
        color.r=srcLod(uv+split,_P_focus*3.1).r;
        color.b=srcLod(uv-split,_P_focus*3.1).b;
        float day=_P_day,night=1.-day;
        float3 farGlow=smudge(uv,4.8),glow=smudge(uv,3.);
     color+=(1.0-color)*((.12+.14*day)*max(glow*glow-.057,0.0)+.36*pow(max(farGlow-.15,0.0),(float3)(2.0)))*_P_strength;
 color=lerp(color,float3(.8,.54,.46)*color+float3(.20,.083,.036),.075*day);
 color*=1.0-(_P_corner*(.11+.07*night))*smoothstep(.79,2.06,rx);

        frag=float4(color,src.a);
    return frag;
}
            ENDHLSL
        }
    }
    Fallback Off
}
