@group(0) @binding(0) var sprite_texture:texture_2d<f32>;
@group(0) @binding(1) var art_sampler:sampler;
@group(0) @binding(2) var<uniform> mvp:mat4x4f;
struct Vertex {
    @builtin(position) clip:vec4f,
    @location(0) uv:vec2f,
    @location(1) tint:f32,
    @location(2) world:vec2f,
}
@vertex
fn vs_main(@location(0) p:vec2f,@location(1) uv:vec2f,@location(2) tint:f32)->Vertex{
    return Vertex(mvp*vec4f(p,0.,1.),uv,tint,p);
}
@fragment
fn fs_main(in:Vertex)->@location(0) vec4f{
    let base=textureSample(sprite_texture,art_sampler,in.uv);
    if in.tint>0.{return vec4f(0.,0.,0.,soft_shadow_alpha(in.uv,in.tint));}
    // Sparse foreground tiles should not shade their transparent pixels.
    if base.a==0. {discard;}
    let p=floor(in.world)+0.5;
    let surface=material(p,LAYER);
    if scene.counts.w==1u{
        let colors=array<vec3f,6>(vec3f(0.25),vec3f(1.),vec3f(1.,0.6,0.),vec3f(0.,0.4,1.),vec3f(0.5,0.8,0.7),vec3f(1.,0.,0.2));
        return vec4f(colors[surface],base.a);
    }
    if surface==1u {return base;}
    var light=scene.ambient.rgb*cloud_shadow(p);
    for(var i=0u;i<scene.counts.x;i++){
        let lamp=scene.lights[i];
        if lamp.params.z!=2. && lamp.params.z!=LAYER {continue;}
        let k=attenuation(p,lamp);
        light+=lamp.rgb_glow.rgb*(k+select(0.,k*k*k*1.6,surface==4u));
    }
    if scene.counts.w==2u{return vec4f(light,base.a);}
    if surface==2u{light=max(light,vec3f(1.25));}
    let shaded=base.rgb*light;
    let ramp=scene.ramps[surface];
    if scene.counts.z>0u && ramp.x>0u {
        // Four artist-selected levels based on the illuminated surface luminance.
        let brightness=clamp(dot(shaded,vec3f(0.2126,0.7152,0.0722)),0.,1.);
        let threshold=array<f32,4>(-0.375,0.125,0.375,-0.125);
        let index=(u32(i32(p.x))&1u)+2u*(u32(i32(p.y))&1u);
        let level=clamp(round(sqrt(brightness)*3.+threshold[index]*scene.options.x),0.,3.);
        let slot=min(ramp[u32(level)]-1u,scene.counts.z-1u);
        return vec4f(scene.palette[slot].rgb,base.a);
    }
    return vec4f(shaded,base.a);
}
