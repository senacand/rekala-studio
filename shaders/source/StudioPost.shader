Shader "Hidden/RekalaStudio/Post"
{
    SubShader
    {
        ZTest Always ZWrite Off Cull Off
        HLSLINCLUDE
        #pragma target 4.5
        #include "StudioScreen.hlsl"
        Texture2D _Other, _Depth;
        int _Mode;
        float4 Second(float2 p){return _Other.SampleLevel(sampler_Source,p,0);}
        float2 Center(float2 p){return float2(p.x,1-p.y);}
        float2 Dir(float angle){float t=radians(angle);return float2(cos(t),-sin(t));}
        float2 Px(float2 v){return v/_Size.xy*(_Size.y/1080.);}
        float Energy(float3 c){return dot(c,float3(.2126,.7152,.0722));}
        float2 Spiral(float t,float theta){return float2(cos(t*theta),sin(t*theta));}
        float4 Basic(ScreenPoint input):SV_Target {
            float2 uv=input.uv,sz=_Size.xy;
            float4 src=Read(uv),a=_A;
            float3 c=src.rgb;
            if(_Mode==0){
                c*=exp2(a.x);c=(c-.5)*a.y+.5;
                c=lerp(Energy(c),c,a.z)*float3(1.+.32*a.w,1.,1.-.32*a.w);
            }else if(_Mode==1){
                c*=1.-a.x*smoothstep(a.y-.5*a.z,a.y+.5*a.z,length((uv-.5)*1.41421356));
            }else if(_Mode==2){
                float4 sum=float4(c*src.a,src.a);
                [loop]for(int i=1;i<=32;i++){
                    float4 m=Read(uv+Px(Spiral(i,2.39996323)*(sqrt(i/32.)*a.x)));
                    sum+=float4(m.rgb*m.a,m.a);
                }
                float4 outColor=lerp(float4(c*src.a,src.a),sum/33.,a.y);
                c=outColor.rgb/max(1e-5,outColor.a);src.a=outColor.a;
            }else if(_Mode==3){
                c+=a.x*(Hash(floor(input.pos.xy/max(.25,a.y))+_Tick,float3(.1031,.103,.0973))-.5);
            }else if(_Mode==4){
                float2 d=uv-.5,q=uv+2.*a.x*dot(d,d)*d;
                c=float3(Read(q+a.y*d).r,Read(q).g,Read(q-a.y*d).b);
                src.a=Read(q).a;if(any(abs(q-.5)>.5))c=0.;
            }else if(_Mode==5)c=lerp(c,a.yzw,a.x);
            else if(_Mode==6){
                float3 light=0;
                [loop]for(int i=0;i<28;i++){
                    float4 sampleInk=Read(uv+Px(Spiral(i,2.39996)*sqrt(i/28.)*a.z));
                    float3 v=sampleInk.rgb*sampleInk.a;
                    light+=v*smoothstep(a.y-.06,a.y+.06,Energy(v));
                }
                float3 glow=light*a.x/28.;
                float amount=saturate(max(glow.r,max(glow.g,glow.b)));
                float alpha=src.a+(1.-src.a)*amount;
                c=(c*src.a+glow)/max(1e-5,alpha);src.a=alpha;
            }else if(_Mode==7)c=lerp(c,a.y+(1.-a.y)*Energy(c),a.x);
            else if(_Mode==8){
                float k=max(1.,a.x*sz.y/1080.);
                float4 block=Read((floor(uv*sz/k)+.5)*k/sz);c=lerp(c,block.rgb,a.y);src.a=lerp(src.a,block.a,a.y);
            }else if(_Mode==9){
                float2 delta=Px(a.xy);float4 red=Read(uv+delta),blue=Read(uv-delta);
                c=float3(red.r*red.a,c.g*src.a,blue.b*blue.a);
                src.a=max(src.a,max(red.a,blue.a));c/=max(src.a,1.e-5);
            }else if(_Mode==10){if(any(abs(uv-.5)>.5-a.yx))c=float3(a.zw,_B.x);}
            else if(_Mode==11){float n=max(1.,floor(a.x+.5)-1.);c=lerp(c,round(c*n)/n,a.y);}
            else if(_Mode==12){
                float band=input.pos.y*1080./sz.y/max(1.,a.y)-_Tick*a.z/60.;
                c*=1.-a.x*(.5+.5*cos(6.283185*band));
            }else if(_Mode==13)return Read(lerp(uv,1.-uv,step(.5,a.xy)));
            return float4(c,src.a);
        }
        uint Scramble(uint n){
            n ^= n>>16u;n *= 0x7feb352du;n ^= n>>15u;
            n *= 0x846ca68bu;n ^= n>>16u;return n;
        }
        float Unit(uint n){return float(Scramble(n)>>8u)/16777216.;}
        float Corner(int2 cell){return Unit(uint(cell.x)*0x517cc1b7u^uint(cell.y)*0x9e3779b9u^uint(_C.w)*0x85ebca6bu);}
        float Field(float2 p){
            int2 i=(int2)floor(p);float2 f=frac(p);
            f=f*f*(3.-2.*f);
            return lerp(lerp(Corner(i),Corner(i+int2(1,0)),f.x),lerp(Corner(i+int2(0,1)),Corner(i+int2(1,1)),f.x),f.y);
        }
        float Cloud(float2 p,float t){
            float sum=0.,w=.516;
            [loop]for(int i=0;i<5;i++){
                sum+=w*Field(p);
                p=float2(1.66*p.x-1.2*p.y,1.2*p.x+1.66*p.y)+float2(3.7+t*.11,-7.3-t*.15);
                w*=.5;
            }
            return sum;
        }
        float4 Smoke(ScreenPoint input):SV_Target {
            float4 src=Read(input.uv),a=_A,b=_B,d=_D;
            float2 offset=input.uv-Center(b.xy);
            float edge=length(offset/max(.001,b.zw));
            float mask=1.-smoothstep(.05+.42*(1.-d.z),1.05+.42*d.z,edge);
            if(mask<=0.)return src;
            float t=_Seconds*a.w+d.x;
            float2 p=offset*float2(_Size.z,1.)/max(.04,a.y)-t*float2(d.y,.21);
            float2 vortex=float2(Cloud(p*.72+float2(.07*t,7.),t),Cloud(p.yx*.82+float2(-2.3,-.08*t),-t))-.5;
            float2 wind=p+a.z*2.65*vortex;
            float veil=Cloud(wind*.73+float2(-9.4,.03*t),.4*t);
            float ribbon=Cloud(wind*float2(1.25,2.2)+float2(2.5*veil,a.z*veil),t);
            float body=smoothstep(.37,.86,veil*.62+.38*ribbon);
            float plume=1.-smoothstep(.008,.13+.07*d.z,abs(.575-ribbon));
            float density=saturate(body*.94+plume*(.14+.32*body));
            float opacity=mask*a.x*(1.-exp(-density*1.5));
            return float4(lerp(src.rgb,_C.rgb*(.74+.38*veil+.12*plume),opacity),src.a);
        }
        struct Spark {float4 clip:SV_POSITION;float2 p:TEXCOORD0;float2 axis:TEXCOORD1;float2 gain:TEXCOORD2;};
        Spark Particle(uint id:SV_VertexID){
            static const float2 quad[6]={float2(-1,-1),float2(1,-1),float2(1,1),float2(-1,-1),float2(1,1),float2(-1,1)};
            uint key=(id/6u)*47u+uint(_C.w)*128657u;
            float4 a=_A,b=_B,d=_D;
            float t=_Seconds*a.w+d.x;
            float depth=Unit(key+2u);
            float speed=lerp(.046,.24,depth)*lerp(.72,1.28,Unit(key+3u));
            float2 up=float2(sin(radians(b.x)),cos(radians(b.x)));
            float2 side=float2(up.y,-up.x),span=float2(_Size.z,1.);
            float phase=6.283185*Unit(key+4u),q=t*(.8+Unit(key+5u))+phase;
            float freq=1.4+Unit(key+6u)*3.;
            float2 travel=t*speed*up+side*(b.y*speed)*(.37*sin(q)+.19*cos(q*.63));
            Spark o;
            o.axis=normalize(up+side*b.y*(.37*cos(q)-.12*sin(q*.63)))*(a.w<0.?-1.:1.);
            float pulse=.5+.5*sin(t*freq+phase);
            float radius=a.z*lerp(.28,1.25,depth)*lerp(.55,1.3,Unit(key+7u))*lerp(1.,.72+.55*pulse,d.y);
            radius=max(radius,.58*1080./_Size.y);
            float2 extent=span+.42;
            float2 center=(frac(float2(Unit(key),Unit(key+1u))+travel/extent)*extent-.21)/span;
            float falloff=lerp(1.,smoothstep(.04,.53,length((center-.5)*float2(1.3,1.))),d.z);
            float birth=saturate(a.y*720.-float(id/6u));
            o.gain=float2(radius,a.x*falloff*birth*(.28+.70*depth)*lerp(1.,.13+.87*pulse,d.y));
            o.p=quad[id%6u]*min(212.,radius*(3.65+4.1*d.w)+1.);
            o.clip=float4((center*2.-1.+o.p/(540.*span))*float2(1,-1),0,1);
            return o;
        }
        float4 Dust(Spark i):SV_Target {
            float2 p=i.p/i.gain.x;
            float tail=clamp(-dot(p,i.axis),0.,_D.w*4.);
            float r=length(p+i.axis*tail);
            float feather=.055+.9*_B.w+.46*1080./(_Size.y*i.gain.x);
            float core=1.-smoothstep(max(0.,.92-feather),1.+feather,r);
            float glow=exp(-r*r*.49);
            float twinkle=exp(-min(abs(p.x),abs(p.y))*6.-dot(p,p)*.28);
            float light=lerp(core*.82+.24*glow,.38*core+.28*glow+1.78*twinkle,_B.z);
            return float4(lerp(_C.rgb,1.,.42*_B.z*core),saturate(light*i.gain.y*exp(-.48*tail)));
        }
        float4 Motion(ScreenPoint input):SV_Target {
            float2 uv=input.uv,sz=_Size.xy;
            float4 src=Read(uv),a=_A,b=_B;
            float3 sum=0;
            float weight=0;
            float coverage=0;
            if(_Mode==16||_Mode==17){
                float2 v=_Mode==16?(Center(a.zw)-uv)*a.y:Px(Dir(a.z)*a.y);
                float2 origin=_Mode==16?uv:uv+v*(a.w-1.)*.5;
                [loop]for(int i=0;i<37;i++){
                    float t=(i+.5)/37.,w=.3+2.8*t*(1.-t);
                    float4 ink=Read(origin+t*v);sum+=ink.rgb*ink.a*w;coverage+=ink.a*w;weight+=w;
                }
                src.rgb=lerp(src.rgb*src.a,sum/weight,a.x);src.a=lerp(src.a,coverage/weight,a.x);src.rgb/=max(src.a,1e-5);
            }else if(_Mode==18||_Mode==19){
                bool rays=_Mode==19;
                float2 v=rays?(Center(a.zw)-uv)*a.y:Px(Dir(a.z)*a.y);
                float gate=rays?b.x:a.w;float3 tint=rays?b.yzw:b.xyz;
                [loop]for(int i=0;i<52;i++){
                    float t=(i+.5)/52.,k=rays?t:t*2.-1.,w=rays?1.-.86*t:exp(-2.8*abs(k));
                    float2 p=uv+k*v;
                    float3 value=Read(p).rgb;
                    float mask=any(abs(p-.5)>.5)?0.:smoothstep(gate-.09,gate+.07,Energy(value));
                    sum+=value*w*mask;weight+=w;
                }
                src.rgb=1.-(1.-src.rgb)*exp(-tint*sum*(a.x*2.1/weight));
            }else if(_Mode==20){
                float2 delta=(uv-Center(a.zw))*sz/sz.y;
                float r=length(delta),x=(r-a.y)/max(.001,b.x);
                float disp=sin(x*b.z*6.283185)*exp(-x*x*1.8)*b.y;
                src=lerp(src,Read(uv+Px(delta/max(.0001,r)*disp)),a.x);
            }else{
                float scale=max(1.5,a.y*sz.y/1080.);
                float2 v=Dir(a.z),up=float2(-v.y,v.x),p=(uv-.5)*sz;
                float2 grid=float2(dot(p,v),dot(p,up))/scale;
                float2 loc=floor(grid+.5);
                float2 center=.5+(v*loc.x+up*loc.y)*scale/sz;
                float2 t=(scale*.22)/sz,u=t*float2(1,-1);
                float3 avg=(Read(center+t).rgb+Read(center-t).rgb+Read(center+u).rgb+Read(center-u).rgb)*.25;
                float brightness=saturate((Energy(avg)-.5)*b.x+.5);
                float edge=.46/scale+.19*b.y;
                float radius=lerp(sqrt(max(0.,1.-brightness)*.31831),.71-sqrt(brightness*.25),1.-smoothstep(0.,.28,brightness));
                radius=lerp(radius,-edge,smoothstep(.93,1.,brightness));
                float dotInk=1.-smoothstep(radius-edge,radius+edge,length(frac(grid+.5)-.5));
                float3 ink=lerp(float3(1.,.986,.964),float3(b.zw,_C.x),dotInk);
                float3 color=saturate(src.rgb+(dot(ink,.3333.xxx)-Energy(src.rgb))*.76);
                src.rgb=lerp(src.rgb,lerp(ink,color,a.w),a.x);
            }
            return src;
        }
        float BlurAt(float2 p){
            int2 ij=(int2)clamp(p*_Size.xy,0.,_Size.xy-1.);
            float z=max(.00001,_Depth.Load(int3(ij,0)).r);
            float outside=max(0.,abs(z-_A.y)-_A.z);
            return sign(z-_A.y)*saturate(outside/z)*_A.x;
        }
        float4 Focus(ScreenPoint input):SV_Target {
            float2 uv=input.uv;
            float4 src=Read(uv);
            float here=BlurAt(uv),radius=abs(here);
            if(radius*_Size.y/1080.<.35)return src;
            // The camera is still premultiplied here. Filter coverage
            // alongside RGB so defocused silhouettes keep their soft edges.
            float4 sum=src;float total=1.;
            [loop]for(int j=1;j<=48;j++){
                float r=sqrt((j-.5)/48.)*radius;
                float2 p=uv+Px(r*Spiral(j,2.39996323));
                float other=BlurAt(p);
                float w=1.-smoothstep(abs(other),abs(other)+1.,r);
                if(here<0.&&other>here)w=1.;
                if(here>0.&&other<0.)w*=.18;
                float4 value=Read(p);
                w*=1.+.32*max(0.,Energy(value.rgb)-.55);
                sum+=value*w;total+=w;
            }
            return sum/total;
        }
        #include "StudioTransitions.hlsl"
        float4 Cut(ScreenPoint i):SV_Target {
            float2 uv=i.uv;
            float p=_A.x;
            float4 a=Read(uv),b=Second(uv);
            // A one-sided color fade changes the exposed layer, preserving
            // coverage. Leave pixels outside its silhouette transparent.
            if(_A.z>0.&&_A.y>0.&&(_Mode==1||_Mode==2)){
                float shade=_Mode==1?0.:1.;
                float4 matte=float4(shade,shade,shade,1.)*max(a.a,b.a);
                return a.a>0.?lerp(a,matte,p):lerp(matte,b,p);
            }
            if(p<=0.)return a;
            if(p>=1.)return b;
            float2 delta=uv-.5,aspect=_Size.xy/max(_Size.x,_Size.y);
            float mask=p,ridge=4.*p*(1.-p);
            if(_Mode==1||_Mode==2){
                float v=_Mode==1?0.:1.;
                float coverage=_A.z>0.?max(a.a,b.a):1.;
                float4 hold=float4(v,v,v,1.)*coverage;
                if(_A.y==0.)return p<.5?lerp(a,hold,smoothstep(0.,.485,p)):lerp(hold,b,smoothstep(.515,1.,p));
            }else if(_Mode==3)mask=1.-smoothstep(p*1.1-.1,p*1.1,uv.x);
            else if(_Mode==4)return uv.x<1.-p?Read(uv+float2(p,0)):Second(uv-float2(1.-p,0));
            else if(_Mode==5)mask=1.-smoothstep(p*1.035-.035,p*1.035,length(delta*aspect)/length(.5*aspect));
            else if(_Mode==6){
                float seed=Hash(floor(uv*240.*aspect),float3(.1031,.103,.0973));
                mask=smoothstep(seed*.85,seed*.85+.15,p);
            }else if(_Mode==7){
                a=Read(.5+delta*(1.-.5*p));b=Second(.5+delta*(1.+.4*(1.-p)));
                mask=smoothstep(.15,.85,p);
            }else if(_Mode==8){
                [loop]for(int j=1;j<=36;j++){
                    float2 dp=Spiral(j,2.39996)*sqrt(j/36.)*ridge*.029/aspect;
                    a+=Read(uv+dp);b+=Second(uv+dp);
                }
                a/=37.;b/=37.;
            }else if(_Mode==9){
                float u=dot(uv,float2(.83,.17)),x=p*1.5-.25;
                float4 frag=lerp(a,b,1.-smoothstep(x-.1,x+.1,u));
                frag.rgb+=float3(.78,.91,.99)*frag.a*exp(-180.*(x-u)*(x-u))*ridge;
                return frag;
            }else if(_Mode==10)mask=1.-smoothstep(p*1.035-.035,p*1.035,abs(delta.x)*2.);
            else if(_Mode==11)mask=1.-smoothstep(p*1.06-.06,p*1.06,frac(uv.y*8.));
            else if(_Mode>=12)return TransitionStyles(uv,a,b,p,ridge);
            return lerp(a,b,mask);
        }
        #include "StudioLooks.hlsl"
        ENDHLSL
        Pass {
            HLSLPROGRAM
            #pragma vertex Full
            #pragma fragment Basic
            ENDHLSL
        }
        Pass {
            HLSLPROGRAM
            #pragma vertex Full
            #pragma fragment Smoke
            ENDHLSL
        }
        Pass {
            Blend SrcAlpha OneMinusSrcAlpha, Zero One
            HLSLPROGRAM
            #pragma vertex Particle
            #pragma fragment Dust
            ENDHLSL
        }
        Pass {
            HLSLPROGRAM
            #pragma vertex Full
            #pragma fragment Motion
            ENDHLSL
        }
        Pass {
            HLSLPROGRAM
            #pragma vertex Full
            #pragma fragment Focus
            ENDHLSL
        }
        Pass {
            HLSLPROGRAM
            #pragma vertex Full
            #pragma fragment Cut
            ENDHLSL
        }
        Pass {
            HLSLPROGRAM
            #pragma vertex Full
            #pragma fragment Pigments
            ENDHLSL
        }
        Pass {
            HLSLPROGRAM
            #pragma vertex Full
            #pragma fragment Signal
            ENDHLSL
        }
        Pass {
            HLSLPROGRAM
            #pragma vertex Full
            #pragma fragment Optics
            ENDHLSL
        }
        Pass {
            HLSLPROGRAM
            #pragma vertex Full
            #pragma fragment Lighting
            ENDHLSL
        }
        Pass {
            HLSLPROGRAM
            #pragma vertex Full
            #pragma fragment Atmosphere
            ENDHLSL
        }
        Pass {
            HLSLPROGRAM
            #pragma vertex Full
            #pragma fragment PrintLab
            ENDHLSL
        }
        Pass {
            HLSLPROGRAM
            #pragma vertex Full
            #pragma fragment Mattes
            ENDHLSL
        }
        Pass {
            HLSLPROGRAM
            #pragma vertex Full
            #pragma fragment Rhythm
            ENDHLSL
        }
        Pass {
            HLSLPROGRAM
            #pragma vertex Full
            #pragma fragment ColorAdjust
            #include "StudioGrade.hlsl"
            ENDHLSL
        }
        Pass {
            HLSLPROGRAM
            #pragma vertex Full
            #pragma fragment ColorTable
            #include "StudioCube.hlsl"
            ENDHLSL
        }
        Pass {
            HLSLPROGRAM
            #pragma vertex Full
            #pragma fragment BeatAccent
            #include "StudioBeats.hlsl"
            ENDHLSL
        }
        Pass {
            HLSLPROGRAM
            #pragma vertex Full
            #pragma fragment Coast
            ENDHLSL
        }
        Pass {
            HLSLPROGRAM
            #pragma vertex Full
            #pragma fragment ShowCard
            ENDHLSL
        }
    }
}
