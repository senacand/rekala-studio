Shader "Hidden/RekalaStudio/Packs/voiceNote" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"
            #include "FullFrame.hlsl"
            float _P_level, _P_progress, _P_gain, _P_width, _P_thick, _P_pulse, _P_plate, _P_button, _P_play, _P_red, _P_green, _P_blue;

// A plain strip and its button share the same editable Level track.
// The bars cover the track's full span, independent of a subsequent trim.
float _Bars[64];
float Shape(float distance){
    float unit=2./_Size.y;
    return 1.-smoothstep(-unit,unit,distance);
}
float Box(float2 p,float2 size,float radius){
    float2 q=abs(p)-size+radius;
    return length(max(q,0.))+min(max(q.x,q.y),0.)-radius;
}
float4 Pixel(float4 pos:SV_POSITION):SV_Target{
    float2 xy=(pos.xy/_Size.xy-.5)*float2(2.*_Size.z,-2.);
    float w=min(_P_width,.955*_Size.z);
    float k=min(1.,w/.96);
    float2 p=xy/k;
    w/=k;
    float plate=Shape(Box(p,float2(w,.237),.095));
    float3 ink=float3(_P_red,_P_green,_P_blue);
    float3 navy=lerp(float3(.043,.079,.171),float3(.159,.283,.396),sat(.44+.29*p.x/w+.88*p.y));
    float button=step(.5,_P_button);
    float left=-w+.09+.342*button,right=w-.09;
    float f=(p.x-left)/(right-left);
    float cell=(right-left)/64.;
    int bar=clamp((int)floor(f*64.),0,63);
    float level=sat(_Bars[bar]*_P_gain);
    float rise=.016+.115*level;
    float2 at=float2((frac(f*64.)-.5)*cell,p.y);
    float radius=.5*_P_thick*cell;
    float bars=Shape(Box(at,float2(radius,rise),radius))*step(0.,f)*step(f,1.);
    float front=smoothstep(-.002,.002,_P_progress-f);
    float3 painted=lerp(lerp(ink,navy,.68),ink,front);
    float2 center=p-float2(.218-w,0.);
    float d=length(center);
    float pulse=_P_level*_P_pulse;
    float disk=Shape(d-.125-.015*pulse)*button;
    float rim=Shape(abs(d-.149-.032*pulse)-.006)*button*(.14+.68*pulse);
    float pause=Shape(Box(float2(abs(center.x)-.031,center.y),float2(.016,.052),.007));
    float play=Shape(max(-.036-center.x,abs(center.y)*.866+center.x*.5-.033));
    float symbol=lerp(pause,play,step(.5,_P_play));
    float3 foreground=lerp(painted,lerp(ink,navy*.56,symbol),disk);
    float a=max(bars,max(disk,rim));
    float cover=a+plate*_P_plate*(1.-a);
    return float4(lerp(navy,foreground,a/max(.00001,cover)),cover);
}
            ENDHLSL
        }
    }
    Fallback Off
}
