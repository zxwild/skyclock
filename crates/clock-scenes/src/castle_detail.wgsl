struct VertexOutput {
    @location(0) world: vec4f,
    @location(2) uv: vec2f,
    @location(4) ink: vec4f,
}
struct Detail { tint: vec4f, haze: vec4f, light: vec4f }
@group(2) @binding(0) var<uniform> u: Detail;
@group(2) @binding(1) var weather: texture_2d<f32>;
@group(2) @binding(2) var linear_tile: sampler;
@group(2) @binding(3) var leaf: texture_2d<f32>;
@group(2) @binding(4) var brushes: sampler;

struct Sky {
    zenith:vec4f, horizon:vec4f, glow:vec4f,
    sun:vec4f, moon:vec4f, atmosphere:vec4f,
}
@group(2) @binding(5) var<uniform> sky: Sky;

// The same wind tile supplies both cloud scales and a stable star field.
fn sky_color(uv: vec2f) -> vec3f {
    let aspect = vec2f(2000./468.,1.);
    let day = sky.sun.w;
    let q = uv*vec2f(2.1,1.72)-vec2f(0.0024*sky.moon.w,0.);
    let mass = textureSampleLevel(weather,linear_tile,q,0.).r;
    let wisp = textureSampleLevel(weather,linear_tile,q*1.8+mass*0.018,0.).r;
    let cloud = smoothstep(0.49,0.84,mass*0.84+wisp*0.22);
    let h = smoothstep(-0.10,0.89,uv.y);
    let air = mix(sky.zenith.rgb,sky.horizon.rgb,h);
    let rim = mix(sky.horizon.rgb,sky.glow.rgb,day*0.76);
    var col = mix(air,rim,cloud*sky.atmosphere.z*(0.43+day*0.57));
    let sun = (uv-sky.sun.xy)*aspect;
    let moon = (uv-sky.moon.xy)*aspect;
    let d = dot(sun,sun);
    col += sky.glow.rgb*smoothstep(-0.14,0.11,sky.sun.z)*(0.36/(1.+d*9.)+0.66/(1.+d*185.));
    col += vec3f(0.17,0.24,0.41)*smoothstep(-0.14,0.14,sky.moon.z)/(1.+dot(moon,moon)*140.);
    if day<0.65 {
        let grid = uv*aspect*22.;
        let star = textureSampleLevel(weather,linear_tile,(floor(grid)+0.5)/256.,0.).g;
        let center = 0.14+0.72*fract(star*vec2f(43.7,71.2));
        let dot_mask = 1.-smoothstep(0.,0.086,length(fract(grid)-center));
        col += smoothstep(0.81,1.,star)*dot_mask*(1.-h)*(1.-smoothstep(0.,0.65,day))*sky.atmosphere.x;
    }
    return col;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4f {
    if dot(in.world.xy,in.world.xy) < u.light.w { discard; }
    let mat = u.light.x;
    if mat > 3.5 { return vec4f(sky_color(in.uv),1.); }
    var rgb = in.ink.rgb * u.tint.rgb;
    var alpha = in.ink.a;
    if mat > 2.5 {
        let x = in.uv.x;
        let wind = 7.*x - 3.4*u.light.y + 0.013*in.world.x;
        let y = in.uv.y + x*(0.088*sin(wind) + 0.035*sin(2.*wind));
        if abs(y-0.5)>0.34 || x>0.75+abs(y-0.5)*0.76 { discard; }
        let border = abs(y-0.5)>0.29 || abs(x-0.29)*1.75+abs(y-0.5)<0.16;
        rgb = select(vec3f(0.58,0.018,0.024),vec3f(1.,0.58,0.12),border)
            * u.tint.rgb * (0.78+0.27*cos(wind));
    } else if mat > 1.5 {
        let brush = textureSampleLevel(leaf, brushes, in.uv, 0.).rg;
        alpha *= brush.g;
        rgb *= 0.59 + 0.73 * brush.r;
    } else if mat > 0.5 {
        let air = smoothstep(-112., 172., in.world.y);
        let facing = clamp(in.uv.x*u.light.y,-1.,1.);
        rgb *= 0.98+0.36*facing;
        rgb = mix(rgb, u.haze.rgb, 0.04+0.27*air+0.17*(1.-in.uv.y));
    }
    rgb += (1.-u.light.z)*vec3f(0.002,0.004,0.011);
    return vec4f(rgb,alpha);
}
