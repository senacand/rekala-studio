#ifndef STUDIO_TRANSITIONS
#define STUDIO_TRANSITIONS
// Inputs and output are premultiplied. The same shader renders the small
// gallery, scene changes and individual transparent layers.
float trSeed(float2 cell) {return Hash(cell,float3(.1231,.107,.091));}
float trValue(float2 p){
    float2 cell=floor(p),f=frac(p);
    f=f*f*(3.-2.*f);
    return lerp(lerp(trSeed(cell),trSeed(cell+float2(1,0)),f.x),
                lerp(trSeed(cell+float2(0,1)),trSeed(cell+1.),f.x),f.y);
}
float2 trRotate(float2 p,float angle){
    float a=cos(angle),b=sin(angle);return float2(a*p.x-b*p.y,b*p.x+a*p.y);
}
float2 trReflect(float2 uv){return 1.-abs(frac(uv*.5)*2.-1.);}
float trWipe(float d,float p,float softness){
    float t=p*(1.+2.*softness)-softness;
    return 1.-smoothstep(t-softness,t+softness,d);
}
float4 trMix(float2 u,float2 v,float k){return lerp(Read(trReflect(u)),Second(trReflect(v)),k);}
float4 trLight(float4 c,float3 tint,float amount){
    c.rgb+=tint*amount*c.a;
    return c;
}
#include "StudioPackCuts.hlsl"
float4 TransitionStyles(float2 uv,float4 a,float4 b,float p,float ridge){
    float2 r=uv-.5,aspect=_Size.xy/max(1.,min(_Size.x,_Size.y)),q=r*aspect;
    float radius=length(q),theta=atan2(q.y,q.x+1.e-8);
    float scale=length(aspect)*.5;
    float k=smoothstep(.14,.86,p);
    float3 orange=float3(1.,.36,.11);
    if(_Mode==12){
        float d=dot(a.rgb,float3(.2,.65,.15));
        return lerp(a,b,trWipe(1.-saturate(d/max(a.a,1.e-4)),p,.13));
    }
    if(_Mode==13){
        float2 v=q*4.;
        float f=trValue(v)*.58+trValue(v*2.4)*.25+trValue(v*5.8)*.12+trValue(v*13.)*.05;
        return lerp(a,b,trWipe(f*.76+.24*radius/scale,p,.046));
    }
    if(_Mode>=14&&_Mode<=18){
        float4 col=lerp(a,b,k);
        if(_Mode==14){
            float n=trValue(q*5.)*.11+trValue(q*25.)*.04+trSeed(floor(uv*_Size.xy*.38))*.02;
            float pos=uv.x*.72+uv.y*.11+n-p*1.3+.15;
            col=lerp(a,b,1.-smoothstep(-.02,.02,pos));
            return trLight(col,orange+float3(.08,.37,.65)*exp(-2500.*pos*pos),1.8*exp(-330.*pos*pos)*ridge);
        }
        if(_Mode==15){
            float2 sun=(uv-float2(p*1.55-.275,.2+.54*p))*aspect;
            float flare=exp(-9.*length(sun))*2.+exp(-105.*abs(sun.y))*exp(-1.7*abs(sun.x));
            float ghost=abs(length(q+float2(sun.x*.42,sun.y*.5))-.19);
            return trLight(col,float3(.66,.88,1.),ridge*(flare+.26*exp(-41.*ghost)));
        }
        if(_Mode==16)return trLight(col,1.,ridge*ridge*ridge*1.35);
        if(_Mode==17){
            float x=r.x*.75+r.y*.25+.86-p*1.72;
            float3 z=x+float3(-.082,0,.082);
            return trLight(col,float3(1.,.86,1.)*exp(-78.*z*z),ridge*1.16);
        }
        float warm=exp(-3.*length((uv-float2(.15,.76-p*.46))*float2(1.5,.83)));
        float bloom=exp(-3.1*length((uv-float2(.88,p*.52))*float2(1.1,1.8)));
        return trLight(col,orange*warm+float3(1.,.64,.19)*bloom,ridge*1.9);
    }
    if(_Mode==19){
        float4 col=lerp(a,b,p);
        col.rgb=lerp(col.rgb,(1.-(1.-a.rgb)*(1.-b.rgb))*col.a,ridge*.78);
        return col;
    }
    if(_Mode==20){
        float4 c=0.;
        [loop]for(int j=0;j<18;j++){
            float2 v=Spiral(j,2.39996)*sqrt((j+.5)/18.)*.043/aspect;
            c+=lerp(Read(uv+v*p),Second(uv+v*(1.-p)),p);
        }
        return c/18.;
    }
    if(_Mode==21)return lerp(a,b,trWipe(1.-uv.y,p,.025));
    if(_Mode==22)return lerp(a,b,trWipe(uv.x*.62+uv.y*.38,p,.006));
    if(_Mode==23){
        float seam=1.07-1.20*p+uv.y*.06;
        float d=uv.x-seam;
        if(d<0.)return a;
        if(d<.09*ridge){
            float4 fold=Read(float2(saturate(seam-d*.83),uv.y));
            fold.rgb=lerp(fold.rgb,.98*fold.a,.33+sin(d/max(.09*ridge,.001)*3.14)*.55);
            return fold;
        }
        b.rgb*=1.-.42*ridge*exp(-26.*(d-.09*ridge));return b;
    }
    if(_Mode==24)return abs(r.x)>.5*p?Read(uv-float2(sign(r.x)*.5*p,0.)):b;
    if(_Mode==25)return lerp(a,b,trWipe(2.*abs(r.y),p,.012));
    if(_Mode==26){
        float ix=floor(uv.x*9.);
        float t=smoothstep(0.,1.,p*1.33-ix*.04);
        return uv.y>t?Read(uv-float2(0,t)):Second(uv+float2(0,1.-t));
    }
    if(_Mode==27){
        float2 grid=q*9.;
        float parity=frac(dot(floor(grid),float2(.5,.5)))*2.;
        float d=lerp(frac(grid.x),1.-frac(grid.x),parity);
        return lerp(a,b,trWipe(.49*parity+.51*d,p,.02));
    }
    if(_Mode==28){
        float2 grid=ceil(aspect*4.);
        float2 id=floor(uv*grid),cell=frac(uv*grid)-.5;
        float ang=3.14159*saturate(p*2.1-dot(id/grid,float2(.7,.4)));
        float sx=cos(ang);
        if(abs(sx)<abs(cell.x)*2.)return lerp(a,b,p)*.25;
        float2 st=(id+.5+cell/float2(max(.002,abs(sx)),1.))/grid;
        float4 card=sx>0.?Read(st):Second(st);
        card.rgb*=.48+.52*abs(sx);return card;
    }
    if(_Mode==29){
        float2 grid=q*6.;grid.x+=.5*grid.y;
        float2 cell=floor(grid);
        float facet=step(1.,dot(frac(grid),float2(1.,1.)));
        float h=trSeed(cell+facet*.7);
        float t=smoothstep(.45*h,.45*h+.55,p);
        float2 v=(float2(h,trSeed(cell))-.5)*t*(1.-t);
        return trMix(uv+v,uv-v,t);
    }
    if(_Mode==30){
        float2 dots=frac(trRotate(q,.34)*22.)-.5;
        return lerp(a,b,trWipe(length(dots)*.98+.30*uv.x,p,.027));
    }
    if(_Mode==31){
        float slat=frac(uv.x*12.);
        float sx=cos(3.14159*p);
        float4 c=abs(sx)<abs(slat*2.-1.)?lerp(a,b,p)*.23:(sx<0?b:a);
        c.rgb*=.65+.35*abs(sx);return c;
    }
    if(_Mode>=32&&_Mode<=38){
        float d=abs(r.x)+abs(r.y);
        if(_Mode==33){
            // Symmetric heart with two lobes, a notch and a pointed tip.
            float2 v=float2(abs(q.x),q.y);
            float angle=atan2(v.x,v.y+.00001);
            // Radial distance to a heart outline, spaced every 15 degrees.
            // Linear interpolation keeps the cleft and bottom cusp crisp.
            const float lengths[13]={.42,.74,.88,.93,.95,.94,.88,.80,.74,.70,.70,.77,1.06};
            float u=angle*3.81971863;
            int slot=min((int)floor(u),11);
            float extent=lerp(lengths[slot],lengths[slot+1],u-slot);
            d=radius/max(.001,scale*1.55*extent);
        }
        if(_Mode==34)d=radius*(.43+.57*abs(frac((theta+1.5707963)*.7957747+.5)-.5)*2.)/scale;
        if(_Mode==35)d=frac(theta*.15915494+.25);
        if(_Mode==36)d=max(abs(r.x),abs(r.y))*2.;
        if(_Mode==37)d=frac(theta*.95492966+radius*.6);
        if(_Mode==38)d=radius*(.73+.27*cos(7.*theta))/scale;
        return lerp(a,b,trWipe(d,p,.008));
    }
    if(_Mode==39){
        float x=radius/scale-p;
        float2 wave=q/(radius+.0001)/aspect*sin(x*57.)*exp(-8.*abs(x))*.048*ridge;
        return trMix(uv+wave,uv-wave,1.-smoothstep(-.08,.08,x));
    }
    if(_Mode==40){
        float2 displacement=float2(sin(uv.y*12.+p*6.),cos(uv.x*17.-p*9.)*.46)*ridge*.094;
        return trMix(uv+displacement,uv-displacement,k);
    }
    if(_Mode==41){
        float tw=3.7*exp(-radius*2.1)*ridge;
        return trMix(.5+trRotate(q,-tw)/aspect,.5+trRotate(q,tw)/aspect,k);
    }
    if(_Mode==42){
        float bulge=1./(1.+2.1*ridge*exp(-6.*radius*radius));
        return trMix(.5+r*bulge,.5+r/bulge,k);
    }
    if(_Mode==43){
        float2 warp=float2(.92*ridge,.2*sin(p*6.283));
        return trMix(.5+r*(1.-warp),.5+r*(1.-warp.yx),k);
    }
    if(_Mode==44)return uv.x<1.-p?Read(float2(uv.x/(1.-p),uv.y)):Second(float2((uv.x-1.+p)/p,uv.y));
    if(_Mode==45){
        float ang=abs(frac(theta*1.2732395+p)-.5)*.785398;
        float2 v=.5+radius*float2(cos(ang),sin(ang))/aspect;
        v=lerp(uv,v,ridge);return trMix(v,v,k);
    }
    if(_Mode==46){
        float2 d=float2(trValue(q*float2(14.,32.)+p*2.),trValue(q*19.-p*7.));
        return trMix(uv+(d-.5)*ridge*.075,uv-(d-.5)*ridge*.075,k);
    }
    if(_Mode==47)return uv.y>p?Read(uv-float2(0,p)):Second(uv+float2(0,1.-p));
    if(_Mode==48){
        float4 image=0.;
        [loop]for(int i=0;i<13;i++){
            float2 v=float2(p*.66+ridge*(i-6.)*.031,0);
            image+=trMix(uv+v,uv+v-float2(.66,0),k);
        }
        return image/13.;
    }
    if(_Mode==49)return trMix(.5+r*(1.+p),.5+r*(.3+.7*p),k);
    if(_Mode==50)return trMix(.5+trRotate(q,2.2*p)/aspect,.5+trRotate(q,2.2*(p-1.))/aspect,k);
    if(_Mode==51){
        float sx=cos(p*3.14159);
        if(abs(2.*r.x)>abs(sx))return lerp(a,b,p)*.17;
        float2 st=.5+r/float2(max(.001,abs(sx)),1.+r.x*ridge*.56);
        float4 card=sx>0.?Read(st):Second(st);card.rgb*=.49+.51*abs(sx);return card;
    }
    if(_Mode==52){
        bool left=uv.x<1.-p;
        float t=left?uv.x/(1.-p):(uv.x-1.+p)/p;
        float dist=left?1.-t:t;
        float2 st=float2(t,.5+r.y*(1.+dist*ridge*.42));
        float4 c=left?Read(st):Second(st);
        c.rgb*=left?1.-p*.45:.55+.45*p;
        return abs(st.y-.5)>.5?lerp(a,b,p)*.18:c;
    }
    if(_Mode==53){
        float2 v=.5+r/max(.012,p);
        return all(abs(v-.5)<=.5)?Second(v):a*(1.-.25*ridge);
    }
    if(_Mode==54){
        float lineNoise=trSeed(float2(floor(uv.y*142.),floor(p*27.)));
        float wave=exp(-45.*abs(uv.y-p));
        float2 d=float2(ridge*((lineNoise-.5)*.03+wave*.37),0);
        return trMix(uv+d,uv+d,1.-smoothstep(-.035,.035,uv.y-p));
    }
    if(_Mode==55){
        float2 idx=floor(uv*float2(6.,18.)+floor(p*13.));
        float v=trSeed(idx);
        float2 d=float2((v-.5)*ridge*.37,0.);
        return trMix(uv+d,uv-d,trWipe(v,p,.01));
    }
    if(_Mode==56){
        float2 grid=_Size.xy/(1.+floor(62.*ridge*ridge));
        float2 st=(floor(uv*grid)+.5)/grid;
        return trMix(st,st,k);
    }
    if(_Mode==57){
        float t=abs(p*2.-1.);
        float2 st=.5+r/float2(saturate(.06+t*4.),max(t,.005));
        float4 col=all(abs(st-.5)<.5)?(p<.5?Read(st):Second(st)):0.;
        return trLight(col,1.,exp(-22.*t)*2.);
    }
    if(_Mode==58){
        float2 d=float2(.063*ridge,0.);
        float4 c=lerp(a,b,k);
        c.r=trMix(uv+d,uv-d,k).r;c.b=trMix(uv-d,uv+d,k).b;
        return c;
    }
    if(_Mode==59){
        float d=abs(uv.y-p);
        return trLight(uv.y>p?a:b,float3(.5,.91,1.),exp(-95.*d)*ridge);
    }
    if(_Mode==60){
        float4 c=lerp(a,b,k);c.rgb=lerp(c.rgb,c.aaa-c.rgb,smoothstep(.52,1.,ridge));
        return c;
    }
    if(_Mode==61){
        float j=floor(p*7.)/6.;
        float2 d=float2(0.,.2*ridge*sin(j*21.));
        return trMix(uv+d,uv-d,j);
    }
    if(_Mode==62){
        float x=uv.x*.82+abs(frac(uv.y*8.)-.5)*.36;
        return lerp(a,b,trWipe(x,p,.007));
    }
    if(_Mode==63){
        float brush=trSeed(float2(floor(uv.y*151.),1.));
        float edge=.7*uv.x+.19*trValue(uv*float2(2.,37.))+.11*brush;
        return lerp(a,b,trWipe(edge,p,.014));
    }
    return StudioPackCut(uv,a,b,p,ridge);
}
#endif
