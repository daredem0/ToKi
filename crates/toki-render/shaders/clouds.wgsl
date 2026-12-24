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

// A short, branching discharge embedded in the bank. Sample both channels
// in world pixels so panning the camera or advancing a tick cannot redraw it.
fn cloud_fork(dx:f32,dy:f32,seed:f32)->f32{
    let x=dx*select(-1.,1.,fract(seed*0.5)>0.);
    let bend=9.*(cloud_noise(vec2f(x/11.,seed))-0.5)
        +4.*(cloud_noise(vec2f(x/3.,seed+7.))-0.5);
    let trunk=dy-bend-0.18*x;
    let branch=trunk+0.65*x;
    let secondary=(1.-smoothstep(0.2,1.3,abs(branch)))*(1.-smoothstep(0.,19.,x))*step(0.,x);
    return max(secondary,1.-smoothstep(0.3,1.7,abs(trunk)));
}

fn cloud_light(p:vec2f,y:f32,rim:f32,tone:f32)->vec3f{
    if scene.cloud_motion.w<=0. {return vec3f(0.);}
    let size=scene.sky.zw-scene.sky.xy;
    let dx=p.x-scene.cloud_motion.z;
    let radius=clamp(size.x*0.28,24.,140.);
    // A soft pool of light behind the folds. Keep the high, thick canopy dark.
    let dy=y-clamp(0.42+scene.clouds.x-0.54,0.12,0.74);
    let delta=vec2f(dx/radius,dy/0.61);
    let pool=1.-smoothstep(0.,1.,dot(delta,delta));
    let scattered=vec3f(0.42,0.62,1.)*(0.14+rim*0.58+0.36*tone);
    var channel=0.;
    if scene.clouds.w>0. && pool>0.3 {
        channel=cloud_fork(dx,dy*size.y,scene.clouds.w)*smoothstep(0.3,0.86,pool);
    }
    return scene.cloud_motion.w*pool*(scattered+vec3f(1.05,1.35,1.7)*channel);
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
    let lit=tint+cloud_light(p,y,rim,tone);
    let alpha=density*scene.options.w*min(1.,scene.clouds.x*5.);
    return mix(rgb,lit,alpha*(0.55+0.22*shade));
}
