// Sky, slopes, water and koi share one clock and one coordinate system.
struct VertexOutput {
    @location(2) uv: vec2f,
    @location(4) ink: vec4f,
}
struct Sky {
    zenith: vec4f, horizon: vec4f, glow: vec4f,
    sun: vec4f, moon: vec4f, atmosphere: vec4f,
}
@group(2) @binding(0) var<uniform> sky: Sky;
@group(2) @binding(1) var<uniform> surface: vec4f;
@group(2) @binding(2) var tile: texture_2d<f32>;
@group(2) @binding(3) var linear_sampler: sampler;
// Sun direction, morning and evening weights, lantern intensity.
@group(2) @binding(4) var<uniform> light: vec4f;
@group(2) @binding(5) var leaves: texture_2d<f32>;
@group(2) @binding(6) var brush_sampler: sampler;
// Bridge and lantern bases, followed by the water contact point, radius and strength.
@group(2) @binding(7) var<uniform> banks: vec4f;
@group(2) @binding(8) var<uniform> ripple: vec4f;

fn noise(p: vec2f) -> vec2f {
    return textureSample(tile,linear_sampler,p).rg;
}

fn ambient() -> vec3f {
    let tone = vec3f(1.) + light.y*vec3f(0.18,-0.14,-0.23) + light.z*vec3f(0.32,-0.29,-0.5);
    return mix(vec3f(0.048,0.105,0.225), tone, sky.sun.w);
}

fn air(uv: vec2f) -> vec3f {
    let t = sky.moon.w;
    let height = smoothstep(0.,0.95,uv.y);
    let clouds = noise(uv*vec2f(1.7,1.65)+vec2f(t*0.0018,0.));
    let wisps = noise(uv*vec2f(3.,4.3)+vec2f(t*0.002,clouds.r*0.09));
    var col = mix(sky.zenith.rgb,sky.horizon.rgb,height*0.72+uv.y*0.28);
    let cover = smoothstep(0.51,0.78,0.64*clouds.r+0.36*wisps.r);
    let vapor = mix(sky.glow.rgb,vec3f(1.),sky.sun.w*0.63);
    col = mix(col,vapor,cover*(0.065+0.8*sky.sun.w)*smoothstep(0.,0.27,uv.y));
    let sun = length((uv-sky.sun.xy)*vec2f(surface.y,1.));
    let moon = length((uv-sky.moon.xy)*vec2f(surface.y,1.));
    col += sky.glow.rgb*smoothstep(-0.14,0.18,sky.sun.z)*(0.22/(1.+sun*sun*16.)+0.76/(1.+sun*sun*375.));
    col += vec3f(0.12,0.19,0.3)*smoothstep(-0.14,0.18,sky.moon.z)/(1.+moon*moon*211.);
    let cell = uv*vec2f(151.,151./surface.y);
    let star = noise((floor(cell)+0.5)/256.).g;
    col += smoothstep(0.85,1.,star)*(1.-smoothstep(0.,0.118,length(fract(cell)-0.5))) * (1.-height)*(1.-sky.sun.w);
    return col;
}

// Radial folds widen towards the foothills. The snow line follows each gully.
fn fuji(uv: vec2f) -> vec4f {
    let x = uv.x*2.-1.;
    let y = uv.y;
    let detail = noise(uv*vec2f(1.1,1.4));
    let run = x/(y+0.11)+0.09*(detail.r-0.5);
    let folds = noise(vec2f(run*1.24,y*0.37));
    let rock = noise(vec2f(run*4.2,y*1.51));
    let edge = max(0.02,1.32*abs(x)-0.39*x*x-0.027)+0.039*(detail.r-0.5)+0.009*(rock.r-0.5);
    let snow = 0.20+0.58*(folds.r-0.35)+0.24*(rock.r-0.5)+0.07*(detail.g-0.5);
    let shade = clamp(0.5+0.54*light.x*run+1.5*(folds.r-0.5)+0.64*(rock.r-0.5),0.,1.);
    let stone = mix(vec3f(0.035,0.088,0.19),vec3f(0.24,0.34,0.46),shade);
    let ice = mix(vec3f(0.34,0.53,0.72),vec3f(1.,0.98,0.93),shade);
    var col = mix(stone,ice,smoothstep(-0.016,0.023,snow-y))*ambient();
    let mist = smoothstep(0.24,1.,y+0.13*detail.r);
    col = mix(col,sky.horizon.rgb,0.075+0.79*mist);
    return vec4f(col,smoothstep(edge-0.003,edge+0.003,y));
}

fn water(uv: vec2f) -> vec3f {
    let t = sky.moon.w;
    let s = surface.y;
    let p = vec2f((uv.x-0.5)*1920.,-150.-220.*uv.y);
    let grain = noise(p*vec2f(0.0019,0.024)+vec2f(0.021,-0.014)*t);
    let swell = noise(p*vec2f(0.0011,0.009)-vec2f(t*0.012,0.));
    let delta = (p-ripple.xy)*vec2f(1.,2.7);
    let ring = length(delta)-ripple.z;
    let crest = (1.-smoothstep(0.,3.,abs(ring)))+0.6*(1.-smoothstep(0.,2.,abs(ring+9.)));
    let wave = crest*ripple.w;
    let rough = grain.r+swell.r-1.+wave*0.32;
    let q = p+vec2f(rough*22.,(grain.r-0.5)*36.+(swell.r-0.5)*17.+wave*12.)*(0.65+uv.y);
    let bank = smoothstep(0.,0.23,uv.y+rough*0.26);
    var col = mix(vec3f(0.016,0.086,0.067),vec3f(0.055,0.32,0.31),bank);
    col = mix(col,vec3f(0.011,0.12,0.128),uv.y);
    col *= ambient()*(1.+rough*0.62);
    col += sky.horizon.rgb*bank*(0.12+0.25*rough)*(1.-uv.y);
    // Ripples break up the reflected arch, stone supports and dark tree line.
    let bridge = (q-banks.xy)/s;
    let arc = 44.-0.0024*bridge.x*bridge.x+bridge.y;
    if abs(bridge.x)<121. && bridge.y<0. {
        let rail = max(1.-smoothstep(6.,10.,abs(arc)),1.-smoothstep(1.,4.,abs(arc+32.)));
        col = mix(col,vec3f(0.42,0.084,0.024)*ambient(),0.42*rail);
    }
    let side = smoothstep(98.,157.,abs(bridge.x));
    let shore = (1.-smoothstep(0.,69.,abs(bridge.y)))*side;
    let island = 1.-smoothstep(30.,153.,abs((q.x-surface.w)/s));
    col *= 1.-0.52*max(shore,island*(1.-uv.y));
    let post = (q-banks.zw)/s;
    let lantern = (1.-smoothstep(0.,22.,abs(post.x)))*(1.-smoothstep(15.,98.,abs(post.y+51.)));
    let windows = (1.-smoothstep(0.,75.,abs((q.x-surface.w)/s)))*bank;
    col += vec3f(1.,0.52,0.13)*light.w*(0.73*lantern+0.12*windows)*smoothstep(0.28,0.78,grain.r);
    let orb = mix(sky.moon.xy,sky.sun.xy,sky.sun.w);
    let distance = abs(q.x-(orb.x-0.5)*1920.);
    let sheen = 1.-smoothstep(0.,59.+uv.y*74.,distance);
    let tint = mix(vec3f(0.28,0.55,0.84),sky.glow.rgb,sky.sun.w);
    col += tint*sheen*(0.06+0.68*smoothstep(0.57,0.78,grain.r))*bank;
    col += (wave*0.48+smoothstep(0.42,0.66,rough)*0.47)*mix(vec3f(0.24,0.43,0.54),vec3f(0.78,1.,0.92),sky.sun.w);
    return col;
}

fn ellipse(p:vec2f,r:vec2f)->f32{
    return 1.-smoothstep(0.93,1.04,length(p/r));
}

// In the fish's frame the head is at +X. The travelling lateral wave grows
// towards the forked tail while the pectoral fins pivot beside the gills.
fn carp(uv:vec2f) -> vec4f {
    let axis = surface.yz;
    let point = (uv-0.5)*vec2f(2.,-2.);
    let x = dot(point,axis);
    let t = sky.moon.w*4.2+surface.x*3.;
    let bend = max(0.,0.44-x);
    let y = dot(point,vec2f(-axis.y,axis.x))-0.14*bend*bend*sin(t+4.6*x);
    let p = vec2f(x,y);
    let w = 0.245*(1.+0.56*x);
    let body = ellipse(p-vec2f(0.13,0.),vec2f(0.64,w));
    let tail = clamp((-x-0.28)*1.64,0.,1.);
    let fan = (1.-smoothstep(0.,0.024,abs(y)-0.045-0.22*tail*tail))*smoothstep(0.,0.085,tail)
        *(1.-smoothstep(0.74,0.8,tail-abs(y)*0.82));
    let fin = ellipse(vec2f((x-0.28)+0.5*abs(y),abs(y)-0.27),vec2f(0.138,0.126+0.024*sin(t)));
    let spot = noise(p*vec2f(0.27,0.31)+surface.x*0.19).r;
    var ink = vec3f(0.99,0.90,0.76);
    if surface.x<6.5 {
        ink = mix(vec3f(0.84,0.18,0.009),vec3f(1.,0.78,0.12),spot);
    }else if surface.x<7.5{
        ink=mix(ink,vec3f(0.94,0.062,0.012),ellipse(p-vec2f(0.49,0.),vec2f(0.15,0.14)));
    }else{
        ink=mix(ink,vec3f(0.98,0.15,0.021),smoothstep(0.45,0.51,spot));
        ink=mix(ink,vec3f(0.024,0.039,0.05),smoothstep(0.59,0.65,spot));
    }
    let scales = p*vec2f(16.,13.);
    let row = vec2f(scales.x+0.5*fract(floor(scales.y)*0.5),scales.y);
    let rim = smoothstep(0.38,0.56,length(fract(row)-0.5));
    ink *= (1.-0.58*smoothstep(0.,w,abs(y)))*(1.-0.15*rim);
    ink += 0.21*(1.-smoothstep(0.,0.08,abs(y-0.07)))*body;
    let eye = ellipse(vec2f(x-0.58,abs(y)-0.128),vec2f(0.03,0.029));
    ink = mix(ink,vec3f(0.014),eye);
    let wake = (1.-smoothstep(0.,0.045,abs(abs(y)-(0.22-0.33*x))))*smoothstep(0.1,0.63,-x)*(1.-smoothstep(0.65,0.81,-x));
    let opacity = max(body,max(fan,fin)*0.67);
    ink = mix(ink,vec3f(0.56,0.94,1.)*ambient(),wake*0.35);
    return vec4f(ink*(0.18+0.82*ambient()),max(opacity,wake*0.22)*surface.w);
}

@fragment
fn fragment(in:VertexOutput)->@location(0) vec4f {
    let uv=in.uv;
    if surface.x<0.5 { return vec4f(air(uv),1.); }
    if surface.x<1.5 { return fuji(uv); }
    if surface.x>5.5 { return carp(uv); }
    if surface.x>4.5 { return vec4f(water(uv),1.); }
    if surface.x>3.5 {
        let leaf=textureSample(leaves,brush_sampler,uv).rg;
        let scatter=0.93+light.x*(fract(uv.x*2.)-0.5)*0.51;
        let col=in.ink.rgb*(0.18+0.98*leaf.r)*ambient()*scatter;
        return vec4f(col,leaf.g);
    }
    let detail=noise(uv*vec2f(0.013,-0.022));
    let relief=0.72+0.36*detail.r+0.22*detail.g;
    var color=in.ink.rgb*ambient()*relief;
    if surface.x<2.5 {
        let mist = smoothstep(-134.,-75.,uv.y+detail.r*15.);
        color=mix(color,sky.horizon.rgb,mist*(0.19+0.42*light.y));
    }
    return vec4f(color,in.ink.a);
}
