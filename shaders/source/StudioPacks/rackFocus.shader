Shader "Hidden/RekalaStudio/Packs/rackFocus" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"
            #include "FullFrame.hlsl"
            float _P_rack, _P_falloff, _P_lift, _P_chroma;

float4 Pixel(float4 pos:SV_POSITION):SV_Target{
    float2 uv=pos.xy/_Size.xy;
    float4 frag=0;

        float z=_P_rack;
        float2 off=float2(1./_Size.z,1.)*.00056*(exp2(z)-1.);
        float lod=clamp(z+log2(max(.08,_Size.y/2160.)),0.,6.);
        float4 sum=0;
        [unroll]for(int j=0;j<9;j++){
            float a=6.2831853*(float(j)+.26)/8.;
            float2 d=j==8?0:off*float2(cos(a),sin(a));
            float4 c=srcLod(uv+d,lod);
            c.rgb*=c.a;
            sum+=c*(j==8?.2:.1);
        }
        sum.rgb/=max(1e-6,sum.a);
        float2 p=2.*(uv-.5)*float2(_Size.z,1);
        float3 color=sum.rgb;
        if(_P_chroma>0.)color.rb=float2(srcLod(uv+_P_chroma*p,lod).r,srcLod(uv-_P_chroma*p,lod).b);
        color*=1.-.39*_P_falloff*smoothstep(.53,2.,length(p));
        color+=float3(.009,.011,.023)*_P_lift;
        frag=float4(color,sum.a);
    return frag;
}
            ENDHLSL
        }
    }
    Fallback Off
}
