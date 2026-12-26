// Limited-range Rec.709 NV12. Each invocation owns an aligned 4x2 tile.
@group(0) @binding(0) var src: texture_2d<f32>;
@group(0) @binding(1) var<storage,read_write> output:array<u32>;
fn rgb(x:u32,y:u32)->vec3f {
    let q=textureLoad(src,vec2u(min(x,textureDimensions(src).x-1u),y),0);
    return clamp(q.rgb,vec3f(0.),vec3f(1.));
}
fn word(v:vec4f)->u32 {
    let b=vec4u(round(clamp(v,vec4f(0.),vec4f(255.))));
    return b.x|(b.y<<8u)|(b.z<<16u)|(b.w<<24u);
}
fn y(c:vec3f)->f32 {return dot(c,vec3f(0.2126,0.7152,0.0722));}
fn uv(c:vec3f)->vec2f{return 128.+224.*(c.br-y(c))/vec2f(1.8556,1.5748);}
@compute @workgroup_size(8,8)
fn main(@builtin(global_invocation_id) id:vec3u){
    let sz=textureDimensions(src);
    let x=id.x*4u;
    let t=id.y*2u;
    if(x>=sz.x||t>=sz.y){return;}
    let a=rgb(x,t);let b=rgb(x+1u,t);let c=rgb(x+2u,t);let d=rgb(x+3u,t);
    let e=rgb(x,t+1u);let f=rgb(x+1u,t+1u);let g=rgb(x+2u,t+1u);let h=rgb(x+3u,t+1u);
    let stride=(sz.x+3u)/4u;
    output[t*stride+id.x]=word(16.+219.*vec4f(y(a),y(b),y(c),y(d)));
    output[(t+1u)*stride+id.x]=word(16.+219.*vec4f(y(e),y(f),y(g),y(h)));
    output[(sz.y+id.y)*stride+id.x]=word(vec4f(uv(0.25*(a+b+e+f)),uv(0.25*(c+d+g+h))));
}
