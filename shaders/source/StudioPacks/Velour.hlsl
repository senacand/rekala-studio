#ifndef REKALA_STUDIO_VELOUR
#define REKALA_STUDIO_VELOUR
// Straight alpha. A fan of curved folds hangs from each side, with the
// innermost pleat drawn back most tightly around the tie near the floor.
float4 StudioDrape(float2 uv,float aperture,float depth,float folds,float sweep,float gold,float3 fabric){
    float fromEdge=min(uv.x,1.-uv.x);
    float y=uv.y;
    float gathered=sin(y*2.86+.37);
    float cover=(1.-aperture)*.512+aperture*(1.-aperture)*.37*(.76-gathered);
    float edge=cover-fromEdge;
    float facing=uv.x<.5?-1.:1.;
    float roll=fromEdge/max(.001,cover+.04);
    float s=(roll+aperture*y*y*.078+.007*sin(5.7*y+8.*roll))*folds;
    float wave=6.2831853*s;
    float3 reflection=float3(1.,.62,.42)*pow(max(0.,sin(wave-.75)),8.)*.19;
    float crease=sin(wave+.32*sin(s*3.43));
    float light=pow(saturate(crease*.47+.51),.72);
    float broad=exp(-3.3*pow(abs(uv.x-.5)*2.,2.))*(.85+.15*cos(y*7.+sweep));
    float3 c=fabric*lerp(1.,.24+light*.74,depth)+reflection*depth;
    c*=.73+.37*broad+.14*sin(s*2.9+y);
    c*=.52+.48*smoothstep(-.02,.28,y);
    float fringe=1.-smoothstep(.001,.004,abs(edge-.011));
    float cord=1.-smoothstep(.0007,.0018,abs(edge-.018));
    float3 thread=lerp(float3(.54,.21,.075),float3(1.,.89,.56),.56+.4*sin(48.*y+facing+sweep));
    c=lerp(c,thread,gold*max(fringe,cord));
    // The transition runs in a dynamic branch. Use absolute pixel size to keep AA independent of neighboring lanes.
    float aa=max(.0006,1.25/_Size.x);
    return float4(c,(1.-smoothstep(.996,1.,aperture))*smoothstep(-aa,aa,edge));
}
#endif
