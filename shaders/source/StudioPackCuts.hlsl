#ifndef REKALA_STUDIO_PACK_CUTS
#define REKALA_STUDIO_PACK_CUTS
#include "StudioPacks/Velour.hlsl"

// Every ink, glint and shadow is premultiplied by the transitioning layer.
// Empty borders must stay clear for a cut between two pieces of type.
float4 trDye(float4 c,float3 ink,float amount){
    return float4(lerp(c.rgb,ink*c.a,saturate(amount)),c.a);
}
float4 StudioPackCut(float2 uv,float4 a,float4 b,float p,float ridge){
    float2 aspect=_Size.xy/min(_Size.x,_Size.y),q=(uv-.5)*aspect;
    float range=length(aspect)*.5;
    float swap=smoothstep(.485,.515,p);
    float px=1./min(_Size.x,_Size.y);
    float4 result=a;
    if(_Mode==64){
        float salt=trValue(q*float2(4.,16.))*.056+trValue(q*float2(20.,98.))*.026
                  +trSeed(floor(uv*_Size.xy*.5))*.009;
        float edge=uv.x*.84+(1.-uv.y)*.16+salt-(1.24*p-.075);
        float lip=.023+.016*trValue(q*float2(5.,39.));
        float4 c=lerp(b,a,smoothstep(-px,px,edge));
        c.rgb*=1.-.59*exp(-abs(edge)*24.)*ridge;
        result=trDye(c,float3(.99,.964,.84)-salt,smoothstep(-px,px,edge)*(1.-smoothstep(lip-px,lip+px,edge)));
    }
    else if(_Mode==65){
        float d=length(q),zoom=abs(1.-2.*p);
        float r=(range+.09)*smoothstep(.035,1.,zoom);
        float rim=1.-smoothstep(.0,.012+px,abs(d-r-.02));
        float2 st=.5+q*(.88+.12*saturate(d*d/max(.0001,r*r)))/aspect;
        float4 c=lerp(trMix(st,st,swap),lerp(a,b,swap),smoothstep(.0,.18,abs(d-r)));
        float3 ink=float3(.011,.021,.057)+float3(.21,.72,1.)*(rim*.6+exp(-30.*abs(d-r-.013))*.34);
        result=trDye(c,ink,smoothstep(r-.032,r+.003,d));
    }
    else if(_Mode==66){
        float lane=floor(uv.y*108.);
        float rnd=trSeed(float2(lane,floor(p*15.)))-.5;
        float dx=(.11*sin(28.*uv.y+p*21.)+.13*rnd)*ridge;
        float slip=uv.y-(1.43*p-.215)+.44*dx;
        float speed=sin(p*3.141593);
        float2 drift=float2(dx,.21*speed);
        float4 c=trMix(uv+drift,uv+drift,1.-smoothstep(-.05,.05,slip));
        float staticLight=exp(-32.*abs(slip))*ridge;
        float3 color=lerp(float3(.19,.81,1.),float3(1.,.106,.28),step(0.,rnd));
        c.rgb*=.96+.04*cos(uv.y*_Size.y*2.1);
        result=trDye(c,color,staticLight+ridge*max(0.,abs(rnd)-.406)*3.);
    }
    else if(_Mode==67){
        float2 uvCloud=float2(.78*uv.x+.22*uv.y-p*1.82+.42,uv.y)*float2(5.,3.5);
        float haze=trValue(uvCloud)*.6+trValue(uvCloud*2.9)*.26+trValue(uvCloud*7.4)*.14;
        float edge=uvCloud.x*.2+(haze-.5)*.36;
        float fog=1.-smoothstep(.08,.232,abs(edge));
        float3 c0=lerp(float3(.51,.623,.75),float3(1.,.96,.893),smoothstep(.14,.81,haze+.16*edge));
        c0+=exp(-.5*dot(q,q))*float3(.174,.105,.042);
        result=trDye(lerp(b,a,smoothstep(-.05,.05,edge)),c0,fog);
    }
    else if(_Mode==68){
        float2 cell=floor(q*7.3);
        float2 st=frac(q*7.3)-.5;
        float seed=trSeed(cell);
        float u=1.69*p-.34-.76*uv.x-.24*(1.-uv.y)+.32*(seed-.5);
        float star=(abs(st.x*st.y)*18.+.065*length(st));
        float glow=(exp(-star*4.)+1.4*exp(-32.*dot(st,st)))*exp(-96.*u*u);
        float mask=smoothstep(-.17,.165,u);
        float4 c=lerp(a,b,mask);
        result=trLight(c,lerp(float3(.24,.89,1.),float3(1.,.335,.637),seed),glow*ridge);
    }
    else {
        float4 curtain=StudioDrape(uv,smoothstep(.048,1.,abs(p*2.-1.)),.94,8.,p*6.,1.,float3(.78,.066,.224));
        result=trDye(lerp(a,b,swap),curtain.rgb,curtain.a);
    }
    return result;
}
#endif
