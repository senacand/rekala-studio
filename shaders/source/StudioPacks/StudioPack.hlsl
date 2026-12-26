// Reference height is two world units or 1080 design pixels. Layers and
// filters carry straight alpha, including spill outside the original bounds.
float _Seconds, _Tick;
float4 _Size;
float4x4 _LayerToCanvas, _CanvasToLayer;
float2 LocalPoint(float2 uv){
    float3 p=mul((float3x3)_CanvasToLayer,float3((uv-.5)*float2(2*_Size.z,-2),1.));
    return p.xy/max(.000001,p.z);
}
float4 _LayerSize;
Texture2D<float4> _Source;
SamplerState sampler_Source;
float4 srcLod(float2 st,float level){return _Source.SampleLevel(sampler_Source,st,level);}
float4 srcAt(float2 st){return _Source.Sample(sampler_Source,st);}
float4 cropLod(float2 st,float level){return all(st>=0)&&all(st<=1)?srcLod(st,level):0.;}
float sat(float x){return saturate(x);}
float hash(float2 p){
    float3 q=frac(p.xyx*float3(.1031,.1030,.0973));
    q+=dot(q,q.yzx+33.33);
    return frac((q.x+q.y)*q.z);
}
float band(float x,float w){return exp(-abs(x)*w);}
float bell(float x){return exp(-x*x);}
float ring(float a,float r,float w){return 1.0-smoothstep(0.0,w,abs(r-a));}
float wrap(float x,float span){return x-span*floor(x/span);}
float4 LightInk(float3 c){
    float a=saturate(max(c.r,max(c.g,c.b)));
    return float4(c/max(.00001,a),a);
}
float2 CanvasUV(float2 p){
    float3 xy=mul((float3x3)_LayerToCanvas,float3(p,1));
    return .5+.5*xy.xy*float2(1/_Size.z,-1)/max(.00001,xy.z);
}
