float4x4 _Unproject;
float3 _Eye;
float3 ViewRay(float4 pixel){
    float2 uv=pixel.xy/_Size.xy;
    float4 h=mul(_Unproject,float4(2*uv-1,0,1));
    return normalize(h.xyz-h.w*_Eye);
}
float cloudNoise(float2 s){
    float2 i=floor(s),a=frac(s);a*=a*(3.-2.*a);
    return lerp(lerp(hash(i),hash(i+float2(1,0)),a.x),
                lerp(hash(i+float2(0,1)),hash(i+1.),a.x),a.y);
}
float Clouds(float2 u){
    float field=0.,power=.52;
    [unroll]for(int i=0;i<5;i++){
        field+=power*cloudNoise(u);
        u=mul(float2x2(1.6,-1.21,1.21,1.6),u)+.17;
        power*=.5;
    }
    return field;
}
