// Rain follows integrated travel. Only the short tail responds to current speed.
fn wind_rain(rgb:vec3f,p:vec2f,t:f32)->vec3f {
    let wind=scene.rain_motion;
    let far=rain_layer(p-vec2f(wind.x,0.),t,1.,wind.w*0.55,20.,1.,1u);
    let mid=rain_layer(p-vec2f(wind.y,0.),t,1.5,wind.w*0.8/1.5,14.,2.,2u);
    let near=rain_layer(p-vec2f(wind.z,0.),t,2.,wind.w*0.5,20.,3.,3u);
    return rgb + scene.rain.rgb * min(1.,far*0.35+mid*0.75+near) * scene.options.w;
}

// Smooth, tileable value noise anchored to the map. The two bands drift
// independently and can still breathe when wind is switched off.
fn vapour(point:vec2f) -> f32 {
    let cell=vec2i(floor(point));
    let f=fract(point);
    let weight=f*f*(3.-2.*f);
    let a=rain_seed(cell.x&127,cell.y,13u);
    let b=rain_seed((cell.x+1)&127,cell.y,13u);
    let c=rain_seed(cell.x&127,cell.y+1,13u);
    let d=rain_seed((cell.x+1)&127,cell.y+1,13u);
    let values=vec4f(vec4u(a,b,c,d)>>vec4u(16u))/65535.;
    let rows=mix(values.xz,values.yw,vec2f(weight.x));
    return mix(rows.x,rows.y,weight.y);
}

fn ground_fog(rgb:vec3f,p:vec2f,t:f32)->vec3f {
    let band=scene.fog_region;
    let h=(p.y-band.x)/band.y;
    if h<0. || h>=1. {return rgb;}
    let edge=smoothstep(0.,max(0.00001,band.z*0.5),min(h,1.-h));
    let drift=scene.fog_motion;
    let phase=t*(6.2831853/65536.);
    let broad=vapour((p-vec2f(drift.x,6.*sin(phase*33.)))/vec2f(76.,28.));
    let low=vapour((p-vec2f(drift.y,3.*cos(phase*53.)))/vec2f(39.,8.));
    let ribbon=1.-smoothstep(0.04,0.29,abs(h-0.74+0.16*(broad-0.5)));
    let haze=0.46+(broad-0.5)*drift.z*0.86;
    let wisps=band.w*ribbon*(0.65+(low-0.5)*drift.z);
    let opacity=clamp((haze+wisps)*edge*scene.fog.w*scene.options.w,0.,1.);
    // Scattered light fades with the sky. A discharge briefly lights the mist.
    let flash=scene.cloud_motion.w*scene.options.w;
    let light=min(vec3f(1.),scene.ambient.rgb+vec3f(0.21,0.35,0.58)*flash);
    return mix(rgb,scene.fog.rgb*light,opacity);
}
