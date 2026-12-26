Shader "Hidden/RekalaStudio/Packs/neonEcho" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"
            #include "FullFrame.hlsl"
            float _P_speed, _P_phase, _P_progress, _P_drift, _P_heart, _P_echoPower, _P_heartSize, _P_irisX, _P_irisY, _P_radius, _P_mix;

#include "Subject.hlsl"
#include "Match.hlsl"
// Filled iris reflection. A round lobe joins the notch and the tip on
// separate tangents. The signed distance also keeps the glow off the cusp.
float cupid(float2 q){
 float2 v=float2(abs(q.x),q.y)-float2(.51,.36);
 float2 edge=v.y>0.0?float2(1.0,1.68):float2(1.0,1.16);
 if(dot(v,edge)<0.0){
    float2 n=normalize(float2(-edge.y,edge.x));
    return (v.y>0.0?1.0:-1.0)*dot(v,n)-.49;
 }
 return length(v)-.49;
}
#define progress (_P_progress)
#define echoPower (_P_echoPower)
#define heartSize (_P_heartSize)
#define irisX (_P_irisX)
#define irisY (_P_irisY)
#define radius (_P_radius)
#define t (_Seconds*_P_speed+_P_phase)

float4 Pixel(float4 pos:SV_POSITION):SV_Target{
    float2 uv=pos.xy/_Size.xy;
    float4 frag=0;
    float2 asp=float2(_Size.z,1),p=(uv-.5)*2.*asp;
    float4 src=srcAt(uv); float3 color=src.rgb;

    float2 st=uv;
    float mask=alphaAt(st);
    float3 iris=float3(FollowColor(float2(irisX,irisY)),radius);
    float z=progress;
    float clock=.65*t*_P_drift;
    float grain=hash(pos.xy+floor(24*t))-.5;
    float hallucination=echoPower*smoothstep(.03,1.66,z);
    float ec=smoothstep(.13,.54,z)*_P_heart;
    float2 eye=float2(iris.x,iris.y);
    float2 delta=p-eye;
    float2 q=delta/(iris.z*heartSize);
    float rho=length(delta);
    float theta=atan2(delta.y,delta.x);
    float a=theta-.54*z+rho*.91+clock;
    float r=rho*(1.0+.029*sin(a*7.0+z*1.76)+.045*sin(a*4.0-z*2.3));
    float wave=.5+.5*sin(19.0*r+2.21*z+sin(a*3.0+sin(z*1.8))*.96);
    float3 indigo=float3(.075,.024,.216);
    float3 pink=float3(.85,.075,.47);
    float3 violet=float3(.37,.31,1.0);
    float3 back=lerp(indigo,pink,.34+.33*wave+.17*cos(a*2.0));
    back=lerp(back,violet,smoothstep(.80,.92,wave)*.72);
    back+=float3(.45,.53,.92)*bell((r-.8+.19*z)*6.0);
    float3 hair=float3(.018,.003,.072);
    // Variable-width, out-of-focus shapes creep toward the centre.
    for(int ii=0;ii<3;ii++){
       float i=float(ii);
       float strand=a-.48*r+.57*sin(2.4*r-i*2.0+z*.55)+i*1.9;
       float cur=sin(2.0*strand+.45*sin(5.0*strand+z));
       float size=.041+.158*i+.18*smoothstep(.71,1.84,r);
       float tip=smoothstep(.34,1.03,r+.191*cos(5.0*a+i*2.0)+.13*i);
       float contour=abs(cur)-size*tip;
       back=lerp(back,hair,(1.0-smoothstep(-.054,.098,contour))*tip*.89);
       back+=pink*bell(31.0*(contour-.072))*tip*.59;
    }
    float3 raw=_CameraSource.SampleLevel(sampler_Source,st,0).rgb;
    float3 subject=float3(.016,.007,.069)+pow(max(raw,0.),(float3)(1.5))*float3(.228,.306,1.04);
    float warm=smoothstep(.865,.927,raw.r);
    subject+=warm*float3(.648,.041,-.425);
    subject+=float3(.32,.03,.12)*smoothstep(.081,.31,raw.r-raw.g)*smoothstep(.65,.92,raw.r);
    subject+=float3(.08,.043,.125)*bell(4.0*(r-.23));
    color=lerp(color,lerp(back,subject,mask),hallucination*.94);
    // Cold turquoise heart within the hot red iris. Retain the upper lid and lashes.
    float2 hq=(q-float2(0.0,.019))/.316;
    float heart=cupid(hq);
    float aa=clamp(.60*fwidth(heart),.006,.080);
    float rr=length(q);
    float lens=1.0-smoothstep(.397,.535,rr);
    float3 center=lerp(float3(.031,.024,.104),float3(.058,.34,.71),smoothstep(-.12,.53,-q.y));
    center+=float3(.04,.33,.60)*bell((rr-.405)*38.0);
    center+=float3(.08,.68,.97)*(.36*bell(heart*8.0)+.12*bell(heart*3.4));
    center=lerp(center,float3(.754,1.0,.994),1.0-smoothstep(-aa,aa,heart));
    center+=float3(.14,.3,.45)*bell(length(q-float2(.16,.162))*17.0);
    color=lerp(color,center,lens*ec);
    color+=float3(.08,.67,.87)*ec*.18*bell(rr*1.65);
    float fuzz=smoothstep(1.17,2.94,z);
    float s=hash(float2(floor(p.y*193.0),floor(t*48.0)));
    float d=sin(141.0*p.y-29.0*z);
    color*=1.0+.063*hallucination*sin(871.0*p.y)+.083*fuzz*(s-.5);
    color+=.17*fuzz*float3(.64,.13,.67)*grain;
    float drag=step(.91,s)*smoothstep(2.28,2.87,z);
    color=lerp(color,srcLod(st+float2(.052*(s-.5)+.025*d,.003),1.0).rgb*float3(1.0,.34,.79),.52*drag);

    frag=float4(lerp(src.rgb,color,_P_mix),src.a);

    return frag;
}
            ENDHLSL
        }
    }
    Fallback Off
}
