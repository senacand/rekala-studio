#ifndef STUDIO_RAIN
#define STUDIO_RAIN

// Coordinates are in frame heights, with Y increasing down the picture.
// Translate a stable field along the streak direction. Time never re-seeds
// a streak, so a reverse seek follows exactly the same path.
float RainPlane(float2 p,float seconds,float wind,float depth,float size,float key) {
    float2 down=normalize(float2(wind,1.));
    float2 across=float2(down.y,-down.x);
    float2 film=float2(dot(p,across),dot(p,down))/size;
    float lane=floor(film.x);
    float drift=Rand(float2(lane,key+3.71));
    float speed=.82+.37*drift;
    float2 q=float2(film.x,film.y*.43+drift*11.-seconds*6.85*speed);
    float2 id=floor(q)+key;
    float4 rnd=float4(Rand(id+7.3),Rand(id-12.35),Rand(id+41.32),Rand(id+79.1));
    float alive=smoothstep(rnd.x,rnd.x+.055,_A.z*1.055);
    float2 d=(frac(q)-float2(.12+.76*rnd.y,.38+.24*rnd.z))*float2(size,size/.43);
    float halfLen=min(size*.75,size*(.145+.132*rnd.w)*_B.z*speed);
    float along=d.y/max(halfLen,1.e-6);
    float dx=d.x+d.y*(.043*(rnd.x-.5));
    // The lens makes closer streaks wider and less distinct. Conserve the
    // integrated light when the projected line is narrower than one pixel.
    float physical=size*(.008+.011*rnd.z)*_B.w;
    float blur=depth*depth*_C.z*.029*size;
    float width=sqrt(physical*physical+blur*blur+.43/(_Size.y*_Size.y));
    float crossSection=exp2(-1.84*dx*dx/(width*width))*physical/width;
    float shoulder=1.-smoothstep(.26,.99,abs(along));
    float glint=.75+.25*sin(along*(8.+rnd.w*6.)+rnd.z*TAU);
    float filament=shoulder*glint*(.68+.28*along);
    float bead=exp2(-48.*(along-.42)*(along-.42));
    float profile=filament+.24*bead;
    return alive*crossSection*profile*(.47+.53*rnd.w);
}
float3 Shower(float2 uv,float3 c,float t) {
    float2 p=(Center(uv)-.5)*Aspect();
    float w=_B.y,s=max(.065,_A.y),seed=(_C.w+1.)*.773;
    float farRain=RainPlane(p,t,w*.91,.1,s*.032,seed+11.);
    float mid=RainPlane(p,t,w*1.04,.32,s*.053,seed+91.);
    float clear=RainPlane(p,t,w,.54,s*.085,seed+127.);
    float defocus=RainPlane(p,t,w*1.12,.98,s*.144,seed+159.);
    float ink=(farRain*.48+mid*.7+clear*.82+defocus*_C.x);
    float mist=_C.y*_A.z*(.49+.51*saturate(.5-p.y));
    float3 air=lerp(c,float3(.59,.69,.79),mist);
    float l=Energy(c);
    // Against the sky, the dark edge of a streak is more visible than the highlight.
    float3 tint=lerp(float3(.75,.86,.98),float3(.63,.70,.76),smoothstep(.65,.97,l));
    return lerp(air,tint,saturate(ink));
}

// x/y are the signed refraction vector, z is the amount of water, and w
// is a directional rim light. A faint opposite edge holds up on white.
float4 WaterLens(float2 q,float aa,float keep){
    float r2=dot(q,q);
    float alpha=keep*(1.-smoothstep(1.-aa,1.+aa,r2));
    float2 off=q-float2(-.33,-.48);
    float glint=exp2(-24.*dot(off,off));
    float rim=exp2(-19.*(r2-.68)*(r2-.68));
    float light=.82*glint+rim*(.38*q.y+.18*q.x)-.14;
    return float4(q*(.37+.54*r2),1.,light)*alpha;
}
// Beads sit at a point on the lens. Vary curvature independently of their
// location so that the largest drops don't all hug the same grid corner.
float4 GlassBeads(float2 p,float time,float lane,float seed,float amount,float power) {
    float2 grid=p*lane;
    float2 cell=floor(grid);
    float2 r=float2(Rand(cell+seed),Rand(cell+seed+51.67));
    float z=Rand(cell+seed-6.21);
    float scale=Rand(cell+seed+12.34);
    float cycle=frac(time*(.041+.055*scale)+Rand(cell+seed+22.27));
    float keep=smoothstep(z,z+.07,1.07*amount)*smoothstep(0.,.08,cycle)*(1.-smoothstep(.76,1.,cycle));
    float radius=(.063+.157*scale*scale)*lerp(.64,1.,smoothstep(0.,.6,cycle));
    float2 q=frac(grid)-(.5+(r-.5)*(.92-2.28*radius));
    q.x+=.125*q.y*(r.y*2.-1.);
    q.y*=.8+.19*r.x;
    q.x*=1.+.16*saturate(-q.y/radius);
    float aa=clamp(1.06*lane/(_Size.y*radius),.05,1.);
    float4 bead=WaterLens(q/radius,aa,keep);
    bead.xy*=power*(.35+.65*scale);
    return bead;
}
float4 Rivulet(float2 p,float seconds,float lanes,float key,out float path){
    float2 q=p*lanes;
    float id=floor(q.x);
    float r=Rand(float2(id,key));
    float theta=r*TAU;
    // Gravity overcomes surface adhesion intermittently. Bend the track in
    // glass space to keep its tiny satellite beads still when the head slides.
    float t=seconds*(.70+1.31*r)+theta;
    float advance=t-.65*sin(t*2.)+.086*sin(t*4.)+r*28.;
    float row=floor((q.y-advance)/4.);
    float2 shape=float2(id,row)+key;
    float random=Rand(shape);
    float keep=smoothstep(random,random+.08,1.08*_B.z*_C.w);
    float y=frac((q.y-advance)/4.)*4.-3.53;
    float wobble=.054*sin(q.y*2.7+theta)+.017*sin(q.y*5.8-theta);
    float dx=frac(q.x)-.27-.46*Rand(shape+8.4)-wobble;
    float radius=.057+.102*Rand(shape+4.32);
    float width=radius*(1.+.18*sin(t*2.));
    float2 drop=float2(dx/width,y/(radius*(1.48-.33*cos(t*2.))));
    drop.x*=1.+.17*saturate(-drop.y);
    float aa=clamp(1.19*lanes/(width*_Size.y),.04,1.);
    float4 lens=WaterLens(drop,aa,keep);
    float tail=keep*smoothstep(-3.52,-.45,y)*(1.-smoothstep(-.18,.02,y))*_C.x;
    path=tail*(1.-smoothstep(.52,1.34,abs(dx)/width));
    float along=q.y*3.87+theta;
    float per=Rand(float2(id+key,floor(along)));
    float rad=radius*(.12+.28*per);
    float2 small=float2(dx+(per-.5)*.05,(frac(along)-.5)*.255)/rad;
    float stream=exp2(-25.*dx*dx/(width*width))*tail;
    float4 tiny=WaterLens(small,min(1.,aa*3.),tail);
    return lens+(tiny*.79+float4(dx/width,-.1,.37,.10)*stream)*(1.-lens.z);
}
float4 WetGlass(float2 uv,float4 src){
    float2 p=(Center(uv)-.5)*Aspect();
    float t=_Seconds*_A.w+_B.x;
    float s=1./max(.075,_A.y);
    float trailA,trailB;
    float4 lens=Rivulet(p,t,8.5*s,13.21+_C.z,trailA);
    lens+=Rivulet(p,t*.77,14.3*s,73.12+_C.z,trailB)*(1.-lens.z);
    float clear=saturate(trailA+trailB);
    float fine=_B.z*_B.w;
    float4 beads=GlassBeads(p,t*.43,8.7*s,49.8+_C.z,_B.z*.52,1.);
    beads+=GlassBeads(p,t,20.6*s,7.6+_C.z,fine,.57)*(1.-beads.z);
    beads+=.69*GlassBeads(p,t,41.7*s,81.3+_C.z,fine*.79,.27)*(1.-beads.z);
    lens+=beads*(1.-lens.z)*(1.-clear);
    float2 offset=Px(float2(lens.x,-lens.y)*_A.z);
    float4 refracted=FoldRead(uv-offset);
    float fog=_C.y*(1.-max(clear,saturate(lens.z)))*_B.z;
    if(_C.y>0.){
        float2 d=Px(float2(2.7,1.48));
        float4 blur=(Premul(FoldRead(uv+d))+Premul(FoldRead(uv-d))+
                     Premul(FoldRead(uv+float2(d.x,-d.y)))+Premul(FoldRead(uv+float2(-d.x,d.y))))*.25;
        refracted=BlendAt(refracted,Straight(blur),saturate(2.*fog));
        refracted.rgb=lerp(refracted.rgb,float3(.7,.81,.94),fog*.21);
    }
    float tint=lens.w*_B.y;
    refracted.rgb=lerp(refracted.rgb,float3(.86,.94,1.),saturate(tint))*saturate(1.+min(0.,tint)*1.5);
    return BlendAt(src,refracted,_A.x);
}
#endif
