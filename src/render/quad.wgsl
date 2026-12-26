// Artwork and camera outputs share one premultiplied compositor.
struct Placement {
    m: mat4x4f,
    color: vec4f,
    clip: vec4f,
    uv: vec4f,
    style: vec4f,
    extras: vec4f,
    extent: vec4f,
    channels: vec4f,
    paint:array<vec4f,12>,
}
@group(0) @binding(0) var<uniform> art:Placement;
@group(0) @binding(1) var picture:texture_2d<f32>;
@group(0) @binding(2) var linear_sampler:sampler;
struct Out {
    @builtin(position) position:vec4f,
    @location(0) uv:vec2f,
}
@vertex fn vs_main(@location(0) point:vec4f)->Out{
    var p:Out;
    let uv=point.zw;
    let clip=art.m*vec4f(point.x-0.5,0.5-point.y,0.,1.);
    p.position=vec4f(clip.xy,0.,clip.w);
    p.uv=uv;return p;
}
// Red holds ink. For a bitmap title, green holds its highlighted
// coverage and blue is the actual outline from the font. For shaped text
// green carries a coverage-weighted time for each letter, word or line.
fn glyph(p:vec2f,lod:f32)->vec3f{
    if any(p<vec2f(0.))||any(p>vec2f(1.)){return vec3f(0.);}
    let g=textureSampleLevel(picture,linear_sampler,p,lod);
    if art.paint[11].z>0.5{return g.rgb;}
    let play=art.paint[8];
    let along=clamp(g.g/max(0.000001,g.r),0.0001,0.9999);
    if play.x>=1.{return vec3f(g.r,along,0.);}
    let amount=select(smoothstep(0.,max(0.0001,play.y),play.x-along*(1.-play.y)),step(along,play.x),play.y<0.0001);
    return vec3f(g.r*amount,along,0.);
}
fn blurred_ink(p:vec2f,r:vec2f,lod:f32)->f32{
    let blur_lod=max(lod,log2(max(1.,r.y*f32(textureDimensions(picture).y)*1.62)));
    var sum=glyph(p,blur_lod).x*0.24;
    for(var j=0;j<8;j++){
        let a=f32(j)*0.78539816;
        sum+=glyph(p+r*vec2f(cos(a),sin(a)),blur_lod).x*0.095;
    }
    return saturate(sum);
}
fn over(b:vec4f,rgb:vec3f,a:f32)->vec4f{
    let v=saturate(a);return vec4f(rgb*v,v)+b*(1.-v);
}
fn text_color(uv:vec2f,footprint:vec2f)->vec4f{
    let t=art.paint[0];let dims=art.paint[9];let line=dims.zw;
    let pixel=max(footprint*dims.xy,vec2f(0.000001));
    let texels=pixel*vec2f(textureDimensions(picture));
    let lod=clamp(log2(max(texels.x,texels.y)),0.,12.);
    var p=(uv-0.5)*dims.xy+0.5;
    let outline=art.paint[1];let end=art.paint[2];let shade=art.paint[3];let glow=art.paint[4];
    let plate=art.paint[5];let accent=art.paint[6];let off=art.paint[7];let pad=art.paint[10];
    let opts=art.paint[11];
    var base=vec4f(0.);
    if t.z>0.{
        let half_size=vec2f(0.5)/line+pad.xy;
        let r=min(half_size.x,half_size.y)*pad.z;
        let q=abs(p-0.5)/line-half_size+vec2f(r);
        let sd=length(max(q,vec2f(0.)))+min(0.,max(q.x,q.y))-r;
        let aa=pixel/line;
        base=over(base,plate.rgb,t.z*saturate(0.5-sd/max(0.00001,max(aa.x,aa.y))));
    }
    let curve=clamp(2.*p.x-1.,-1.,1.);
    p.y-=art.paint[8].w*(curve*curve-0.24)*line.y;
    if t.y>0.{
        let at=p-off.xy*line;
        var a=0.;
        if off.z<0.001{a=glyph(at,lod).x;}else{a=blurred_ink(at,line*off.z,lod);}
        base=over(base,shade.rgb,a*t.y);
    }
    if glow.w>0.{
        let r=line*off.w;
        let a=blurred_ink(p,r,lod)*1.6+blurred_ink(p,r*0.32,lod)*0.94;
        base=over(base,glow.rgb,saturate(a)*glow.w);
    }
    let hit=glyph(p,lod);
    if t.x>0.{
        var rim=0.;
        if opts.w>0.5{
            rim=hit.z*t.x;
        }else{
            let radius=line*t.x*0.083;
            for(var j=0;j<16;j++){
                let angle=f32(j)*0.39269908;
                let ray=radius*vec2f(cos(angle),sin(angle));
                rim=max(rim,glyph(p+ray,lod).x);
                if (j&1)==0{rim=max(rim,glyph(p+ray*0.52,lod).x);}
            }
        }
        base=over(base,outline.rgb,rim*(1.-hit.x*(1.-art.paint[8].z)));
    }
    let u=saturate(dot(p-0.5,vec2f(cos(pad.w),sin(pad.w)))+0.5);
    var fill=mix(art.color.rgb,end.rgb,u*end.w);
    if accent.w>0.{
        var highlight=step(hit.y,accent.w);
        if opts.z>0.5{highlight=saturate(hit.y/max(0.00001,hit.x));}
        else if opts.x>0.5{highlight*=1.-step(hit.y,accent.w-opts.y);}
        fill=mix(fill,accent.rgb,highlight);
    }
    return over(base,fill,hit.x*art.paint[8].z)*art.color.a;
}
// Pixel coverage stays fixed in the cropped rectangle when the texture flips.
// Radius and feather use the shorter *cropped* half-size, in canvas units.
// A feather grows inward, so even a full feather has a transparent boundary.
fn crop_coverage(uv:vec2f,pixel:vec2f)->f32{
    let edge=saturate(0.5+min(uv-art.clip.xy,art.clip.zw-uv)/pixel);
    let size=max(vec2f(0.000001),art.extent.xy);
    let half_extent=0.5*(art.clip.zw-art.clip.xy)*size;
    let short=max(0.,min(half_extent.x,half_extent.y));
    let delta=uv-0.5*(art.clip.zw+art.clip.xy);
    let corner=1.+step(0.,delta.x)+2.*step(0.,delta.y);
    let plate=art.style.x>2.5&&art.paint[0].z>0.;
    let radius=select(short*art.style.y,0.,plate)*select(1.,0.28,corner==art.channels.w);
    let q=abs(delta)*size-half_extent+vec2f(radius);
    let inner=radius-min(max(q.x,q.y),0.)-length(max(q,vec2f(0.)));
    let aa=max(0.0000001,fwidth(inner));
    let fade=select(saturate(0.5+inner/aa),smoothstep(-0.5*aa,0.5*aa+art.style.w*short,inner),art.style.w>0.);
    return min(edge.x*edge.y,select(1.,fade,art.style.y>0.||art.style.w>0.));
}
fn image_at(uv:vec2f,lod:f32)->vec4f{
    let c=textureSampleLevel(picture,linear_sampler,uv,lod);
    if art.style.x>1.5{return vec4f(c.rgb/max(c.a,0.00001),c.a);}
    return c;
}
fn channel_value(c:vec4f,channel:i32)->f32{
    if channel==6{return dot(c.rgb,vec3f(0.2126,0.7152,0.0722));}
    return c[clamp(channel-2,0,3)];
}
fn scanline(y:f32)->f32{
    let xy=vec2f(floor(y*205.),floor(art.channels.z*24.)*1.15);
    var q=fract(xy.xyx*vec3f(0.1356,0.1478,0.1083));
    q+=vec3f(dot(q,q.yzx+vec3f(33.33)));
    return fract((q.x+q.y)*q.z)-0.5;
}
@fragment fn fs_main(p:Out)->@location(0) vec4f{
    let footprint=max(vec2f(0.0000001),fwidth(p.uv));
    let coverage=crop_coverage(p.uv,footprint);
    var st=p.uv*art.uv.zw+art.uv.xy;
    let size=max(art.extent.xy,vec2f(0.000001));
    let pos=st*2.-1.;
    let radius=length(pos);
    let aa=max(0.000001,fwidth(radius));
    if coverage<=0.||any(st<vec2f(0.))||any(st>vec2f(1.)){return vec4f(0.);}
    if art.extent.z!=0.{
        let row=scanline(1.-2.*p.position.y/art.extent.w);
        st.x+=row*art.extent.z/(540.*size.x);
    }
    let pixel=footprint*abs(art.uv.zw);
    if art.style.x>2.5{return text_color(st,pixel)*coverage;}
    var weights=vec3f(1.);
    var rgb=art.color.rgb;
    if art.style.x>0.5&&art.style.x<1.5{
        var shape=saturate((1.-radius)/aa+0.5);
        if art.extras.w>0.5{
            let width=2.*art.extras.z*length((pos/max(0.000001,radius))/size);
            shape*=select(0.,saturate((radius-1.+width)/aa+0.5),art.extras.z>0.);
        }
        weights=vec3f(shape);
    }else{
        let texels=vec2f(textureDimensions(picture));
        let footprint_px=pixel*texels;
        let lod=select(clamp(log2(max(0.000001,max(footprint_px.x,footprint_px.y))),0.,12.),0.,art.style.x>1.5);
        let c=image_at(st,lod);
        let channel=i32(round(art.extras.x));
        let invert=art.extras.y>0.5;
        if channel<2{
            rgb*=select(c.rgb,1.-c.rgb,invert);
            if channel==0{weights=vec3f(c.a);}
        }else{
            weights=vec3f(channel_value(c,channel));
            if any(art.channels.xy!=vec2f(0.)){
                let offset=art.channels.xy*vec2f(texels.x/texels.y,1.)/(540.*size);
                weights.r=channel_value(image_at(st+offset,lod),channel);
                weights.b=channel_value(image_at(st-offset,lod),channel);
            }
            if invert{weights=1.-weights;}
        }
    }
    weights=saturate(weights)*coverage*art.color.a;
    return vec4f(rgb*weights,max(weights.r,max(weights.g,weights.b)));
}
