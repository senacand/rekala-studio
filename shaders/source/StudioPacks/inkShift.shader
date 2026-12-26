Shader "Hidden/RekalaStudio/Packs/inkShift" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"
            #include "FullFrame.hlsl"
            float _P_splitX, _P_splitY, _P_jitter, _P_dis, _P_flicker, _P_channels, _P_phase, _P_speed;

float4 Pixel(float4 pos:SV_POSITION):SV_Target{
    float2 uv=pos.xy/_Size.xy;
    float4 frag=0;
    float2 p=(uv-.5)*float2(2*_Size.z,-2);

    float frame=floor((_P_phase+_Seconds*_P_speed)*24.);
    float row=hash(float2(floor(p.y*205.),frame*1.15))-.5;
    float grain=hash(float2(floor(p.y*355.),frame))-.5;
    float2 off=float2((row*_P_jitter/540.+grain*.084*_P_dis)/(_Size.z*2),0);
    float2 st=uv+off;
    float2 d=float2(_P_splitX,-_P_splitY)/float2(1080*_Size.z,1080);
    float4 center=cropLod(st,0);
    float4 left=cropLod(st+d,0),right=cropLod(st-d,0);
    float3 weights=float3(left.a,center.a,right.a);
    float alpha=max(weights.r,max(weights.g,weights.b));
    float strength=(1-_P_dis)*lerp(1.,sat(.88+grain*.39-_P_dis*abs(grain)),_P_flicker);
    float3 tint=center.a>.001?center.rgb:(left.a>0?left.rgb:right.rgb);
    float3 color=lerp(tint,float3(left.r,center.g,right.b),_P_channels);
    return float4(color*weights/max(.00001,alpha),alpha*strength);
}
            ENDHLSL
        }
    }
    Fallback Off
}
