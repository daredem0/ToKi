// Three drifting silhouettes inspired by Difficile's Watchtower (ff5f6e6).
// The same field shades ground and sprites and gives the sky its lit folds.
fn cloud_knot(cell:vec2i)->f32{
    var n=u32(cell.x&127)*0x9e3779b9u ^ u32(cell.y)*0x85ebca6bu;
    n=(n^(n>>16u))*0x7feb352du;
    return f32(n>>16u)/65535.;
}

fn cloud_noise(p:vec2f)->f32{
    let cell=vec2i(floor(p));
    let f=smoothstep(vec2f(0.),vec2f(1.),fract(p));
    return mix(mix(cloud_knot(cell),cloud_knot(cell+vec2i(1,0)),f.x),
               mix(cloud_knot(cell+vec2i(0,1)),cloud_knot(cell+vec2i(1,1)),f.x),f.y);
}

fn canopy(p:vec2f)->f32{
    let x=p.x+scene.cloud_motion.y;
    let travel=scene.cloud_motion.x;
    let swell=cloud_noise(vec2f((x-0.8*travel)/80.,p.y/52.));
    let fold=cloud_noise(vec2f((x-0.9*travel+24.*swell)/32.,p.y/23.+13.));
    let fray=cloud_noise(vec2f((x-travel)/10.,p.y/9.+47.));
    return 0.56*swell+0.34*fold+0.10*fray;
}

fn cloud_shadow(p:vec2f)->f32{
    if scene.clouds.x<=0. {return 1.;}
    let width=0.035+0.25*scene.clouds.z;
    let centre=0.94-0.88*scene.clouds.x;
    let opacity=smoothstep(centre-width,centre+width,canopy(p));
    return 1.-opacity*min(0.65,scene.clouds.y)*scene.options.w*min(1.,scene.clouds.x*5.);
}

// Adapt the three overhanging ridges and terraced shading from Watchtower.
// Each texture repeats on whole cells when the travel accumulator wraps.
fn contour(x:f32, row:f32)->f32{
    let swell=cloud_noise(vec2f(x/40.,row));
    let fold=cloud_noise(vec2f((x+18.*swell)/20.,row+31.));
    let fray=cloud_noise(vec2f(x/5.,row+53.));
    return 0.56*swell+0.34*fold+0.10*fray-0.5;
}

fn sky_bank(rgb:vec3f,p:vec2f)->vec3f{
    let sky=scene.sky;
    if any(p<sky.xy) || any(p>=sky.zw){return rgb;}
    let y=(p.y-sky.y)/(sky.w-sky.y);
    let x=p.x+scene.cloud_motion.y;
    let travel=scene.cloud_motion.x;
    let curl=(canopy(p)-0.5)*0.13;
    let cover=scene.clouds.x-0.54;
    let far=0.70+cover+0.7*contour(x-0.80*travel+53.,15.);
    let fold=0.49+cover+0.81*contour(x-0.90*travel-27.,42.);
    let underside=0.27+cover+0.80*contour(x-travel+119.,77.);
    let layers=vec3f(far-curl,fold+curl,underside+curl)-y;
    let bank=smoothstep(vec3f(-0.02),vec3f(0.06,0.04,0.03),layers);
    let density=max(bank.x,max(bank.y,bank.z));
    let shade=mix(mix(1.,0.46,bank.y),0.17,bank.z);
    let tone=floor((shade+curl)*8.)/8.;
    let rim=1.-smoothstep(0.01,0.16,min(abs(layers.y),abs(layers.z)));
    let tint=scene.ambient.rgb*mix(vec3f(0.005,0.008,0.021),vec3f(0.031,0.052,0.088),tone);
    let flash=scene.cloud_motion.w*(1.-smoothstep(0.,148.,abs(p.x-scene.cloud_motion.z)));
    let lit=tint+vec3f(0.42,0.62,1.)*flash*(0.1+rim*0.52+0.24*tone);
    let alpha=density*scene.options.w*min(1.,scene.clouds.x*5.);
    return mix(rgb,lit,alpha*(0.55+0.22*shade));
}
