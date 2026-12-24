@group(0) @binding(0) var<uniform> camera:mat4x4f;
struct Fleck {
    @builtin(position) clip:vec4f,
    @location(0) world:vec2f,
    @location(1) @interpolate(flat) origin:vec2f,
    @location(2) @interpolate(flat) head:vec2f,
    @location(3) @interpolate(flat) color:vec4f,
    @location(4) @interpolate(flat) shape:u32,
}
@vertex
fn vs_main(@builtin(vertex_index) n:u32, @location(0) origin:vec2f,
    @location(1) head:vec2f,@location(2) color:vec4f,@location(3) shape:u32)->Fleck {
    let corners=array<vec2f,6>(vec2f(0,0),vec2f(1,0),vec2f(1,1),vec2f(0,0),vec2f(1,1),vec2f(0,1));
    let radius=select(vec2f(0.),select(vec2f(2.,1.),vec2f(3.,1.),shape==7u),shape>0u);
    // Clip the whole trail or reflection when its source leaves the camera.
    let source=camera*vec4f(head+0.5,0.,1.);
    let p=select(origin-radius+corners[n]*(radius*2.+1.),head,any(abs(source.xy)>source.ww));
    return Fleck(camera*vec4f(p,0.,1.),p,origin,head,color,shape);
}

// Pixel masks for three cinder turns and three leaf poses, from face to edge.
fn mask(shape:u32,xy:vec2i)->f32 {
    let bit=1u<<u32(xy.x+2);
    let row=u32(xy.y+1);
    var rows=vec3u(0,4,0);
    switch shape {
        case 1u:{rows=vec3u(0,6,0);}
        case 2u:{rows=vec3u(4,4,0);}
        case 3u:{rows=vec3u(8,4,2);}
        case 4u:{rows=vec3u(12,30,3);}
        case 5u:{rows=vec3u(2,12,16);}
        case 6u:{rows=vec3u(6,14,24);}
        default:{}
    }
    if (rows[row]&bit)==0u {return 0.;}
    if shape<4u {return 1.;}
    if shape==5u {return 0.54;}
    return select(0.65,1.18,xy.y<0 || (xy.y==0 && xy.x<=0));
}

@fragment
fn fs_main(in:Fleck)->@location(0) vec4f {
    let delta=floor(in.world)-in.origin;
    var level=1.;
    if in.shape!=7u {
        level=mask(in.shape,vec2i(delta));
        if level==0. {discard;}
    }
    let p=floor(in.world)+0.5;
    let surface=material(p,0.);
    if surface==1u || unlit_sprite(p) {discard;}
    let source=in.head+0.5;
    if any(p!=source) && (material(source,0.)==1u || unlit_sprite(source)) {discard;}
    if in.shape==7u {
        if surface!=3u && surface!=4u {discard;}
        let glow=1.-smoothstep(0.,1.,length(delta/vec2f(3.5,1.7)));
        return vec4f(in.color.rgb,in.color.a*glow);
    }
    return vec4f(in.color.rgb*level,in.color.a);
}
