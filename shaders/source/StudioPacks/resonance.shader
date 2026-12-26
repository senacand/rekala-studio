Shader "Hidden/RekalaStudio/Packs/resonance" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"
            #include "FullFrame.hlsl"
            float _P_throb, _P_hole, _P_coreRadius, _P_fadeCore, _P_fadeGrooves, _P_silver, _P_fadeArc, _P_speed, _P_phase;

#define throb (_P_throb)
#define drag (_P_phase+_Seconds*_P_speed)
#define hole (_P_hole)
#define coreRadius (_P_coreRadius)
#define fadeCore (_P_fadeCore)
#define fadeGrooves (_P_fadeGrooves)
#define silver (_P_silver)
#define fadeArc (_P_fadeArc)
float3 tunnel(float r,float a,float row){
 // Hold the outer contour in place as the nested rings disappear into it.
 // Only the interior detail flutters with the voice.
 float w=max(.0038,fwidth(r)*1.48);
 float rr=r+.00093*row*min(1.0,r*5.0);
 float z=coreRadius;
 float core=hole*lerp(.245,.223,z);
 float fade=1.0-fadeCore;
 float grooves=1.0-fadeGrooves;
 float ringLight=silver;
 float n=ring(hole,r,w)*(.31+.69*ringLight);
 n+=ring(hole*.812,rr,w)*(.38+.54*ringLight);
 n+=grooves*(ring(hole*.731,rr,w)*.92+ring(hole*.79,rr,w*.75)*.49);
 n+=fade*(ring(core,rr,w)+.87*ring(core*2.06,rr,w)+.84*ring(core*2.34,rr,w));
 float ar=sin(a);
 float f=sin(57.0*a+4.0*drag)*sin(39.0*a-2.0*drag)+.7*sin(133.0*a+drag)+.42*cos(93.0*a-8.0*drag);
 float wave=(.02+.037*throb)*f;
 float sw=1.0-fadeArc;
 n+=sw*smoothstep(.05,.48,ar)*ring(core*(1.39+wave),rr,1.15*w);
 n+=sw*smoothstep(.05,.48,ar)*ring(core*(1.82-1.2*wave),rr,w)*.76;
 float theta=asin(clamp(ar,-1.0,1.0));
 float start=.035+.012*sin(drag);
 float2 b=float2((rr/core-1.61)/.165,(wrap(theta-start,.117)-.0585)/.032);
 n+=sw*(1.0-smoothstep(.386,.66,theta))*smoothstep(.0,.056,theta-start)*ring(1.0,length(b),w*43.0);
 return float3(.83,.88,.93)*sat(n)*(.87+.12*row)+.023*bell((r-hole)*36.0)*throb;
}

float4 Pixel(float4 pos:SV_POSITION):SV_Target{
    float2 uv=pos.xy/_Size.xy;
    float4 frag=0;
    float2 p=(uv-.5)*float2(2*_Size.z,-2);
 float row=hash(float2(floor(p.y*205.0),floor(drag*24.0)*1.15))-.5;
 float r=length(p);
 float3 ink=tunnel(r,atan2(p.y,p.x+.000001),row)*(1.0-.97*smoothstep(.99,1.39,r));

    frag=LightInk(ink);
    return frag;
}
            ENDHLSL
        }
    }
    Fallback Off
}
