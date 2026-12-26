// One straight-alpha pass in the project's display space. Packed order is
// StudioGrade.Schema(). Curves interpolate five fixed input levels. A harmonic
// tangent at each interior point prevents overshoot, even with inverted keys.
float4 _Grade4,_Grade5,_Grade6,_Grade7,_Grade8,_Grade9;
float4 _Grade10,_Grade11,_Grade12;
float4 _Grade13,_Grade14,_Grade15,_Grade16,_Grade17;
float Gslope(float a,float b){return a*b<=0.?0.:2.*a*b/(a+b);}
float Gcurve(float x,float4 p,float endValue){
    float t=saturate(x)*4.;
    float4 d=float4(p.yzw,endValue)-p;
    float m1=Gslope(d.x,d.y),m2=Gslope(d.y,d.z),m3=Gslope(d.z,d.w);
    float v,delta,left,right;
    if(t<1.){v=p.x;delta=d.x;left=d.x;right=m1;}
    else if(t<2.){v=p.y;delta=d.y;left=m1;right=m2;t-=1.;}
    else if(t<3.){v=p.z;delta=d.z;left=m2;right=m3;t-=2.;}
    else {v=p.w;delta=d.w;left=m3;right=d.w;t-=3.;}
    return v+t*(left+t*(3.*delta-2.*left-right+t*(left+right-2.*delta)));
}
float3 WheelShift(float4 z){
    float2 v=z.xy;
    float3 tint=float3(v.x,-.5*v.x+.8660254*v.y,-.5*v.x-.8660254*v.y);
    return .23*(tint-Energy(tint)*_Grade12.w)+.38*z.z;
}
float3 GradeHsl(float3 color){
    float mx=max(max(color.r,color.g),color.b);
    float mn=min(min(color.r,color.g),color.b);
    float width=mx-mn;
    if(width<1e-5)return color;
    float h=mx==color.r?(color.g-color.b)/width:
        mx==color.g?2.+(color.b-color.r)/width:4.+(color.r-color.g)/width;
    h=frac(h/6.)*360.;
    float3 r=_Grade4.xyz,o=float3(_Grade4.w,_Grade5.xy),y=float3(_Grade5.zw,_Grade6.x),g=_Grade6.yzw;
    float3 c=_Grade7.xyz,b=float3(_Grade7.w,_Grade8.xy),p=float3(_Grade8.zw,_Grade9.x),m=_Grade9.yzw;
    float3 shift;
    if(h<30.)shift=lerp(r,o,smoothstep(0.,30.,h));
    else if(h<60.)shift=lerp(o,y,smoothstep(30.,60.,h));
    else if(h<120.)shift=lerp(y,g,smoothstep(60.,120.,h));
    else if(h<180.)shift=lerp(g,c,smoothstep(120.,180.,h));
    else if(h<235.)shift=lerp(c,b,smoothstep(180.,235.,h));
    else if(h<275.)shift=lerp(b,p,smoothstep(235.,275.,h));
    else if(h<325.)shift=lerp(p,m,smoothstep(275.,325.,h));
    else shift=lerp(m,r,smoothstep(325.,360.,h));
    float l=.5*(mx+mn),sat=width/max(1.e-6,1.-abs(2.*l-1.));
    l=saturate(l+.38*shift.z*smoothstep(.005,.18,width));
    width=(1.-abs(2.*l-1.))*saturate(sat*(1.+shift.y));
    return l+(Wheel((h+shift.x)/360.)-.5)*width;
}
float3 Neighbour(float2 uv,float radius,float3 center){
    float2 d=Px(float2(radius,0.));
    float4 mean=Premul(Read(uv+d))+Premul(Read(uv-d))+Premul(Read(uv+d.yx))+Premul(Read(uv-d.yx));
    return mean.a>1.e-5?mean.rgb/mean.a:center;
}
float4 ColorAdjust(ScreenPoint input):SV_Target {
    float4 src=Read(input.uv);
    float3 c=src.rgb;
    if(abs(_D.z)>.0001)c+=.8*_D.z*(c-Neighbour(input.uv,6.,src.rgb));
    if(_D.w>.0001)c+=1.45*_D.w*(src.rgb-Neighbour(input.uv,1.2,src.rgb));
    c*=exp2(_A.y/2.2);
    c*=exp2(float3(.56*_B.x+.16*_B.y,-.31*_B.y,-.56*_B.x+.16*_B.y));
    c=(c-.45)*(1.+_A.z)+.45+.35*_A.w;
    float l=saturate(Energy(c));
    c+=.34*(_C.x*smoothstep(.4,.96,l)+_C.y*(1.-smoothstep(.04,.6,l)))+
        .27*(_C.z*smoothstep(.68,1.,l)+_C.w*(1.-smoothstep(.0,.32,l)));
    c=pow(max(c,0.),exp2(-.85*_D.y));
    l=Energy(c);
    float chroma=max(c.r,max(c.g,c.b))-min(c.r,min(c.g,c.b));
    c=saturate(lerp(l.xxx,c,(1.+_B.z)*(1.+_B.w*(1.-saturate(chroma)))));
    c=lerp(c,.24+.67*c,_D.x);
    if(any(_Grade4)||any(_Grade5)||any(_Grade6)||any(_Grade7)||any(_Grade8)||any(_Grade9))c=GradeHsl(c);
    l=Energy(c)-.21*_Grade10.w;
    float feather=.065+.26*_Grade11.w;
    float dark=1.-smoothstep(.3-feather,.3+feather,l);
    float bright=smoothstep(.7-feather,.7+feather,l);
    c+=dark*WheelShift(_Grade10)+(1.-dark-bright)*WheelShift(_Grade11)+bright*WheelShift(_Grade12);
    c=float3(Gcurve(c.r,_Grade13,_Grade14.x),Gcurve(c.g,_Grade13,_Grade14.x),Gcurve(c.b,_Grade13,_Grade14.x));
    c.r=Gcurve(c.r,float4(_Grade14.yzw,_Grade15.x),_Grade15.y);
    c.g=Gcurve(c.g,float4(_Grade15.zw,_Grade16.xy),_Grade16.z);
    c.b=Gcurve(c.b,float4(_Grade16.w,_Grade17.xyz),_Grade17.w);
    return Dye(src,c);
}
