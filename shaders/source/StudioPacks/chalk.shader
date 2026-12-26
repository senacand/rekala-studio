Shader "Hidden/RekalaStudio/Packs/chalk" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"
            #include "FullFrame.hlsl"
            float _P_tooth, _P_grain, _P_reveal, _P_side, _P_dye, _P_speed, _P_phase;

float4 Pixel(float4 pos:SV_POSITION):SV_Target{
    float2 uv=pos.xy/_Size.xy;
    float2 localPt=LocalPoint(uv);
    float2 extent=(_LayerSize.z>0?_LayerSize.xy:float2(_Size.z*2,2));
    float2 q=(localPt/extent+.5);
    float2 p=localPt*540.;
    float t=floor((_Seconds*_P_speed+_P_phase)*12);
    float2 cell=floor(p*.43)+float2(41.,19.)*t;
    float grain=hash(floor(p*.81)),noise=hash(cell);
    float2 nib=(float2(noise,hash(cell+37))-.5)*_P_tooth;
    float4 raw=cropLod(uv+nib/float2(_Size.z*1080,1080),0);
    float h=hash(floor(p.y*.34+t*.31));
    float path=lerp(q.x,1.-q.x,_P_side);
    float tip=(path+.057*(q.y-.5)+.03*(h-.5));
    float visible=1.-smoothstep(-.022,.022,tip-lerp(-.075,1.075,_P_reveal));
    float fibres=lerp(1.,.45+.32*grain+.45*noise,_P_grain);
    float3 ink=lerp(raw.rgb,raw.rgb*float3(.52,.85,1.),_P_dye*(.57+.4*noise));
    return float4(ink,raw.a*visible*min(1.,fibres));
}
            ENDHLSL
        }
    }
    Fallback Off
}
