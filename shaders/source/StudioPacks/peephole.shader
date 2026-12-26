Shader "Hidden/RekalaStudio/Packs/peephole" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"
            #include "FullFrame.hlsl"
            float _P_peep, _P_rad, _P_bend, _P_focus, _P_pulse, _P_anxiety, _P_shiver, _P_noiseGain, _P_phase, _P_speed, _P_shiftX, _P_shiftY, _P_x, _P_y, _P_drift;

#define t (_P_phase+_Seconds*_P_speed)
#define peep (_P_peep)
#define rad (_P_rad)
#define bend (_P_bend)
#define focus (_P_focus)
#define pulse (_P_pulse)
#define anxiety (_P_anxiety)
#define shiver (_P_shiver)
#define noiseGain (_P_noiseGain)

#include "Match.hlsl"
#define shiftX (_P_shiftX)
#define shiftY (_P_shiftY)

float4 Pixel(float4 pos:SV_POSITION):SV_Target{
    float2 uv=pos.xy/_Size.xy;
    float4 frag=0;

    float4 src=srcLod(uv,0.0);
    if(peep<=0.0){
        frag=src;
        return frag;
    }
    int2 extent=(int2)_Size.xy;
    float2 asp=float2(float(extent.x)/float(extent.y),1.0);
    float2 p=(uv-.5)*2.0*asp;
    float j=floor(t*24.0);
    float grain=(hash(pos.xy+float2(j*7.17,j*2.139))-.5)*noiseGain;
    float lineNoise=hash(float2(floor(p.y*124.0),floor(t*21.0)));
    float err=shiver*(lineNoise-.5);
    float rip=(sin(13.0*p.y-11.0*t)+sin(26.0*p.y+18.0*t))*.0014*anxiety;
    float2 u=p-float2(_P_x,_P_y)-_P_drift*float2(.008*sin(t*2.13),.012*cos(t*1.8));
    u.x+=err*.045*step(.37,abs(lineNoise-.5))+rip;
    float r=length(u*float2(1.-.06*_P_drift,1.0));
    float phi=atan2(u.y,u.x);
    float rim=r-rad;
    float2 d=u/asp;
    float proj=(.609+bend*min(2.05,r*r)+.015*anxiety*sin(24.0*r-3.0*t))*(1.0-.015*pulse);
    float2 st=.5+d*.5*proj+.5*FollowColor(float2(shiftX,shiftY))/asp;
    float af=smoothstep(.6,1.51,r);
    float lod=clamp(af*2.3+focus*3.1+2.5*smoothstep(-.13,.02,rim),0.0,4.6);
    lod=max(0,lod+min(0,log2(_Size.y/2160.0)));
    float2 split=d*(.00026+(.00044+.0023*af+.0021*anxiety)+.006*shiver);
    float4 refracted=srcLod(st,lod);
    float3 color=refracted.rgb;
    color.r=srcLod(st+split,lod).r;
    color.b=srcLod(st-split,lod).b;
    float3 black=float3(.013,.014,.031);
    float ringRef=bell((rim+.035)*18.0);
    float3 shade=float3(.042,.06,.105)*(.81+.12*sin(phi*4.0+t*.2));
    float3 reflected=srcLod(.5+.5*d*(.82-.16*rim),4.7).rgb;
    float light=.5+.5*sin(phi*3.1+.4*sin(t*1.2));
    float3 edge=shade+reflected*band(rim-.09,16.0)*.081;
    edge+=float3(.031,.042,.076)*bell((rim-.17)*15.0)*(.6+.52*light);
    edge+=float3(.052,.065,.098)*bell((rim-.313)*19.0)*light;
    edge=lerp(edge,black,.64*smoothstep(.05,.55,rim));
    float flare=pow(max(dot(normalize(u+.0001),float2(.683,.730)),0.0),12.0);
    color*=1.0-(.47+.112*anxiety)*smoothstep(rad*.56,rad+.08,r);
    color=lerp(color,edge,smoothstep(-.027,.027,rim));
    color+=float3(.36,.58,.8)*ringRef*(.041+.21*light*light+.12*flare);
    color+=float3(.42,.61,.87)*band(rim-.118,165.0)*(.1+.41*flare)*light;
    color+=float3(.61,.51,.44)*bell((rim+.078)*36.0)*flare*.33;
    color+=float3(.31,.45,.6)*.064*bell((rim+.11)*7.0)*light;
    // Dust fixed to the glass, slightly out of the focal plane.
    float2 cell=u*17.0;
    float2 block=floor(cell);
    float dust=hash(block);
    float2 dif=frac(cell)-.26-.48*float2(hash(block+9.0),hash(block-18.0));
    color+=float3(.72,.86,.99)*(.064+.07*af)*smoothstep(.83,1.0,dust)*bell(length(dif)*lerp(4.0,21.0,hash(block+3.0)));
    float ghost=.055*anxiety+.13*shiver;
    color+=ghost*float3(.93,.22,.64)*srcLod(st+float2(.018*anxiety,.004),1.0).rgb*step(r,rad);
    color*=1.0+smoothstep(650,1400,_Size.y)*(.012+.064*anxiety)*sin((p.y*251.0+t*1.3)*6.28);
    color+=.029*anxiety*lineNoise;
    float interference=bell((p.y-(frac(t*.56)-.5)*2.0)*36.0);
    color+=float3(.15,.36,.5)*anxiety*interference*(.3+.7*lineNoise);

    color*=1.0-.145*smoothstep(.79,2.06,length(p));
    color+=.78*grain*(.031+.038*anxiety);
    frag=lerp(src,float4(color,refracted.a),saturate(peep));

    return frag;
}
            ENDHLSL
        }
    }
    Fallback Off
}
