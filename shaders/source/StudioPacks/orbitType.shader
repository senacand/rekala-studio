Shader "Hidden/RekalaStudio/Packs/orbitType" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"
            #include "FullFrame.hlsl"
            float _P_speed, _P_phase, _P_turn, _P_radius, _P_height, _P_count, _P_gap, _P_waver, _P_split, _P_echo;

// Unwrap the isolated layer, preserving the shape of the letters as
// their distance from the centre changes.
float4 Ribbon(float angle,float radius,float bandRadius,float phase,float size,float lineNoise){
    float u=frac(-angle*.159154943*_P_count+phase+lineNoise*.002);
    float v=(radius-bandRadius)/max(.0001,size)+.5;
    if(v<0||v>1||u>=1-_P_gap)return 0;
    float2 extent=_LayerSize.z>0?_LayerSize.xy:float2(2*_Size.z,2);
    float2 tex=CanvasUV(float2(u/(1-_P_gap)-.5,v-.5)*extent);
    float2 shift=float2(_P_split/(1080*_Size.z),0);
    float4 middle=cropLod(tex,0);
    float4 l=cropLod(tex-shift,0),r=cropLod(tex+shift,0);
    float3 a=float3(l.a,middle.a,r.a);
    float cover=max(a.r,max(a.g,a.b));
    return float4(float3(l.r,middle.g,r.b)*a/max(.00001,cover),cover);
}
float4 Pixel(float4 pos:SV_POSITION):SV_Target{
    float2 uv=pos.xy/_Size.xy;
    float2 p=(uv-CanvasUV(0))*float2(2*_Size.z,-2);
    float clock=_Seconds*_P_speed+_P_phase;
    float radius=length(p),angle=atan2(p.y,p.x+1.e-6);
    float row=hash(float2(floor(p.y*205.),floor(clock*24.)))-.5;
    float tilt=_P_waver*(.044*sin(angle*3.-clock*.37)+.014*sin(13.*angle+.4*clock));
    float rr=radius+_P_waver*(.016*sin(angle*4.+.65*clock)+.033*sin(3.*angle+clock*.31)+.003*row);
    float size=_P_height*(1.+_P_waver*.2*cos(7.*angle-.75*clock));
    float4 front=Ribbon(angle+tilt,rr,_P_radius,clock*.063+_P_turn/360,size,row*_P_waver);
    if(_P_echo<=0)return front;
    float4 behind=Ribbon(angle+tilt,rr,_P_radius+size*1.32,-clock*.039,size*.82,row);
    behind.a*=_P_echo;
    float alpha=front.a+behind.a*(1.-front.a);
    return float4((front.rgb*front.a+behind.rgb*behind.a*(1-front.a))/max(.00001,alpha),alpha);
}
            ENDHLSL
        }
    }
    Fallback Off
}
