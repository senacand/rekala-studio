Shader "Hidden/RekalaStudio/Packs/inkStars" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"

            float _P_count, _P_seed, _P_speed, _P_phase, _P_size, _P_beat, _P_fall, _P_clear, _P_x, _P_y, _P_red, _P_green, _P_blue, _P_shimmer, _P_outline, _P_glow;

// One quad per star. A fixed seed determines each orbit and pen shape.
// There is no atlas, and a seek evaluates the same placement as playback.
struct Star {
    float4 pos:SV_POSITION;
    float2 xy:TEXCOORD0;
    nointerpolation float4 ink:COLOR0;
    nointerpolation float3 form:TEXCOORD1;
};
Star Vert(uint id:SV_VertexID){
    Star o=(Star)0;
    uint index=id/6, v=id%6;
    if(index>=(uint)_P_count) {o.pos=float4(-2,-2,0,1);return o;}
    float2 st=float2(v==2||v==4||v==5,v==1||v==3||v==4)*2.-1.;
    float2 salt=float2(index+.47,_P_seed*31.+.77);
    float seed=hash(salt),b=hash(salt+23.42),c=hash(salt-13.2),d=hash(salt.yx+.74);
    float time=_Seconds*_P_speed+_P_phase;
    float a=6.28318*seed+time*(.057+.15*d)*sign(c-.45);
    float r=sqrt(b)*1.13+.026*cos(time*1.18+seed*21);
    float2 orbit=float2(_Size.z*cos(a),sin(a))*r;
    float2 drift=float2((seed*2-1)*_Size.z+.1*sin(time*.81+seed*7.),frac(b+time*(.018+.05*d))*2.18-1.09);
    float2 center=lerp(orbit,drift,_P_fall);
    float2 dist=center-float2(_P_x,-_P_y);
    float twinkle=.5+.5*sin(time*(1.77+c)+d*31.8);
    float size=(.010+.080*c*c)*_P_size*(.96+.2*twinkle+.38*_P_beat);
    float shade=lerp(1.,smoothstep(_P_clear,_P_clear+.28,length(dist)),saturate(_P_clear*10));
    float3 color=lerp(float3(_P_red,_P_green,_P_blue),float3(1.,.988,.949),step(.45,hash(salt-4)));
    float2 p=st*1.35;
    float angle=seed*4.17+time*.15;
    float co=cos(angle),si=sin(angle);
    float2 unit=mul(float2x2(co,-si,si,co),p);
    o.pos=float4((center+size*unit)/float2(_Size.z,1.),0.,1.);
    o.xy=p;
    o.ink=float4(color,shade*lerp(1.,.12+.88*twinkle,_P_shimmer)*(.77+.23*c));
    o.form=float3(hash(salt+3.4),hash(salt+7.54),seed);
    return o;
}
float4 Pixel(Star i):SV_Target{
    float2 q=i.xy;
    float a=atan2(q.y,q.x+1.e-6);
    float r=length(q);
    float N=i.form.x<.61?4.:5.;
    float ray=pow(abs(cos(N*a*.5)),N==4.?3.8:1.52);
    float d=r-lerp(N==4.?.3:.52,.91,ray);
    float grain=hash(floor(q*73.+i.form.z*31.))-.5;
    d+=grain*.03+.021*sin(a*10.+i.form.z*7.);
    if(i.form.y<_P_outline)d=abs(d)-.084;
    float w=clamp(fwidth(d),.023,.54);
    float alpha=1.-smoothstep(-w*.6,w*.64,d);
    float shine= .45*exp(-max(.0,d)*6.)*_P_glow;
    return float4(i.ink.rgb+shine,(alpha*(.94+.12*grain)+shine)*i.ink.a);
}
            ENDHLSL
        }
    }
    Fallback Off
}
