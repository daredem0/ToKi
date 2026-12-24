// All art and colours arrive in linear space. Positions are logical world pixels.
struct Lamp {
    center_radius_kind: vec4f,
    rgb_glow: vec4f,
    extent_dir_angle: vec4f,
    params: vec4f,
}
struct Region {
    bounds: vec4f,
    params: vec4f,
}
struct Lights {
    inverse: mat4x4f,
    ambient: vec4f,
    counts: vec4u,
    options: vec4f,
    motion: vec4f,
    rain: vec4f,
    rain_motion: vec4f,
    fog: vec4f,
    fog_region: vec4f,
    fog_motion: vec4f,
    clouds: vec4f,
    cloud_motion: vec4f,
    sky: vec4f,
    lights: array<Lamp,64>,
    regions: array<Region,128>,
    palette: array<vec4f,256>,
    ramps: array<vec4u,6>,
}
@group(1) @binding(0) var<uniform> scene: Lights;

fn material(p:vec2f,layer:f32)->u32 {
    for(var i=scene.counts.y;i>0u;i--){
        let r=scene.regions[i-1u];
        if (r.params.y==layer || r.params.y==2.) && all(p>=r.bounds.xy) && all(p<r.bounds.zw) {
            return u32(r.params.x);
        }
    }
    return 0u;
}

fn unlit_sprite(p:vec2f)->bool{
    return scene.motion.w>0. && material(p,1.)==1u;
}

fn blocked(p:vec2f, delta:vec2f)->bool{
    let inv=1./select(delta,vec2f(0.00001),abs(delta)<vec2f(0.00001));
    for(var i=0u;i<scene.counts.y;i++){
        let r=scene.regions[i];
        if r.params.x!=5. {continue;}
        let a=(r.bounds.xy-p)*inv;
        let b=(r.bounds.zw-p)*inv;
        let lo=min(a,b);
        let hi=max(a,b);
        let enter=max(lo.x,lo.y);
        if enter>0. && enter<min(min(hi.x,hi.y),1.) {return true;}
    }
    return false;
}

fn attenuation(p:vec2f,l:Lamp)->f32{
    let v=p-l.center_radius_kind.xy;
    var radius=l.center_radius_kind.z;
    let kind=u32(l.center_radius_kind.w);
    let ext=l.extent_dir_angle.xy;
    // Most fragments lie outside a small point light or cone.
    if kind<=1u && any(abs(v)>=vec2f(radius)) {return 0.;}
    var d=length(v);
    var ray=-v;
    var strength=1.;
    switch kind{
        case 1u:{
            let c=dot(v,vec2f(cos(l.extent_dir_angle.z),sin(l.extent_dir_angle.z)))/max(d,0.001);
            strength=smoothstep(l.extent_dir_angle.w-0.05,l.extent_dir_angle.w+0.05,c);
        }
        case 2u:{ray=ext*clamp(dot(v,ext)/max(dot(ext,ext),0.001),0.,1.)-v;d=length(ray);}
        case 3u:{d=length(max(abs(v)-abs(ext),vec2f(0.)));}
        case 4u:{d=abs(d-radius);radius=max(abs(ext.x),0.1);}
        case 5u:{d=0.;ray=-radius*vec2f(cos(l.extent_dir_angle.z),sin(l.extent_dir_angle.z));}
        default:{}
    }
    if d>=radius || strength==0. {return 0.;}
    if l.params.y>0. && blocked(p,ray){return 0.;}
    let t=d/radius;
    let edge=1.-smoothstep(1.-l.params.x,1.,t);
    return strength*edge/(1.+l.params.w*t*t);
}
