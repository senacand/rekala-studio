// Optional effects share a straight-alpha interface in design color space.
// The numbered passes and channel order are defined together in VisualLooks.cs.
#ifndef STUDIO_LOOKS
#define STUDIO_LOOKS
static const float TAU=6.28318530718;
static const float PI_MV=3.14159265359;
float2 Aspect(){return float2(_Size.z,1);}
float2 Turn(float2 p,float r){
    float s,c;sincos(r,s,c);
    return float2(p.x*c-p.y*s,p.y*c+p.x*s);
}
float Rand(float2 v){return Hash(v,float3(.1031,.103,.0973));}
float2 ReflectUV(float2 p){return 1.-abs(frac(p*.5)*2.-1.);}
float4 FoldRead(float2 p){return Read(ReflectUV(p));}
float3 Wheel(float h){return saturate(abs(frac(h+float3(0.,.6666667,.3333333))*6.-3.)-1.);}
float3 Pigment(float h){return .52+.48*cos(TAU*(h+float3(0.,.66667,.33333)));}
float Hue(float3 c){
    float2 axis=float2(2.*c.r-c.g-c.b,1.73205*(c.g-c.b));
    return frac(atan2(axis.y,axis.x+1.e-8)/TAU);
}
float4 Dye(float4 src,float3 c){return float4(lerp(src.rgb,saturate(c),saturate(_A.x)),src.a);}
float4 Premul(float4 c){return float4(c.rgb*c.a,c.a);}
float4 Straight(float4 c){return float4(c.rgb/max(c.a,1e-6),c.a);}
float4 BlendAt(float4 a,float4 b,float t){return Straight(lerp(Premul(a),Premul(b),saturate(t)));}
float4 Moved(float4 src,float2 q){return BlendAt(src,FoldRead(q),_A.x);}
float4 WithUnder(float4 src,float3 ink,float a){
    float t=saturate(a)*(1.-src.a);
    return Straight(float4(src.rgb*src.a+t*ink,t+src.a));
}
float3 ScreenTint(float3 c,float3 light){return c+(1.-c)*saturate(light);}
#include "StudioRain.hlsl"
float3 EdgeGradient(float2 uv,float radius){
    float2 p=Px(radius.xx);
    float4 a=Premul(Read(uv-p.xy)),b=Premul(Read(uv+p.xy));
    float4 c=Premul(Read(uv+float2(p.x,-p.y))),d=Premul(Read(uv+float2(-p.x,p.y)));
    return abs((a-b).rgb)+abs((d-c).rgb);
}
float4 Pigments(ScreenPoint f):SV_Target {
    float2 uv=f.uv;float4 src=Read(uv),a=_A,b=_B;float3 c=src.rgb;
    float l=Energy(c);
    if(_Mode==22){
        c=lerp(float3(a.w,b.xy),float3(b.zw,_C.x),smoothstep(a.y-.5*a.z,a.y+.5*a.z,l));
    }else if(_Mode==23){
        float3 k=float3(.57735,.57735,.57735);
        float t=radians(a.y);
        float3 z=c*cos(t)+cross(k,c)*sin(t)+k*dot(k,c)*(1.-cos(t));
        z+=l-Energy(z);
        float sat=max(max(c.r,c.g),c.b)-min(min(c.r,c.g),c.b);
        c=lerp(l,z,1.+a.z*(1.-sat));
    }else if(_Mode==24){
        float d=360.*abs(frac(Hue(c)-a.y/360.+.5)-.5);
        c=lerp(c,l,smoothstep(a.z*(1.-a.w),a.z+.01,d));
    }else if(_Mode==25)c=lerp(c,1.-c,smoothstep(a.y-.5*a.z,a.y+.5*a.z+.0001,c));
    else if(_Mode==26)c=lerp(c,1.-c,a.yzw);
    else if(_Mode==27){
        float3 tone=lerp(Wheel(a.z/360.),Wheel(a.w/360.),smoothstep(a.y-.33,a.y+.33,l));
        c+=(tone-Energy(tone))*sqrt(saturate(l*(1.-l)));
    }else if(_Mode==28){
        float3 m=lerp(c,l,a.y);
        c=lerp(2.*m*l,1.-2.*(1.-m)*(1.-l),smoothstep(.37,.61,l))*(1.-a.z)+a.z;
    }else if(_Mode==29){
        float fiber=.7*Rand(floor(uv*Aspect()*1080.))+.3*Field(uv*float2(67.,144.));
        float q=pow(saturate(l+.5*a.z*(fiber-.5)),a.y);
        c=lerp(float3(.025,.071,.28),float3(.99,.976,.91),q)+float3(0,.23,.27)*q*(1.-q)*3.;
    }else if(_Mode==30){
        float e=saturate(l*a.y+a.z);
        c=lerp(lerp(float3(.015,.006,.1),float3(.56,.04,.71),smoothstep(.05,.35,e)),float3(1.,.26,.04),smoothstep(.35,.61,e));
        c=lerp(c,float3(1.,.89,.16),smoothstep(.62,.86,e));
        c=lerp(c,1.,smoothstep(.82,1.,e));
    }else{
        c=lerp(c,l,a.z);
        c=lerp(a.y*float3(.86,.9,1.12),float3(1.,.99,.98),.62*c+.38*smoothstep(-.09,1.07,c));
        c+=a.w*float3(.11,.015,-.09);
    }
    return Dye(src,c);
}
float4 Signal(ScreenPoint f):SV_Target {
    float2 uv=f.uv,px=uv*1080.*Aspect();float4 src=Read(uv),a=_A,b=_B;
    float3 c=src.rgb;
    float t=a.w*_Seconds+b.x;
    if(_Mode==32){
        float wave=sin(uv.y*20.+t*4.)*.32+Field(float2(t*12.,uv.y*97.))-.49;
        wave+=1.2*exp(-abs(frac(t*.3)-uv.y)*39.);
        float2 q=uv+Px(float2(wave*a.y,0));
        float4 v=FoldRead(q);float2 dp=Px(float2(a.z,0));
        v.rgb=float3(FoldRead(q+dp).r,v.g,FoldRead(q-dp).b);
        v.rgb+=b.y*(Rand(floor(px*.58)+floor(t*24.))-.5);
        return BlendAt(src,v,a.x);
    }else if(_Mode==33){
        float2 d=uv-.5,q=.5+d*(1.+a.y*d.yx*d.yx*3.);
        float4 v=Read(q);
        float2 z=px/max(1.,a.w);
        float3 mask=.45+.55*Pigment(z.x);
        mask*=.64+.36*cos(TAU*z.y);
        v.rgb*=lerp(1.,mask*1.53,a.z);
        float2 edge=abs(q-.5);
        v.rgb*=1.-smoothstep(.484,.503,max(edge.x,edge.y));
        return BlendAt(src,v,a.x);
    }else if(_Mode==34){
        float tick=floor(t*11.);
        float row=floor((uv.y+Rand(tick.xx))*b.y);
        float seed=Rand(float2(row,tick));
        float pulse=step(1.-a.z,seed);
        float dx=a.y*(Rand(float2(tick,row))-.5)*2.*pulse;
        float2 q=uv+Px(float2(dx,0));
        float4 v=Read(frac(q));
        v.r=Read(frac(q+Px(float2(dx*.34,0)))).r;
        v.rgb+=pulse*(Rand(floor(q*float2(17.,4.))+tick)-.5)*.19;
        return BlendAt(src,v,a.x);
    }else if(_Mode==35){
        float roll=frac(uv.y-.26*t);
        float intensity=exp(-roll*4./a.y);
        float2 q=frac(uv+float2(.08*intensity*Field(float2(px.y,t*8.)),a.z*t));
        float4 v=Read(q);
        v.rgb+=intensity*(Rand(floor(px)+floor(24.*t))-.5);
        return BlendAt(src,v,a.x);
    }else if(_Mode==36){
        float2 dp=Px(Dir(a.z)*a.y);
        c=(float3(Read(uv+dp).r,Read(uv+dp.yx*float2(-1.,1.)).g,Read(uv-dp).b)-.5)*a.w+.5;
    }else if(_Mode==37){
        float2 seed=float2(floor(t*17.),3.);
        float2 jitter=float2(Rand(seed),Rand(seed.yx))-.5;
        float2 q=.5+(uv-.5)*.977+Px(jitter*a.y);
        float4 v=FoldRead(q);
        float dust=Rand(floor(px*.18)+seed);
        float scratch=1.-smoothstep(0.,.0019,abs(uv.x-frac(Rand(floor(seed*.14))+.014*sin(25.*t))));
        v.rgb=v.rgb*(1.+b.y*(Rand(seed+1)-.5))+a.z*(.6*step(.998,dust)+scratch*.6);
        return BlendAt(src,v,a.x);
    }else if(_Mode==38){
        float edge=a.y+b.y*(Field(float2(uv.x*13.,t))+.18*Field(float2(px.x*.28,t))-.59);
        float gap=uv.y-edge;
        float4 v=FoldRead(uv+Px(float2(sign(gap)*a.z,0)));
        v.rgb=lerp(v.rgb,float3(1.,.96,.89),1.-smoothstep(.002,.005+Rand(px)*.011,abs(gap)));
        return BlendAt(src,v,a.x);
    }else if(_Mode==39){
        float2 cell=floor(px/a.y);
        float2 u=frac(cell*.5)*2.,v=frac(floor(cell*.5)*.5)*2.;
        float d=(4.*(2.*abs(u.x-u.y)+u.y)+(2.*abs(v.x-v.y)+v.y)+.5)/16.;
        c=Read((cell+.5)*a.y/(1080.*Aspect())).rgb;
        c=floor((a.z-1.)*lerp(Energy(c),c,a.w)+d)/(a.z-1.);
    }else if(_Mode==40){
        float x=min(uv.x,1.-uv.x);
        float2 u=float2(x/max(.0001,a.y),frac(uv.y*a.z-3.*t));
        float2 d=abs(u-.5)-float2(.18,.16);
        float sprocket=1.-smoothstep(.06,.08,length(max(0.,d)));
        c=lerp(c,.017+float3(.87,.84,.76)*sprocket,step(x,a.y));
    }else{
        float2 dp=Px(a.y*Dir(a.z));
        float4 sum=Premul(src);
        float w=1.,weight=1.;
        [unroll]for(int j=1;j<=5;j++){
            w*=a.w;weight+=w;
            sum+=w*Premul(Read(uv-dp*j))*float4(.39+.92*Pigment(.13*j+.42),1.);
        }
        return BlendAt(src,Straight(sum/weight),a.x);
    }
    return Dye(src,c);
}
float4 Optics(ScreenPoint f):SV_Target {
    float2 uv=f.uv;float4 src=Read(uv),a=_A,b=_B;
    float2 center=Center(a.zw),d=(uv-center)*Aspect(),q=d;
    if(_Mode==42){
        float width=TAU/a.y;
        float angle=atan2(d.y,d.x+1e-8)+radians(b.x);
        float t=abs(frac(angle/width+.5)-.5)*width;
        q=Spiral(1.,t)*length(d)/b.y;
    }else if(_Mode==43){
        float v=1.-smoothstep(0.,b.x,length(d));
        q=Turn(d,radians(a.y)*v*v);
    }else if(_Mode==44){
        float v=saturate(1.-dot(d,d)/(b.x*b.x));
        q=d*(1.-v*a.y);
    }else if(_Mode==45){
        float2 axis=Dir(a.w);
        float u=dot(uv*Aspect()*1080.,axis)/a.z;
        float2 dp=Px(a.y*axis*(2.*frac(u)-1.));
        float4 v=FoldRead(uv+dp);v.r=FoldRead(uv+dp*(1.+b.x)).r;v.b=FoldRead(uv+dp*(1.-b.x)).b;
        return BlendAt(src,v,a.x);
    }else if(_Mode==46){
        return WetGlass(uv,src);
    }else if(_Mode==47){
        float2 pos=floor(uv*Aspect()*1080./a.z);
        float2 dp=Px((float2(Rand(pos),Rand(pos+1.46))-.5)*a.y*2.);
        float4 v=FoldRead(uv+dp);v.rgb=lerp(v.rgb,.94,a.w);
        return BlendAt(src,v,a.x);
    }else if(_Mode==48||_Mode==49){
        float blur=smoothstep(b.x,b.x+.0001+b.y,abs(dot((uv-.5)*Aspect(),Dir(a.z+90.))+.5-a.w));
        float4 sum=0;
        [loop]for(int j=0;j<24;j++){
            float k=(j+.5)/24.;
            float2 coord=_Mode==49?center+Turn(d,radians(a.y)*(k-.5))/Aspect():uv+Px(Spiral(j,2.39996)*sqrt(k)*a.y*blur);
            sum+=Premul(FoldRead(coord));
        }
        return BlendAt(src,Straight(sum/24.),a.x);
    }else if(_Mode==50){
        float2 dp=Px(a.y*d*pow(max(.001,length(d)),b.x-1.));
        float3 sum=0,w=0;float alpha=0;
        [unroll]for(int j=0;j<12;j++){
            float v=j/11.;float3 col=Wheel(v*.69);
            float4 c=Premul(FoldRead(uv+dp*(v-.5)));sum+=c.rgb*col;w+=col*c.a;alpha+=c.a;
        }
        return BlendAt(src,float4(sum/max(w,.0001),alpha/12.),a.x);
    }else{
        float2 pos=uv*Aspect()*1080./a.y;
        float2 v=frac(pos)-.5;
        float k=length(v)*2.;
        float4 r=FoldRead(uv-Px(v*a.y*a.z*saturate(1.-k*k)));
        r.rgb+=a.w*(.3*sin(6.*v.x)-1.2*smoothstep(.91,1.08,k));
        return BlendAt(src,r,a.x);
    }
    return Moved(src,center+q/Aspect());
}

float4 Lighting(ScreenPoint f):SV_Target {
    float2 uv=f.uv;float4 src=Read(uv),a=_A,b=_B;
    float3 c=src.rgb,glare=0.;
    float2 p=(uv-.5)*Aspect();float t=_Seconds*a.w+b.x;
    if(_Mode==52){
        float l=0.;
        [loop]for(int j=1;j<=32;j++){
            float2 offset=Px(Spiral(j,2.399963)*sqrt(j/32.)*a.y);
            float4 v=Read(uv+offset);
            l+=smoothstep(a.z-.08,a.z+.08,Energy(v.rgb))*v.a;
        }
        glare=lerp(float3(1,1,1),float3(1,.17,.04),a.w)*l/22.;
    }else if(_Mode==53){
        float2 axis=(Center(a.zw)-.5)*Aspect();
        float2 d=(p-axis)/a.y;
        float v=.006/max(.004,length(d))+.85*exp(-abs(d.y)*94.-abs(d.x)*3.);
        glare=b.rgb*v;
        [unroll]for(int j=1;j<6;j++){
            float2 q=p-axis*(1.-.61*j);
            float r=length(q)/(.021*a.y*(1.+j*.67));
            glare+=(.05*(1.-smoothstep(.84,1.,r))+.15*exp(-18.*abs(r-.93)))*Pigment(.14*j);
        }
    }else if(_Mode==54){
        float2 axis=Dir(a.y);
        float edge=dot(p,axis)+dot(.5*Aspect(),abs(axis));
        float clouds=.68+.35*sin(p.y*4.+t*2.)+.48*Field(float2(p.x*7.,p.y*4.+t));
        glare=b.yzw*clouds*exp(-edge*1.72/a.z);
        glare+=b.yzw*float3(.76,1.9,1.)*exp(-abs(edge-a.z*clouds*.22)*28.)*.33;
    }else if(_Mode==55){
        float along=dot(p,Dir(a.y));float x=frac(t)*(2.*a.z+1.+_Size.z)-a.z-.5-.5*_Size.z;
        float d=abs(along-x)/a.z;
        glare=b.yzw*(.62*exp(-d*d*1.55)+.22*exp(-abs(d-1.33)*9.));
    }else if(_Mode==56){
        int rays=b.x>=.5?3:2;
        [loop]for(int j=0;j<rays;j++){
            float2 dp=Px(Dir(a.w+j*(180./rays))*a.y);
            [loop]for(int k=-8;k<=8;k++){
                float2 u=uv+dp*k/8.;float4 v=Read(u);
                glare+=smoothstep(a.z-.07,a.z+.07,Energy(v.rgb))*v.rgb*v.a*(1.-abs(k)/9.)/13.;
            }
        }
    }else if(_Mode==57){
        float2 q=Turn(p,radians(a.z))*float2(5.,8.)/a.y;
        float g=Field(q+.33*t+Field(2.*q+.5*t));
        float light=smoothstep(.34,.65,g);
        c*=.65+.35*light;
        glare=light*lerp(float3(.32,.32,.34),float3(.53,.29,.08),b.y);
    }else if(_Mode==58){
        float k=frac(dot(p*1080.,Dir(a.w))/a.y+b.x);
        float d=abs(k-.5)*2.-a.z;
        c*=smoothstep(-.001-b.y,.001+b.y,d);
    }else if(_Mode==59){
        float2 q=(uv-Center(a.zw))*Aspect();
        float angle=degrees(acos(clamp(dot(q,Dir(a.y))/max(.0001,length(q)),-1.,1.)));
        float l=1.-smoothstep(b.x*(1.-b.y),b.x+.01,angle);
        c*=.31+.69*l;glare=l*b.z*float3(1.,.96,.86);
    }else if(_Mode==60){
        return Dye(src,c*(1.-a.z)+b.rgb*(Energy(EdgeGradient(uv,a.y))+.24*Energy(EdgeGradient(uv,a.y*2.4)))*a.w);
    }else{
        float2 q=Turn(p,radians(a.z))/a.y;
        float w=Field(q*float2(4.,.5)+t*.33);
        float v=q.y+.25*sin(q.x*6.+t)+.33*(w-.5);
        float curtain=exp(-abs(v)*7.)*(.23+.88*Field(float2(q.x*92.,t)));
        glare=Pigment(b.y+v*.72+w*.26)*curtain;
    }
    return Dye(src,ScreenTint(c,glare));
}
float3 Falling(float2 p,float t,int mode,float wind,float density,float soft){
    float3 sum=0;
    [unroll]for(int j=0;j<3;j++){
        float z=1.+j*.65;
        float s=mode==64?3.7:9.;
        float2 u=p*z*s;
        float v=mode==64?-.22:mode==65?-1.44:mode==68?0.:1.52;
        u.x-=(mode==68?0.:mode==64?.14:wind)*t*s;
        u.y-=v*t*(1.+.13*j);
        u.y+=Rand(float2(floor(u.x),3.91))*19.;
        float2 id=floor(u)+13.*j;
        float r=Rand(id),phase=r*TAU+t*1.3;
        float2 d=frac(u)-float2(.24+.52*Rand(id+7.),.25+.5*r);
        if(mode!=68)d.x+=.12*sin(phase);
        float reach=.52+.48*Rand(id+3.);
        float k=length(d)*z/reach;
        float blink=.57+.43*cos(phase*1.8);
        float3 item=0.;
        if(mode==62)item=(1.-smoothstep(.011,.064,k))*(.68+.32*blink)*float3(.89,.94,1.);
        else if(mode==64){
            float alpha=.55*(1.-smoothstep(.34-.33*soft,.341,k))+.26*exp(-abs(k-.29)*24.);
            item=alpha*(.81+.19*blink)*(.27+.73*Pigment(r*.25+wind));
        }else if(mode==65){
            float seed=length(d*float2(1.,.68))*z;
            item=(exp(-k*27.)+.5*exp(-seed*7.)+1.-smoothstep(.015,.034,k))*float3(1.,.24+.5*blink,.035)*blink;
        }else if(mode==66||mode==67){
            float2 q=Turn(d*z,phase*2.6)*float2(1.,1./(.14+.86*abs(cos(phase))));
            float leaf=length(float2(q.x,q.y*1.5+.021*abs(q.x/.08)))/reach;
            float mask=mode==66?(1.-smoothstep(.069,.089,leaf))*(1.-step(abs(q.y),.014)*step(.037,q.x)):
                1.-smoothstep(.061,.076,max(abs(q.x),abs(q.y)*2.4));
            float3 color=mode==66?float3(1.,.61+.23*r,.72+.26*r):.15+.85*Wheel(2.*r);
            item=color*mask*(.6+.4*blink);
        }else{
            float2 q=abs(d)*z;
            float glow=exp(-k*11.)+exp(-9.*sqrt(q.x*q.y*80.))*saturate(1.-k*4.);
            float star=(1.-smoothstep(.33,.51,sqrt(q.x)+sqrt(q.y)));
            item=(1.-.37*Wheel(wind+.5))*(glow+star*1.7)*blink;
        }
        sum+=step(1.-density,Rand(id+7.13))*item/(1.+.36*j);
    }
    return sum;
}
float4 Atmosphere(ScreenPoint f):SV_Target {
    float2 uv=f.uv;float4 src=Read(uv),a=_A,b=_B;
    float2 p=(Center(uv)-.5)*Aspect();float t=_Seconds*a.w+b.x;
    float3 c=src.rgb;
    if(_Mode==63){
        c=Shower(uv,c,t);
    }else if(_Mode<69){
        float3 d=Falling(p/a.y,t,_Mode,b.y,a.z,b.z);
        c=(_Mode==66||_Mode==67)?c*(1.-saturate(max(d.x,max(d.y,d.z))))+d:ScreenTint(c,d);
    }else if(_Mode==69){
        float2 q=p*float2(2.4,7.)/a.y;
        float fog=Cloud(q-float2(t*.47,0.),t)+.14*Field(q*3.);
        float k=smoothstep(0.,1.,-uv.y/a.z+fog+.62);
        c=lerp(c,b.yzw,k);
    }else if(_Mode==70){
        float2 q=(uv-Center(a.zw))*Aspect();
        float theta=atan2(q.y,q.x+1e-8)/TAU+.5;
        float n=theta*a.y,cell=floor(n);
        float rand=Rand(float2(cell,floor((_Seconds*b.y+b.z)*10.)));
        float r=length(q);
        float start=b.x+rand*.28;
        float w=saturate((r-start)*3.);
        float band=abs(frac(n)-.5);
        c=lerp(c,b.www,w*(1.-smoothstep(.14*w,.14*w+.056,band)));
    }else{
        float2 u=p*7./a.y;
        float2 id=floor(u);
        float first=96.,second=128.;
        [unroll]for(int y=-1;y<=1;y++)[unroll]for(int x=-1;x<=1;x++){
            float2 cell=id+float2(x,y);
            float2 v=cell+.5+.4*sin(t*2.+TAU*float2(Rand(cell),Rand(cell.yx+.5)))-u;
            float d=length(v);
            second=min(second,max(d,first));first=min(first,d);
        }
        float k=exp(-22.*(second-first))*a.z;
        c=ScreenTint(c*(1.-b.y*float3(.49,.26,0.)),float3(.58,.93,1.)*k);
    }
    return Dye(src,c);
}
float Plate(float2 p,float angle,float size,float density){
    float2 cell=frac(Turn(p,angle)/size)-.5;
    return 1.-smoothstep(-.042,.042,length(cell)-.61*sqrt(saturate(density)));
}
float4 PrintLab(ScreenPoint f):SV_Target {
    float2 uv=f.uv,px=(uv-.5)*1080.*Aspect();float4 src=Read(uv),a=_A,b=_B;
    float3 c=src.rgb;float l=Energy(c);
    if(_Mode==72){
        float graphite=Energy(EdgeGradient(uv,a.y))*a.w+.11*Rand(floor(px));
        c=(1.-graphite)*lerp(float3(.98,.95,.89),c,a.z)*(.72+.28*l);
    }else if(_Mode==73){
        float2 p=Turn(px,radians(a.z))/a.y;
        float u=abs(frac(p.x+.18*sin(p.y*.8))-.5);
        float v=abs(frac(p.y+.18*cos(p.x*.82))-.5);
        float shade=saturate((1.-l)*(.4+a.w));
        float ink=1.-smoothstep(-.05,.05,min(u-.47*shade,v-.74*shade+.31));
        c=lerp(float3(1.,.89,.66),float3(.08,.04,.12),ink);
    }else if(_Mode==74){
        float lines=smoothstep(.08,.51,Energy(EdgeGradient(uv,a.z)));
        c=floor(c*(a.y-1.)+.5)/(a.y-1.);
        c=lerp(c,float3(.032,.026,.07),a.w*lines);
    }else if(_Mode==75){
        float3 ink=(1.-c)*(.52+a.w);
        float k=min(ink.r,min(ink.g,ink.b))*.77;
        float w=radians(a.z);
        float3 plates=float3(Plate(px,w,a.y,ink.r-k),Plate(px,w+.5236,a.y,ink.g-k),Plate(px,w+1.0472,a.y,ink.b-k));
        c=float3(1.,.972,.91)*(1.-.87*plates)*(1.-.96*Plate(px,w+.7854,a.y,k));
    }else if(_Mode==76){
        float2 p=px/a.y,spacing=float2(1.,1.73205);
        float2 u=(frac(p/spacing)-.5)*spacing,v=(frac(p/spacing+.5)-.5)*spacing;
        float2 q=dot(u,u)<dot(v,v)?u:v;
        float2 absQ=abs(q);
        float r=max(absQ.x,dot(absQ,float2(.5,.8660254)));
        c=Read(uv-Px(q*a.y)).rgb;
        c*=1.+a.w*(.35-r+.32*sign(q.y));
        c*=1.-smoothstep(.48-a.z*.46,.51-a.z*.46,r);
    }else if(_Mode==77){
        float2 p=Turn(px,radians(a.z))/a.y;
        float2 q=frac(p);float n=step(q.x,q.y);
        float2 center=lerp(float2(.67,.33),float2(.33,.67),n);
        c=Read(uv+Px(a.y*Turn(center-q,-radians(a.z)))).rgb;
        c*=1.+(n-.5)*a.w;
    }else if(_Mode==78){
        float2 dp=Px(a.y*Dir(a.z));
        float light=Energy(Read(uv+dp).rgb-Read(uv-dp).rgb);
        c=lerp(.55,c,a.w)+light*2.;
    }else if(_Mode==79){
        float2 d=(uv-Center(a.zw))*Aspect();
        float arc=atan2(d.y,d.x+1e-8)*a.y+radians(b.x);
        float on=smoothstep(-.031,.031,sin(arc));
        c=lerp(lerp(float3(.9,.23,.1),float3(1.,.83,.36),on),c,b.y)*(.64+.61*on);
    }else if(_Mode==80){
        float2 q=px/a.y;
        float2 d=frac(q)-.5;
        c=Read(uv-Px(d*a.y)).rgb;
        float3 mask=Wheel(floor(frac(q.x)*3.)/3.);
        c*=a.w*(.49+.88*mask)*(1.-smoothstep(.44-a.z*.4,.49-a.z*.4,length(d)));
    }else{
        c=lerp(smoothstep(a.y-a.z,a.y+.0001+a.z,l),c,a.w);
    }
    return Dye(src,c);
}
float4 Mattes(ScreenPoint f):SV_Target {
    float2 uv=f.uv;float4 src=Read(uv),a=_A,b=_B;float mask=1.,inv=0.;
    if(_Mode<=85){
        float2 p=(uv-Center(a.zw));
        p=Turn(p*Aspect(),radians(b.y))/Aspect()*2./float2(a.y,b.x);
        float roundness=_C.x;
        float d=length(p)-1.;
        if(_Mode==82||_Mode==85){
            if(_Mode==85)p=float2(p.x+p.y,p.y-p.x);
            float2 q=abs(p)-1.+roundness;
            d=length(max(0.,q))+min(0.,max(q.x,q.y))-roundness;
        }else if(_Mode==83)d=length(p)-1.+.01*roundness;
        else if(_Mode==84){
            p.x=abs(p.x);
            // Circular lobes tangent to two straight lines meeting at a cusp.
            float2 v=float2(.44,1.41);
            float r=.56;
            float slope=atan2(v.x,v.y)+asin(r/length(v));
            float2 n=float2(cos(slope),-sin(slope));
            float2 tangent=float2(.44,.43)+r*n;
            d=p.y>=tangent.y?length(p-float2(.44,.43))-r:dot(p+float2(0,.98),n);
            d+=roundness*.065;
        }
        float aa=max(.001,fwidth(d)*.5);
        mask=1.-smoothstep(-aa-b.z,aa+b.z,d);inv=b.w;
    }else if(_Mode==86){
        float3 axis=b.rgb-Energy(b.rgb);
        float3 chroma=src.rgb-Energy(src.rgb);
        float distance=length(chroma-axis);
        mask=smoothstep(a.y,a.y+.0001+a.z,distance);
        float spill=saturate(dot(chroma,axis)/max(.001,dot(axis,axis)));
        src.rgb=saturate(src.rgb-axis*spill*a.w*(1.-smoothstep(a.y,a.y+.13+2.*a.z,distance))*a.x);
        inv=b.w;
    }else if(_Mode==87){
        mask=smoothstep(a.y-a.z*.5,a.y+a.z*.5+.0001,Energy(src.rgb));inv=a.w;
    }else if(_Mode==88){
        float2 axis=Dir(a.z);float s=dot((uv-.5)*Aspect(),axis)/dot(abs(axis),Aspect())+.5;
        float edge=s*(1.-a.w*.82)+.41*a.w;
        mask=1.-smoothstep(a.y-a.w*.4-.0001,a.y+a.w*.4+.0001,edge);inv=b.x;
    }else if(_Mode==89){
        float t=b.y*_Seconds+b.z;
        float field=saturate(1.72*Cloud(uv*Aspect()*6./a.z+t*.23,t)-.34);
        float k=a.y*(1.02+a.w)-.01-.5*a.w-field;
        mask=smoothstep(-a.w*.5-.001,a.w*.5+.001,k);
        src.rgb=lerp(src.rgb,float3(1.,.59,.12),a.x*(1.-smoothstep(0.,b.x+.0001,abs(k))));
    }else if(_Mode==90){
        float outside=0,inside=1;
        [loop]for(int j=0;j<32;j++){
            float2 dp=Px(Spiral(j,2.399963)*a.y*sqrt((j+1.)/32.));
            float z=Read(uv+dp).a;outside=max(outside,z);inside=min(inside,z);
        }
        src.rgb=lerp(src.rgb,b.rgb,(1.-inside)*a.w*a.x);
        return WithUnder(src,b.rgb,a.x*lerp(outside,smoothstep(.14,1.,outside),a.z));
    }else{
        float alpha=0;float2 q=uv-Px(float2(a.z,a.w));
        [loop]for(int j=0;j<36;j++)alpha+=Read(q+Px(Spiral(j,2.399963)*a.y*sqrt(j/36.))).a;
        return WithUnder(src,b.rgb,alpha/36.*a.x);
    }
    src.a*=lerp(1.,lerp(mask,1.-mask,inv),a.x);
    return src;
}
float4 Rhythm(ScreenPoint f):SV_Target {
    float2 uv=f.uv;float4 src=Read(uv),a=_A,b=_B;float t=_Seconds*a.w+b.x;
    float2 d=(uv-.5)*Aspect(),q=uv;
    if(_Mode==92){
        float angle=radians(a.z)*(Field(float2(t*5.,2.))-.5)*2.;
        float2 jitter=float2(Field(float2(t*13.,1.)),Field(float2(t*17.,7.)))-.5;
        q=.5+Turn(d,angle)/((1.+b.y)*Aspect())+Px(jitter*a.y*2.);
    }else if(_Mode==93){
        float phase=frac((_Seconds+b.x)*a.z/60.);
        float v=exp(-phase*(1.8+8.*a.w));
        float2 center=Center(b.yz);
        q=center+(uv-center)/(1.+a.y*v);
    }else if(_Mode==94){
        float2 axis=Dir(b.y);float wave=dot(d,axis)*a.z;
        q+=Px(float2(-axis.y,axis.x)*a.y*sin(TAU*(wave-t)));
    }else if(_Mode==95){
        float2 pos=d*float2(11.,5.)/a.z+t*float2(.32,1.27);
        float2 shift=float2(Field(pos),Field(pos.yx+7.3))-.5;
        q+=Px(a.y*shift*lerp(1.,1.-uv.y,b.y)*2.);
    }else if(_Mode==96){
        float2 center=Center(a.zw);float scale=1.+a.y*sin((_Seconds*b.x+b.y)*TAU);
        q=center+(uv-center)*float2(scale,1./scale);
    }else if(_Mode==97){
        q=uv*a.yz+b.xy;
        q=a.w>.5?ReflectUV(q):frac(q);
    }else if(_Mode==98){
        float2 center=Center(a.zw);
        [loop]for(int j=0;j<10;j++){
            float2 u=Turn((q-center)*Aspect(),radians(b.x))/(a.y*Aspect())+.5;
            if(any(abs(u-.5)>.5))break;
            if(any(abs(u-.5)>.5-b.y))return Dye(src,1.);
            q=u;
        }
    }else if(_Mode==99){
        float2 center=Center(a.zw);float2 n=Dir(a.y)*(b.x>.5?-1.:1.);
        q=uv-2.*n*max(0.,dot(n,(uv-center)*Aspect()))/Aspect();
    }else if(_Mode==100){
        float stripe=frac(floor((b.y>.5?uv.x:uv.y)*a.y)*.5);
        float shift=(stripe>.25?-1.:1.)*sin(t*TAU);
        q=frac(uv+Px(a.z*shift*(b.y>.5?float2(0,1):float2(1,0))));
    }else{
        float2 p=(uv-Center(a.zw))*Aspect();float r=max(.008,length(p));
        float time=b.x*_Seconds+b.y;
        q=ReflectUV(float2((atan2(p.y,p.x+1e-8)/TAU+.5)*b.z+time,a.y/r-time*1.65));
    }
    return Moved(src,q);
}

// A small original test chart with saturated colors, midtones, specular
// highlights, hard edges and fine detail. Built once per open library.
float4 Coast(ScreenPoint f):SV_Target {
    float2 uv=Center(f.uv);
    if(_Mode==302){
        // A short transparent sample for lettering and registration effects.
        float2 v=(uv-.5)*float2(1.7778,1.);
        v.x+=.112*v.y;
        float2 s=float2(v.x+.105,v.y);
        float rise=abs(s.y);
        float d=max(abs(abs(s.x)-.082)-.018,rise-.074);
        d=min(d,max(abs(s.y-.027+abs(s.x)*1.22)-.021,max(abs(s.x)-.082,rise-.074)));
        float2 q=float2(v.x-.112,v.y);
        d=min(d,max(abs(q.y-.068+1.88*abs(q.x))-.038,rise-.074));
        float coverage=1.-smoothstep(-.008,.007,d);
        return float4(1.,.954,.905,coverage);
    }
    if(_Mode==301){
        float2 xy=(uv-float2(.37,.33))*Aspect();
        float3 sky=lerp(float3(.018,.036,.157),float3(.16,.59,.66),smoothstep(-.03,.78,uv.y));
        sky+=float3(.15,.33,.29)*exp(-7.*length(xy));
        float2 pt=uv*float2(38.,22.);
        sky+=step(.89,Rand(floor(pt)))*(1.-smoothstep(.015,.135,length(frac(pt)-.5)));
        sky=lerp(sky,float3(.89,1.,1.),1.-smoothstep(.123,.133,length(xy)));
        float2 town=uv*float2(11.,9.);
        float roof=.39+.32*Rand(float2(floor(town.x),11.));
        if(uv.y>roof){
            sky=float3(.058,.16,.278);
            float2 pane=town*float2(3.,2.);
            float2 edge=abs(frac(pane)-.5);
            if(uv.y>roof+.04&&edge.x<.22&&edge.y<.29&&Rand(floor(pane))>.5)
                sky=float3(.99,.73,.41);
        }
        if(uv.y>.82-.13*sin(uv.x*4.))sky=float3(.01,.034,.122);
        return float4(sky,1.);
    }
    float2 p=(uv-float2(.62,.395))*Aspect();
    float3 c=lerp(float3(.085,.086,.31),float3(.99,.43,.42),smoothstep(-.12,.49,uv.y));
    c=lerp(c,float3(1.,.8,.49),smoothstep(.31,.64,uv.y));
    c+=float3(.41,.27,.11)*exp(-length(p)*4.8);
    float sun=1.-smoothstep(.145,.156,length(p));
    c=lerp(c,float3(1.,.962,.77),sun);
    float coast=.523+.09*sin(uv.x*6.2-1.)+.14*Field(float2(uv.x*7.,0.));
    c=lerp(c,float3(.48,.23,.38),smoothstep(coast-.065,coast-.05,uv.y));
    c=lerp(c,float3(.18,.14,.32),smoothstep(coast-.009,coast+.004,uv.y));
    if(uv.y>.63){
        float wave=Rand(floor(uv*float2(27.,124.)));
        float band=exp(-abs(uv.x-.62+wave*.09-.045)*10.);
        c=lerp(float3(.16,.52,.64),float3(.03,.11,.27),smoothstep(.55,1.,uv.y));
        c+=wave*.12+float3(.99,.49,.23)*band*wave;
    }
    float2 house=uv-float2(.238,.57);
    float width=.023+house.y*.046;
    if(abs(house.x)<width&&house.y>-.37&&house.y<.16)
        c=lerp(float3(.99,.91,.74),float3(.85,.13,.18),step(.46,frac((house.y+.11)*7.)))*lerp(1.,.6,step(house.x,-.002));
    if((abs(house.x)<.033&&abs(house.y+.31)<.014)||(abs(house.x)<.02&&abs(house.y+.355)<.05)||
        abs(house.x)*1.9<house.y+.449&&house.y<-.39)c=float3(.08,.06,.18);
    if(abs(house.x)<.012&&abs(house.y+.353)<.023)c=float3(1.,1.,.74);
    float fore=.84-.21*cos(uv.x*5.1-.36)+.08*Field(float2(uv.x*21.,9.));
    c=lerp(c,float3(.026,.045,.103),smoothstep(fore-.008,fore+.003,uv.y));
    float alpha=1.;
    if(_Mode==86&&uv.y<.5&&sun<.2)c=float3(0.,1.,0.);
    if(_Mode==90||_Mode==91){
        float2 q=abs((uv-.5)*float2(1.,.6))-.193;
        alpha=1.-smoothstep(.033,.041,length(max(q,0.)));
    }
    return float4(saturate(c),alpha);
}
float4 ShowCard(ScreenPoint f):SV_Target {
    float4 sampleInk=Read(f.uv);
    float2 p=floor(f.pos.xy/12.);
    float z=.13+frac((p.x+p.y)*.5)*.18;
    return float4(lerp(float3(z,z+.012,z+.036),sampleInk.rgb,sampleInk.a),1.);
}
#endif
