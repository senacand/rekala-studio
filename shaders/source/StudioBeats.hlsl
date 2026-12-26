// A timing envelope shared by gallery, preview and render. Blending
// premultiplied samples avoids color fringes on translucent artwork.
float4 BeatAccent(ScreenPoint f):SV_Target {
    float2 uv=f.uv;
    float4 src=Read(uv);
    float2 center=float2(_B.y,1.-_B.z);
    float2 aspect=Aspect(),p=(uv-center)*aspect;
    float radius=length(p);
    float2 unit=p/max(radius,.00001);
    float amount=_B.x,style=_B.w;
    float elapsed=(_Seconds*60.-_A.z)*(_A.y/3600.)*exp2(1.-_C.y);
    // Recover tick-aligned boundaries even after a very long edit.
    float cycle=floor(elapsed+.0001);
    float t=saturate((elapsed-cycle)/max(.05,_A.w));
    float dir=frac(cycle*.5)<.25?1.:-1.;
    float hit=(1.-t)*(1.-t);
    if(_C.x>1.5){
        hit=abs(_C.z);
        dir=_C.z<0.?-1.:1.;
        t=1.-sqrt(hit);
    }else if(elapsed<-.0001||(_C.x>.5&&cycle>.5))return src;
    float h=amount*hit;
    if(h<.000001||_A.x<=0.)return src;
    [branch] if(_Mode==103){
        float2 ray=p/(1.+.54*h);
        float4 sum=Premul(FoldRead(center+ray/aspect));
        [unroll]for(int i=1;i<=5;i++)
            sum+=Premul(FoldRead(center+ray*(1.+.034*i*style*h)/aspect));
        return BlendAt(src,Straight(sum*.16666667),_A.x);
    }
    [branch] if(_Mode==104){
        float s=t*(1.6+3.*style)*TAU;
        float2 shove=float2(dir*cos(s*.67),sin(s+.85))*.086*h;
        float2 q=Turn(p,.09*h*cos(s)*dir)/(1.+.24*h)+shove;
        return Moved(src,center+q/aspect);
    }
    [branch] if(_Mode==105){
        float spin=dir*h*cos(t*(.5+style)*TAU);
        return Moved(src,center+Turn(p,1.26*spin)/(aspect*(1.+.36*h)));
    }
    [branch] if(_Mode==106){
        float r=(radius-(.09+t*length(aspect)*.77))/(.035+.18*style);
        float ripple=sin(r*4.)*exp(-r*r);
        float2 q=uv+unit*amount*(1.-t)*ripple*.061/aspect;
        return Moved(src,q);
    }
    [branch] if(_Mode==107){
        float z=(.13+.34*style)*(.8+t*.65);
        float4 echoA=FoldRead(center+(uv-center)/(1.+z));
        float4 echoB=FoldRead(center+(uv-center)/(1.+z*1.83));
        return BlendAt(src,BlendAt(echoA,echoB,.37),h*_A.x);
    }
    [branch] if(_Mode==108){
        float strip=floor(p.y*(7.+style*60.));
        float jump=2.*Rand(float2(strip,cycle+1.))-1.;
        return Moved(src,uv+float2(jump*abs(jump)*dir*.184*h/aspect.x,0.));
    }
    [branch] if(_Mode==109){
        float2 shift=Turn(unit,(style-.5)*PI_MV)*min(.056,radius*.56)*dir*h/aspect;
        float4 r=FoldRead(uv+shift),b=FoldRead(uv-shift);
        return Dye(src,float3(lerp(src.r,r.r,r.a),src.g,lerp(src.b,b.b,b.a)));
    }
    [branch] if(_Mode==110){
        float span=.16+.33*style;
        float2 q=(ReflectUV((uv-center)/(2.*span)+.5)-.5)*(2.*span);
        return BlendAt(src,FoldRead(center+q),_A.x*saturate(h*1.8));
    }
    [branch] if(_Mode==111){
        float2 px=1.6/float2(1080.*aspect.x,1080.);
        float3 dr=FoldRead(uv+float2(px.x,0.)).rgb-FoldRead(uv-float2(px.x,0.)).rgb;
        float3 du=FoldRead(uv+float2(0.,px.y)).rgb-FoldRead(uv-float2(0.,px.y)).rgb;
        float contour=saturate((length(dr)+length(du))*1.85);
        float3 ink=Pigment(style+radius*.6+t*.15)*contour;
        return Dye(src,src.rgb*(1.-h*.35)+ink*h*1.45);
    }
    [branch] if(_Mode==112){
        float d=radius/(.1+style*.84);
        float bulge=exp(-d*d*2.)*h;
        return Moved(src,center+(uv-center)/(1.+bulge*1.86));
    }
    [branch] if(_Mode==113){
        float4 sum=Premul(src);
        [unroll]for(int j=1;j<=7;j++){
            float2 q=Turn(p,(.13+.8*style)*dir*h*(j/7.));
            sum+=Premul(FoldRead(center+q/aspect));
        }
        return BlendAt(src,Straight(sum*.125),_A.x);
    }
    [branch] if(_Mode==114){
        float v=atan2(p.y,p.x+.00001)/TAU+.5;
        float2 dotGrid=frac(Turn(p,.65)*lerp(56.,142.,style))-.5;
        float gray=dot(float3(.2126,.7152,.0722),src.rgb);
        float dots=smoothstep(gray*.52,gray*.52+.05,length(dotGrid));
        float rays=Rand(float2(floor(v*286.),cycle));
        float stroke=smoothstep(.1+rays*.46,.25+rays*.6,radius);
        float3 printColor=lerp(src.rgb,src.rgb*.49+.56*(1.-dots),.7);
        float3 c=lerp(printColor,src.rgb*.095,stroke);
        return Dye(src,lerp(src.rgb,c,h));
    }
    [branch] if(_Mode==115){
        float second=max(0.,1.-abs((t-(.2+.42*style))/.16));
        float kick=amount*(hit+.57*second*second);
        float2 q=float2(1.+.42*kick,1.-.19*kick);
        return Moved(src,center+(uv-center)*q+float2(0.,.05*kick));
    }
    [branch] if(_Mode==116){
        float tiles=3.+round(13.*style);
        float2 cell=floor(p*tiles);
        float2 delta=(frac((cell.yx)*.5)*4.-1.)*float2(1.,.66)*dir;
        float2 q=p+delta*h*(.05+.28*Rand(cell));
        return Moved(src,center+q/aspect);
    }
    [branch] if(_Mode==117){
        float4 pushed=FoldRead(center+(uv-center)/(1.+.2*h));
        float dist=min(uv.y,1.-uv.y);
        float depth=(.065+.26*style)*h;
        pushed.rgb*=lerp(.065,1.,smoothstep(0.,.004,dist-depth));
        return BlendAt(src,pushed,_A.x);
    }
    [branch] if(_Mode==118){
        float col=floor(uv.x*3.)-1.;
        float2 q=center+float2(frac(uv.x*3.)-.5,uv.y-center.y)*float2(.46,.92);
        q.y+=col*h*.38*dir*style;
        float4 panel=FoldRead(q);
        panel.rgb*=1.-.2*abs(col);
        return BlendAt(src,panel,saturate(h*1.66)*_A.x);
    }
    [branch] if(_Mode==119){
        float slice=TAU/(3.+round(9.*style));
        float a=atan2(p.y,p.x+.000001);
        float r=abs(frac(a/slice+.5)-.5)*slice+h*dir*.8;
        float2 q=Turn(float2(radius,0.),r);
        return BlendAt(src,FoldRead(center+q/aspect),_A.x*saturate(h*1.5));
    }
    // The outer rush keeps the center clear for a face or lyric.
    float rays=floor((atan2(p.y,p.x+.00001)/TAU+.5)*(145.+style*460.));
    float start=.13+Rand(float2(rays,cycle))*.72+t*.3;
    float streak=smoothstep(start,start+.23,radius);
    return Dye(src,src.rgb+float3(.58,.9,1.)*streak*h*.78);
}
