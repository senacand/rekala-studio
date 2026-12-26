Shader "Hidden/RekalaStudio/Packs/signalSnow" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"
            #include "FullFrame.hlsl"
            float _P_strength, _P_cell, _P_color, _P_speed, _P_phase;

// Blank frames carry transparent black. Noise cells are sized in design pixels.
float4 Pixel(float4 pos:SV_POSITION):SV_Target{
    float2 uv=pos.xy/_Size.xy;
    float2 p=(uv-.5)*float2(2*_Size.z,-2);
    float clock=_Seconds*_P_speed+_P_phase;
    float tear=hash(float2(floor(p.y*307.),floor(clock*45.)));
    float part=hash(float2(floor(p.y*13.),floor(clock*22.)));
    float noise=hash(floor(p*float2(248.,503.)/_P_cell)+floor(clock*46.));
    float field=smoothstep(.46,.82,part+.33*tear);
    float wave=sin(p.y*19.+clock*45.)*.11;
    float3 snow=float3(noise+wave,tear*.34+noise*.6,noise*.75+.31-wave);
    float scan=step(.986,tear)*step(.61,part)*noise;
    float mixAmt=saturate(.22+.76*field+scan)*_P_strength;
    float3 color=lerp(noise.xxx,snow,_P_color);
    return float4(color,mixAmt);
}
            ENDHLSL
        }
    }
    Fallback Off
}
