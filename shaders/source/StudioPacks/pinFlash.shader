Shader "Hidden/RekalaStudio/Packs/pinFlash" {
    SubShader {
        Pass {
            Cull Off ZWrite Off ZTest Always
            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Pixel
            #include "StudioPack.hlsl"
            #include "FullFrame.hlsl"
            float _P_speed, _P_phase, _P_period, _P_size, _P_red, _P_green, _P_blue;

// Ink flares on twos, with a narrow filament and small satellite stars.
float glint(float2 p,float2 s){
 float2 q=abs(p)/s;
 float d=pow(q.x,.53)+pow(q.y,.53);
 return ring(1.0,d,max(.09,fwidth(d)*1.35));
}
float sparkle(float2 p,float size,float rot){
 float a=atan2(p.y,p.x+.00001)+rot;
 float d=length(p)/size;
 return ring(.79+.187*cos(5.0*a),d,max(.13,fwidth(d)*1.3));
}
float3 entry(float2 p,float age){
 float tick=floor(age*24.0);
 float spark=0.0;
 if(tick<1.0){
    spark=ring(0.0,p.y+.003-.009*p.x*p.x,.013)+glint(p-float2(.025,.126),float2(.018,.048));
 }else if(tick<3.0){
    spark=glint(p,float2(.54,.105))+sparkle(p-float2(.064,.236),.109,.28)
        +glint(p-float2(-.225,.155),float2(.018,.059))+bell(length(p-float2(.163,-.178))*62.0);
 }else if(tick<5.0){
    spark=glint(p,float2(.069,.438))+sparkle(p-float2(-.24,-.161),.092,-.13)
        +glint(p-float2(.285,-.18),float2(.026,.053));
 }else if(tick<8.0){
    spark=glint(p,float2(.098,.152))+sparkle(p-float2(.272,.01),.057,.52)
        +sparkle(p-float2(-.323,-.052),.053,-.14)+bell(length(p-float2(.079,.195))*92.0);
 }else{
    spark=glint(p,float2(.044,.078))+glint(p-float2(.098,-.17),float2(.02,.039))
        +bell(length(p-float2(-.098,-.116))*96.0);
 }
 return float3(_P_red,_P_green,_P_blue)*sat(spark)*(1.0-smoothstep(.365,.429,age));
}

float4 Pixel(float4 pos:SV_POSITION):SV_Target{
    float2 p=(pos.xy/_Size.xy-.5)*float2(2*_Size.z,-2);
    float t=_Seconds*_P_speed+_P_phase;
    float age=wrap(t,_P_period);
    float3 glintRGB=entry(p/_P_size,age);
    return LightInk(glintRGB);
}
            ENDHLSL
        }
    }
    Fallback Off
}
