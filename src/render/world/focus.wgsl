// Defocus the premultiplied camera image. Compositing other layers or
// sampling a camera feed happens only after this pass.
@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var view_z: texture_2d<f32>;
@group(0) @binding(2) var bilinear: sampler;
@group(0) @binding(3) var<uniform> focus:vec4f;

@vertex fn vs_main(@builtin(vertex_index) i: u32)->@builtin(position) vec4f{
    return vec4f(f32(i&1u)*4.-1., f32(i>>1u)*4.-1., 0., 1.);
}
fn blur_at(p:vec2f,size:vec2f)->f32{
    let ij=vec2i(clamp(p*size,vec2f(0.),size-1.));
    let z=max(0.00001,textureLoad(view_z,ij,0).r);
    let gap=z-focus.y;
    return sign(gap)*saturate((abs(gap)-focus.z)/z)*focus.x;
}
@fragment fn fs_main(@builtin(position) pos:vec4f)->@location(0) vec4f{
    let size=vec2f(textureDimensions(source));
    let uv=pos.xy/size;
    let src=textureLoad(source,vec2i(pos.xy),0);
    let here=blur_at(uv,size);
    let radius=abs(here);
    let scale=size.y/1080.;
    if radius*scale<0.35{return src;}
    var sum=src;
    var weight=1.;
    for(var j=1;j<=48;j++){
        let r=sqrt((f32(j)-0.5)/48.)*radius;
        let theta=2.39996323*f32(j);
        let p=uv+(r*scale)*vec2f(cos(theta),sin(theta))/size;
        let other=blur_at(p,size);
        var w=1.-smoothstep(abs(other),abs(other)+1.,r);
        // A blurred foreground can cover a distant subject. A sharp
        // foreground keeps the distant background out of its silhouette.
        if here<0.&&other>here{w=1.;}
        if here>0.&&other<0.{w*=0.18;}
        let value=textureSampleLevel(source,bilinear,p,0.);
        w*=1.+0.32*max(0.,dot(value.rgb,vec3f(0.2126,0.7152,0.0722))-0.55);
        sum+=value*w;
        weight+=w;
    }
    return sum/weight;
}
