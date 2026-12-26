// data is packed as 12 floats (position, normal, UV and RGBA)
struct ModelVertex {
   a:vec4f, b:vec4f, color:vec4f,
}
struct Skinned {
    base: ModelVertex, joints:vec4u, weights:vec4f, span:vec4u,
}
struct Offset {
    position:vec3f, index:u32, normal:vec3f, pad:u32,
}
@group(0) @binding(0) var<storage,read> model: array<Skinned>;
@group(0) @binding(1) var<storage,read> offsets: array<Offset>;
@group(0) @binding(2) var<storage,read> palette: array<vec4f>;
@group(0) @binding(3) var<storage,read_write> result: array<ModelVertex>;
fn matrix(i:u32)->mat4x4f{
    let b=i*4u+1u;
    return mat4x4f(palette[b],palette[b+1u],palette[b+2u],palette[b+3u]);
}
@compute @workgroup_size(128)
fn main(@builtin(global_invocation_id) id:vec3u){
    let i=id.x;
    if i>=arrayLength(&model){return;}
    let v=model[i];
    var pos=v.base.a.xyz;
    var normal=vec3f(v.base.a.w,v.base.b.xy);
    let first=u32(palette[0].x);
    for(var j=0u;j<v.span.y;j++){
        let d=offsets[v.span.x+j];let w=palette[first+d.index].x;
        pos+=d.position*w;
        normal+=d.normal*w;
    }
    let m=matrix(v.joints.x)*v.weights.x+matrix(v.joints.y)*v.weights.y
            +matrix(v.joints.z)*v.weights.z+matrix(v.joints.w)*v.weights.w;
    let out_p=(m*vec4f(pos,1.)).xyz;
    let out_n=(m*vec4f(normal,0.)).xyz;
    result[i]=ModelVertex(vec4f(out_p,out_n.x),vec4f(out_n.yz,v.base.b.zw),v.base.color);
}
