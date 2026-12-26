Shader "Hidden/RekalaStudio/Packs/flightPath" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"

            float _P_width, _P_count, _P_trace, _P_length, _P_speed, _P_phase, _P_startX, _P_startY, _P_aX, _P_aY, _P_bX, _P_bY, _P_endX, _P_endY, _P_red, _P_green, _P_blue;

struct Line {
    float4 pos:SV_POSITION;
    float2 uv:TEXCOORD0;
};
float2 At(float t){
    float k=1-t;
    return k*k*k*float2(_P_startX,_P_startY)
       +3*k*k*t*float2(_P_aX,_P_aY)
       +3*k*t*t*float2(_P_bX,_P_bY)
       +t*t*t*float2(_P_endX,_P_endY);
}
Line Vert(uint id:SV_VertexID){
    uint v=id%6;
    float along=(id/6+(v==2||v==4||v==5?1.:0.))/192.;
    float side=(v==1||v==3||v==4)?1.:-1.;
    float2 p=At(along);
    float2 d=normalize(At(along+.001)-At(along-.001)+float2(.0000001,0.));
    p+=float2(d.y,-d.x)*side*(_P_width+3.)/1080.;
    Line o;
    o.pos=float4(p/float2(_Size.z,-1.),0,1);
    o.uv=float2(along,side);
    return o;
}
float4 Pixel(Line i):SV_Target{
    float u=i.uv.x;
    float dist=abs(i.uv.y)*(_P_width+3.)-_P_width;
    float aa=max(.3,fwidth(dist)*.5);
    float dash=frac(u*_P_count-(_P_phase+_Seconds*_P_speed));
    float soft=max(.01,fwidth(u)*_P_count*.45);
    float edge=abs(dash-.5)*2.;
    float pen=_P_length>=.999?1.:1.-smoothstep(_P_length-soft,_P_length+soft,edge);
    return float4(_P_red,_P_green,_P_blue,pen*(1.-smoothstep(-aa,aa,dist))*step(u,_P_trace));
}
            ENDHLSL
        }
    }
    Fallback Off
}
