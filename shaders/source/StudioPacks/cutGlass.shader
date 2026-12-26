Shader "Hidden/RekalaStudio/Packs/cutGlass" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"
            #include "FullFrame.hlsl"
            float _P_throb, _P_radius, _P_inversion, _P_light, _P_phase, _P_speed;

#define t (_P_phase+_Seconds*_P_speed)
#define throb (_P_throb)
float4 Pixel(float4 pos:SV_POSITION):SV_Target{
    float2 uv=pos.xy/_Size.xy;
    float4 frag=0;
    float2 p=(uv-.5)*float2(2*_Size.z,-2);
 float frame=floor(t*24.0);
 float cloudNoise=hash(pos.xy+frame)-.5;
 float row=hash(float2(floor(p.y*205.0),frame*1.15))-.5;
 float r=length(p);
 float a=atan2(p.y,p.x+.000001);
 float theta=a+.044*sin(a*3.0-t*.37)+.014*sin(13.0*a+.4*t);
 float rr=r+.016*sin(a*4.0+.65*t)+.033*sin(3.0*a+t*.31)+.003*row;
 float k=rr-_P_radius;
 float shade=bell((k-.105)*7.0)*.124+bell((k-.114)*47.0)*.047+bell((k-.326)*19.0)*.078+bell((k-.633)*7.0)*.093;
 shade*=.65+.21*sin(6.0*a+sin(t*.64))+.2*cos(11.0*a+7.0*k);
 float shine=.35+sat(.52*cos(4.0*a+8.0*rr-t*.6)+.38+.22*throb);
 float3 glass=float3(.84,.938,1.0)*shade*shine;
 glass+=float3(.049,.057,.082)*bell((k+.017)*51.0)*shine;
 glass+=float3(.049,.044,.067)*bell((k-.61)*3.16);

    float3 dark=glass+cloudNoise*.016;
    float3 dim=.11*float3(1,1.1,1.24)*smoothstep(.32,1.51,r)+glass*1.76+cloudNoise*.024;
    frag=LightInk(lerp(dark,dim,_P_inversion)*_P_light);
    return frag;
}
            ENDHLSL
        }
    }
    Fallback Off
}
