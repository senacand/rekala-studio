Shader "Hidden/RekalaStudio/Packs/borrowedLight" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"
            #include "FullFrame.hlsl"
            float _P_day, _P_support, _P_star, _P_skyBlue, _P_anxiety, _P_fill, _P_bounce, _P_reflection, _P_reply, _P_speed, _P_phase, _P_mix;

#include "Subject.hlsl"
float3 smudge(float2 st,float lod){
 float2 k=.0021*exp2(lod-2.0)*float2(1./_Size.z,1.0);
 return .25*(srcLod(st+float2(1.0,.6)*k,lod).rgb+srcLod(st+float2(-.6,1.0)*k,lod).rgb+
         srcLod(st+float2(-1.0,-.6)*k,lod).rgb+srcLod(st+float2(.6,-1.0)*k,lod).rgb);
}
#define day (_P_day)
#define support (_P_support)
#define star (_P_star)
#define skyBlue (_P_skyBlue)
#define anxiety (_P_anxiety)
#define bounce (_P_bounce)
#define reflection (_P_reflection)
#define reply (_P_reply)
#define t (_Seconds*_P_speed+_P_phase)

float4 Pixel(float4 pos:SV_POSITION):SV_Target{
    float2 uv=pos.xy/_Size.xy;
    float4 frag=0;
    float2 asp=float2(_Size.z,1),p=(uv-.5)*2.*asp;
    float4 src=srcAt(uv); float3 color=src.rgb;

    float2 st=uv;
    float mask=alphaAt(uv);
    float cover=_P_fill;
    float peep=1;
 float3 farGlow=smudge(st,4.8);
 float3 glow=smudge(st,3.0);
 float bright=dot(farGlow,float3(.19,.7,.11));
 float night=1.0-day;

 float3 grade=lerp(float3(.95,.97,1.0),float3(1.04,.974,.945),day);
 float3 mainTone=grade*lerp(float3(.92,.955,1.0),float3(.95,.951,.99),night);
    color*=lerp((float3)(1.0),mainTone,mask);
    color+=.065*mask*night*color*(1.0-color)+.128*mask*cover*color;
    float3 softLip=srcLod(st+float2(-.001,-.003),4.0).rgb;
    float ed=mask*(1.0-alphaAt(st+float2(.001,-.0055)));
    color+=ed*softLip*.125;
    color=lerp(color,float3(.089,.036,.134)+color*float3(1.06,.66,.93),.36*anxiety);
    float value=dot(color,float3(.21,.72,.07));
    color=lerp((float3)(value),color,1.085);
    color=lerp(color,color*float3(.78,.78,1.0)+.079*float3(.18,.12,.7),anxiety*.55);

    float shaft=bell((p.x+.80-.43*p.y+.18*sin(1.5*t))*2.1);
    float3 amber=float3(1.0,.72,.38);
    color+=support*(1.0-.39*day*mask)*(1.0-color)*(color*float3(.64,.59,.49)+amber*(.04+.217*shaft+.14*bell(1.7*(p.y-.91))));

    float fill=bell(.83*p.x)*bell(.97*(p.y-.34));
    float3 ice=lerp(float3(1.0,.994,1.0),float3(.195,.54,1.06),skyBlue);
    float3 back=lerp(color,ice,clamp((.31+.72*fill+.24*p.y),0.0,.98));
    back+=float3(.89,.83,1.0)*bell(length((p-float2(.56,.74))*1.51))*.89;
    color=lerp(color,back,star*(1.0-mask));
    color=lerp(color,color*float3(.794,.838,.942)+float3(.023,.011,.056),star*mask);
    float edge=mask*(1.0-alphaAt(st+float2(.003,.006)));
    float3 airy=float3(.6,.82,1.0)*bell(length(p-float2(.73,.81))*.98);
    color+=star*(.182*airy+float3(.2,.44,.59)*edge*.55+.11*float3(.74,.6,1.0)*bell(.94*(p.x+1.0)));
    color+=star*float3(.31,.74,1.0)*bell((p.y-.544+.172*p.x-.07*sin(t*2.1))*27.0)*bell(3.0*(p.x-.681))*.25;
    color=lerp((float3)(dot(color,float3(.21,.72,.07))),color,1.0+.18*support);
 color+=(1.0-color)*((.12+.14*day)*max(glow*glow-.057,0.0)+.36*pow(max(farGlow-.15,0.0),(float3)(2.0)))*(1.0-.70*mask);
 color+=pow(max(bright-.51,0.0),2.0)*float3(.14,.17,.23)*peep;

 color=lerp(color,float3(.8,.54,.46)*color+float3(.20,.083,.036),.075*day);
 if(reflection>.5){

    float3 landing=float3(.015,.035,.076)+float3(.495,.566,.649)*pow(max(color,0.0),float3(1.32,1.37,1.31));
    color=lerp(landing,color,mask);
 }

    color*=lerp(1.0,bounce,mask);
 if(reply>.5){

    color*=lerp(float3(.48,.53,.65),float3(.81,.82,.91),mask);
    color+=float3(.024,.017,.038)*mask;
 }

    frag=float4(lerp(src.rgb,color,_P_mix),src.a);

    return frag;
}
            ENDHLSL
        }
    }
    Fallback Off
}
