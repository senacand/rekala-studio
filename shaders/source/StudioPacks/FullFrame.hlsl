float4 Vert(uint index:SV_VertexID):SV_POSITION{
    return float4(index==1?3:-1,index==2?3:-1,0,1);
}
