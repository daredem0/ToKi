@group(0) @binding(0) var world:texture_2d<f32>;

@vertex
fn vs_main(@builtin(vertex_index) n:u32)->@builtin(position) vec4f{
    return vec4f(f32(n&1u)*4.-1.,f32(n&2u)*2.-1.,0.,1.);
}

fn quantize(rgb:vec3f,p:vec2f)->vec3f{
    if scene.counts.z==0u {return rgb;}
    var best=vec3f(0.);
    var error=1e6;
    let bayer=array<f32,16>(0.,8.,2.,10.,12.,4.,14.,6.,3.,11.,1.,9.,15.,7.,13.,5.);
    let index=(u32(i32(p.x))&3u)+4u*(u32(i32(p.y))&3u);
    let sample_rgb=rgb+vec3f((bayer[index]-7.5)*0.012*scene.options.x);
    for(var i=0u;i<scene.counts.z;i++){
        let c=scene.palette[i].rgb;
        let delta=c-sample_rgb;
        let d=dot(delta,delta);
        if d<error {best=c;error=d;}
    }
    return best;
}

fn weather(rgb:vec3f,p:vec2f,t:f32)->vec3f{
    let kind=scene.options.y;
    if kind==0. {return rgb;}
    let fog=0.07+0.06*sin(p.y*0.06+t*0.015+sin(p.x*0.018+t*0.007));
    var c=mix(rgb,vec3f(0.33,0.42,0.58),fog*scene.options.w);
    if kind!=2. {
        let q=p+vec2f(t*0.5,-t*3.);
        let x=floor(q.x+q.y*0.19);
        let seed=fract(sin(x*25.39)*831.1);
        let y=fract((q.y+seed*79.)/64.);
        if seed<scene.options.z*0.24 && y<0.09 {c+=vec3f(0.16,0.25,0.38)*scene.options.w;}
    }
    return c;
}

@fragment
fn fs_main(@builtin(position) pixel:vec4f)->@location(0) vec4f{
    let size=vec2f(textureDimensions(world));
    let delta=round(scene.motion.xy);
    let uv=clamp(pixel.xy+delta,vec2f(0.),size-1.);
    let ndc=uv/size*vec2f(2.,-2.)+vec2f(-1.,1.);
    let p=floor((scene.inverse*vec4f(ndc,0.,1.)).xy)+0.5;
    var c=textureLoad(world,vec2i(uv),0).rgb;
    if scene.counts.w!=0u{return vec4f(c,1.);}
    let surface=material(p,0.);
    if surface==1u{return vec4f(quantize(c,p),1.);}
    let time=scene.ambient.w;
    if scene.motion.z>0. && surface==3u {
        let offset=vec2f(sin(p.y*0.36+time*0.09)*2.,-abs(sin(p.x*0.06+time*0.04))*12.-5.);
        let reflection=textureLoad(world,vec2i(clamp(uv+offset,vec2f(0.),size-1.)),0).rgb;
        c=mix(c,reflection*vec3f(0.68,0.85,1.),0.32);
    }
    for(var i=0u;i<scene.counts.x;i++){
        let l=scene.lights[i];
        if l.rgb_glow.w>0. {c+=l.rgb_glow.rgb*l.rgb_glow.w*attenuation(p,l);}
    }
    c=weather(c,p,time);
    return vec4f(quantize(c,p),1.);
}
