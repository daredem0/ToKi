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

// Keep a drop's position, brightness and density cutoff independent. Wrap
// the row index so the pattern stays in motion when the tick clock wraps.
fn rain_seed(column: i32, row: i32, layer: u32) -> u32 {
    var n = u32(column) * 0x9e3779b9u + (u32(row) & 127u) * 0x85ebca6bu + layer;
    n = (n ^ (n >> 16u)) * 0x7feb352du;
    n = (n ^ (n >> 15u)) * 0x846ca68bu;
    return n ^ (n >> 16u);
}

fn rain_layer(
    p: vec2f, t: f32, fall: f32, slant: f32, width: f32, length_px: f32, layer: u32
) -> f32 {
    // Sample in the falling frame so the same drop keeps its shape across ticks.
    // Only the legacy weather path shears the grid. A changing shear would
    // change the seed of every drop as soon as the wind changed direction.
    let independent = scene.rain.w > 0.;
    let across = select(p.x + p.y * slant, p.x, independent);
    let column = floor(across / width);
    let along = p.y - t * fall + column * 13.;
    let row = floor(along / 32.);
    let key = select(i32(column), i32(column) & 4095, independent);
    let seed = rain_seed(key, i32(row), layer);
    let chance = f32(seed & 255u) / 256.;
    let margin = select(0., 1., independent);
    let x = margin + f32((seed >> 8u) & 255u) / 256. * (width - 1. - 2.*margin);
    let y = f32((seed >> 16u) & 255u) / 256. * (32. - length_px);
    let dy = along - row * 32. - y;
    let tilt = select(0., clamp(slant * (floor(dy) - (length_px-1.)*0.5), -1., 1.), independent);
    let local = vec2f(across - column * width - x - tilt, dy);
    let density = select(scene.options.z, scene.rain.w, independent);
    if chance >= density * 0.72 || any(local < vec2f(0.)) || any(local >= vec2f(1., length_px)) {
        return 0.;
    }
    let brightness = 0.65 + 0.35 * f32(seed >> 24u) / 255.;
    return brightness * (0.4 + 0.6 * (floor(local.y) + 1.) / length_px);
}

fn weather(rgb:vec3f,p:vec2f,t:f32)->vec3f{
    let kind=scene.options.y;
    if kind==0. {return rgb;}
    let fog=0.07+0.06*sin(p.y*0.06+t*0.015+sin(p.x*0.018+t*0.007));
    var c=mix(rgb,vec3f(0.33,0.42,0.58),fog*scene.options.w);
    if kind != 2. && scene.options.z > 0. {
        // A slow breeze moves the whole shower. Near drops are brighter and faster.
        let wind = 5. * sin(t * (6.2831853 / 512.));
        let sample_pos = p + vec2f(wind, 0.);
        let far = rain_layer(sample_pos, t, 1., 0.125, 20., 1., 1u);
        let mid = rain_layer(sample_pos, t, 1.5, 0.1875, 14., 2., 2u);
        let near = rain_layer(sample_pos, t, 2., 0.25, 20., 3., 3u);
        let rain = min(1., far * 0.35 + mid * 0.75 + near);
        c += vec3f(0.16, 0.25, 0.38) * rain * scene.options.w;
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
    if scene.clouds.x>0. && surface!=2u && !unlit_sprite(p) {c=sky_bank(c,p);}
    c=weather(c,p,time);
    if (scene.fog.w>0. || scene.rain.w>0.) && !unlit_sprite(p) {
        if scene.fog.w>0. { c=ground_fog(c,p,time); }
        if scene.rain.w>0. { c=wind_rain(c,p,time); }
    }
    return vec4f(quantize(c,p),1.);
}
