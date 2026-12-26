Texture2D<float4> _StudioMoments;
float _P_follow, _P_trackX, _P_trackY, _P_trackRange;
float2 FollowColor(float2 anchor){
    if(_P_follow<=0)return anchor;
    float3 moment=_StudioMoments.Load(int3(0,0,6)).xyz;
    float2 measured=float2(_P_trackX,_P_trackY)+moment.xy*(_P_trackRange/max(1.e-6,moment.z));
    // Reject isolated noise and a solid field with no distinct subject.
    float certainty=smoothstep(.00048,.003,moment.z)*(1.-smoothstep(.44,.59,moment.z));
    return lerp(anchor,measured,certainty*_P_follow);
}
