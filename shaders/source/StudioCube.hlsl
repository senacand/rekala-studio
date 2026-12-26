Texture2D _Table;
SamplerState sampler_Table;

float3 TableSample(float3 p){
    float2 tile=float2(fmod(p.z,_A.z),floor(p.z/_A.z));
    float2 uv=(tile*_A.y+p.xy+.5)*_D.xy;
    return _Table.SampleLevel(sampler_Table,uv,0).rgb;
}
float4 ColorTable(ScreenPoint input):SV_Target {
    float4 src=Read(input.uv);
    float3 p=saturate((src.rgb-_B.xyz)*_C.xyz)*(_A.y-1.);
    float3 c;
    if(_A.w>.5){
        float3 u=(p+.5)*_D.x;
        c.r=_Table.SampleLevel(sampler_Table,float2(u.r,.5),0).r;
        c.g=_Table.SampleLevel(sampler_Table,float2(u.g,.5),0).g;
        c.b=_Table.SampleLevel(sampler_Table,float2(u.b,.5),0).b;
    }else{
        float z=floor(p.b);
        c=lerp(TableSample(float3(p.rg,z)),
               TableSample(float3(p.rg,min(z+1.,_A.y-1.))),frac(p.b));
    }
    return Dye(src,c);
}
