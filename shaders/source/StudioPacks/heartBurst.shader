Shader "Hidden/RekalaStudio/Packs/heartBurst" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"
            #include "FullFrame.hlsl"
            float _P_size, _P_x, _P_y, _P_angle, _P_red, _P_green, _P_blue, _P_flash, _P_punch, _P_speed, _P_phase, _P_period;

#include "Subject.hlsl"
#include "Match.hlsl"
// One mirrored pen path. The lobe is tangent to the flank, but both the
// notch and the tip are sharp joins. Measure the two strokes on the same
// curve so the glint stays inside the outline as it leaves the frame.
float2 kissLines(float2 q){
 q.x=abs(q.x);
 float2 inner=q/.916;
 float2 dist2=(float2)(16.0);
 float2 start=float2(0.0,.421);
 for(int j=0;j<2;j++){
    float2 a=start;
    float2 b=(j==0)?float2(.299,1.057):float2(1.0,-.135);
    float2 c=(j==0)?float2(1.0,.945):float2(.412,-.531);
    float2 d=(j==0)?float2(1.0,.325):float2(0.0,-.96);
    for(int i=1;i<=24;i++){
       float t=float(i)/24.0,u=1.0-t;
       float2 next=u*u*u*a+3.0*u*t*(u*b+t*c)+t*t*t*d;
       float2 edge=next-start;
       float2 f=q-start,g=inner-start;
       float2 s=clamp(float2(dot(f,edge),dot(g,edge))/dot(edge,edge),0.0,1.0);
       f-=s.x*edge;g-=s.y*edge;
       dist2=min(dist2,float2(dot(f,f),dot(g,g)));
       start=next;
    }
 }
 return sqrt(dist2);
}
float3 contact(float3 c,float2 p,float a,float mask){
 float weight=smoothstep(-.139,-.043,a)*(1.0-smoothstep(.09,.224,a));
 float blur=bell((a+.169)*17.0);
 float flash=bell((a+.005)*21.0)*_P_flash;
 // Let the artist key a tilted burst independently of the source.
 float side=radians(_P_angle);
 float2 q=mul(float2x2(cos(side),-sin(side),sin(side),cos(side)),p);
 float r=length(p);
 // Keep the full pin in frame over the vocal, then let it burst outward.
 float size=.532+.309*smoothstep(-.151,.015,a)+1.08*smoothstep(.042,.219,a);
 float2 h=kissLines(q/(size*_P_size));
 float pen=bell(73.0*h.x)+.39*bell(154.0*h.y);
 float ang=atan2(p.y,p.x);
 float ray=pow(max(0.0,cos(48.0*ang+sin(33.0*ang)*4.2)),12.0)*smoothstep(.78,1.93,r+.19*cos(18.0*ang));
 float3 blue=float3(_P_red,_P_green,_P_blue);
 c*=1.0-blur*.364;
 c+=weight*float3(.79,.9,1.0)*ray;
 c=lerp(c,float3(.895,.965,1.0),flash*(.13+.51*(1.0-mask)));
 // Hold a thin blue edge against the backlight, including during the flash.
 float fringe=weight*bell(12.0*h.x);
 c=lerp(c,min(c*.886,float3(.395,.589,.807)),fringe);
 c+=weight*(blue*(.84*pen+.47*bell(16.0*h.x))+.78*pen);
 return c;
}

float4 Pixel(float4 pos:SV_POSITION):SV_Target{
    float2 uv=pos.xy/_Size.xy;
    float4 frag=0;
    float2 asp=float2(_Size.z,1),p=(uv-.5)*2.*asp;
    float4 src=srcAt(uv); float3 color=src.rgb;

    float mask=alphaAt(uv);
    p-=FollowColor(float2(_P_x,_P_y));
    float mw=wrap(_Seconds*_P_speed+_P_phase+.23,_P_period)-.23;
    if(mw>.23)return src;
    float2 st=uv;
 if(mw<1.0) {
    float hit=bell((mw+.014)*24.0)*_P_punch;
    st=.5+(st-.5)*(1.0-.076*hit)+float2(.012*sin(95.0*mw),-.018*cos(74.0*mw))*hit;
 }

    float lod=0;
 lod=_P_punch*(3.48*bell((mw+.187)*16.0)+.86*bell((mw+.026)*43.0));

    color=srcLod(st,lod).rgb;
    float3 ink=contact(color,p,mw,mask);
    float strength=saturate(max(ink.r,max(ink.g,ink.b))-max(color.r,max(color.g,color.b)));
    float cover=max(src.a,strength);
    frag=float4((ink*src.a+max(0.,ink-color)*(1-src.a))/max(.0001,cover),cover);

    return frag;
}
            ENDHLSL
        }
    }
    Fallback Off
}
