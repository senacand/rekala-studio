Shader "Hidden/RekalaStudio/Packs/ribbonTrail" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"

            float _P_speed, _P_phase, _P_beat, _P_radius, _P_line, _P_red, _P_green, _P_blue;

struct Ribbon {
    float4 position:SV_POSITION;
    float4 wake:TEXCOORD0;
    float across:TEXCOORD1;
};
Ribbon Vert(uint id:SV_VertexID){
    Ribbon o;
    uint u=id%6;
    uint vid=((id/6)%112)*2+(u==3?2:u==4?1:u==5?3:u);
    float4 wake; float across;
  float t=_Seconds*_P_speed+_P_phase;
  float beat=_P_beat;
  uint n=id/672u;
  float i=float(n/2u);
  float side=float(n%2u);
  float z=(float(vid/2)/112.0-.5);
  float d=(float(vid%2)-.5)*2.0;
  float phase=t*(.94+.21*i)+i*3.25;
  float a=phase+z*1.88+.14*side;
  float2 p=float2(cos(a),sin(a));
  float wiggle=sin(i*4.0+t*.7);
  float2 r=float2(504.0+22.0*wiggle,244.0+38.0*i+19.0*wiggle);
  float slope=.36*wiggle-.058*side;
  float2 pos=p*(r+13.0*side+d*(_P_line+beat));
  pos.y+=pos.x*slope;
  pos.x-=pos.y*.14;
  o.position=float4((pos*_P_radius)/float2(_Size.z*360,-360),0,1);
  across=d;
  wake=float4(lerp(float3(_P_red,_P_green,_P_blue),float3(1.0,.945,.84),1.0-side),
      (1.0-side*.47)*pow(max(0.0,1.0-4.0*z*z),2.0)*(.86+.45*beat));

    o.wake=wake;o.across=across;
    return o;
}
float4 Pixel(Ribbon r):SV_Target {
    float4 wake=r.wake;
    float across=r.across;
    return float4(wake.rgb,wake.a*(exp(-across*across*12.)+.45*exp(-across*across*2.7)));
}
            ENDHLSL
        }
    }
    Fallback Off
}
