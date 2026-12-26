Shader "Hidden/RekalaStudio/Packs/foldedNote" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"

            float _P_width, _P_height, _P_turn, _P_pitch, _P_curl, _P_side, _P_breeze, _P_emphasis, _P_paperR, _P_paperG, _P_paperB, _P_inkR, _P_inkG, _P_inkB;

struct Vary {
    float4 position:SV_POSITION;
    float2 tex:TEXCOORD0;
    float3 paperPos:TEXCOORD1;
    float side:TEXCOORD2;
};
float4 Canvas(float2 p,float z){
    float3 xy=mul((float3x3)_LayerToCanvas,float3(p/540.,1.));
    float3 offset=mul((float3x3)_LayerToCanvas,float3(0.,0.,1.));
    float depth=_LayerSize.w*z/1580.;
    xy+=offset*depth/max(.00001,offset.z);
    return float4(xy.x/_Size.z,-xy.y,0,xy.z);
}
Vary Vert(uint id:SV_VertexID){
    Vary o;
    uint cell=id/6;
    uint v=id%6;
    float2 subcell=float2(v==2||v==4||v==5,v==1||v==3||v==4);
    float2 st=(float2(cell%29,cell/29)+subcell)*(1.128/29)-.064;
    float2 paper=float2(_P_width,_P_height);
    float side;
    float signX=_P_side>.5?1:-1;
    float theta=radians(_P_turn),pitch=radians(_P_pitch),fold=_P_curl,wind=_P_breeze;
   // Parameterise the moving curl by arc length so the paper keeps its size.
   float2 a=float2(signX*.54499,.83844);
   float2 p=paper*(st-.5);
   float s=dot(p,a);
   float bend=0.00013+fold*.0063;
   float r=theta+s*bend;
   p+=a*((sin(r)-sin(theta))/bend-s);
   float z=(cos(theta)-cos(r))/bend;
   float corner=st.x*2.0-1.0;
   z+=sin(st.y*3.86+wind)*corner*6.4-4.0*corner*corner;
   side=cos(r);
   float2 q=float2(p.x,p.y*cos(pitch)-z*sin(pitch));
   z=p.y*sin(pitch)+z*cos(pitch);

    o.position=Canvas(q,z);
    o.position.y=-o.position.y;
    o.tex=st;o.paperPos=float3(q,z);o.side=side;
    return o;
}
float Letter(float2 st){
    float4 q=Canvas((st-.5)*float2(_P_width,_P_height),0);
    float2 source=.5+.5*q.xy/max(.00001,q.w);
    float a=srcAt(saturate(source)).a/max(.00001,(_LayerSize.z>0?_LayerSize.z:1));
    return all(source>=0)&&all(source<=1)?saturate(a):0;
}
float4 Pixel(Vary i):SV_Target{
    float2 paper=float2(_P_width,_P_height),tex=i.tex;
    float active=_P_emphasis,alpha=_LayerSize.z>0?_LayerSize.z:1,side=i.side;
    float3 pos=i.paperPos;
    float4 frag;
    float2 c=abs(tex-.5)*paper-.5*paper;
    float d=min(max(c.x,c.y),0.0)+length(max(c+.7,0.0))-.7;
    float w=max(.35,fwidth(d));
    float aa=1.0-smoothstep(-.68*w,.68*w,d);
    float3 normal=normalize(cross(ddx(pos),ddy(pos)));
    float light=clamp(dot(normal,normalize(float3(.29,.45,-.87))),0.0,1.0);
    float pen=Letter(tex);
    float border=exp(-.21*abs(d));
    float shade=(1.0-light);
    float3 stock=lerp(float3(1.0,.999,.988),float3(.685,.844,1.0),shade*shade+.11*border);
    stock-=float3(.067,.015,0.0)*(1.0-active);
    float3 cyan=lerp(float3(.106,.591,.754),float3(.016,.448,.623),active);
    stock*=float3(_P_paperR,_P_paperG,_P_paperB);
    float3 ink=float3(_P_inkR,_P_inkG,_P_inkB);
    float3 col=lerp(stock,ink+cyan*(1.0-active)*.25,pen*.996);
    if(side<0.0)col=lerp(stock*.55,stock,light)-pen*.033;
    col+=float3(.028,.046,.068)*border;
    float outside=exp(-max(d,0.0)*.22);
    frag=float4(lerp(stock*.84,col,aa),alpha*(aa+.33*(1.0-aa)*outside));

    return frag;
}
            ENDHLSL
        }
    }
    Fallback Off
}
