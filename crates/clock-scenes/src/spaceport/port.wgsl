// The sky, ground and vapour use the same small tile. No full-screen post pass.
struct VertexOutput {
    @location(2) uv: vec2f,
    @location(4) ink: vec4f,
}
struct Sky {
    zenith: vec4f, horizon: vec4f, glow: vec4f,
    sun: vec4f, moon: vec4f, atmosphere: vec4f,
}
@group(2) @binding(0) var<uniform> sky: Sky;
// Surface index, sun azimuth, launch light, correction light.
@group(2) @binding(1) var<uniform> state: vec4f;
@group(2) @binding(2) var tile: texture_2d<f32>;
@group(2) @binding(3) var linear_sampler: sampler;

fn weather(p: vec2f) -> vec2f {
    return textureSample(tile,linear_sampler,p).rg;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4f {
    let p = in.uv * vec2f(1.,-1.);
    let day = sky.sun.w;
    let time = sky.moon.w;
    if state.x < 0.5 {
        // Coordinates in the sky quad are normalised and top down.
        let uv = in.uv;
        let drift = vec2f(time*0.003,0.);
        let cloud = weather(uv*vec2f(1.84,1.7)+drift);
        let fine = weather(uv*vec2f(4.4,3.8)-drift*0.4);
        let haze = 0.72*cloud.r+0.28*fine.r;
        let height = smoothstep(0.,1.,uv.y);
        var col = mix(sky.zenith.rgb,sky.horizon.rgb,0.22*uv.y+0.78*height);
        let cirrus = smoothstep(0.51,0.76,haze)*smoothstep(0.05,0.4,uv.y);
        col = mix(col,mix(sky.glow.rgb,vec3f(1.),day*0.72),cirrus*(0.08+day*0.64));
        let band = abs(uv.y-0.48+0.16*sin(uv.x*10.)+0.19*(cloud.r-0.5));
        let stars = (1.-smoothstep(0.01,0.16,band))*smoothstep(0.37,0.75,haze);
        col += vec3f(0.034,0.043,0.093)*stars*(1.-day);
        let aspect = vec2f(3.2,1.);
        let sun = length((uv-sky.sun.xy)*aspect);
        let moon = length((uv-sky.moon.xy)*aspect);
        let warmth = smoothstep(-0.15,0.16,sky.sun.z);
        col += sky.glow.rgb*warmth*(0.17/(1.+sun*sun*18.)+0.74/(1.+sun*sun*390.));
        col += vec3f(0.13,0.20,0.31)*smoothstep(-0.12,0.22,sky.moon.z)/(1.+moon*moon*270.);
        return vec4f(col,1.);
    }
    let tex = weather(p/256.);
    if state.x < 1.5 {
        let v = clamp((p.y-198.)/162.,0.,1.);
        let terrain = weather(vec2f(p.x*0.001,p.y*0.03));
        let grain = 0.56+0.16*tex.g+0.25*tex.r+0.43*terrain.r;
        let light = mix(vec3f(0.05,0.10,0.18),vec3f(1.),day);
        let reflected = sky.horizon.rgb*(1.-v)*0.18;
        return vec4f(in.ink.rgb*light*grain+reflected,in.ink.a);
    }
    if state.x < 2.5 {
        // Vapour fades out before the edges of the quad.
        let q = 2.*in.uv-1.;
        let wisps = weather(q*0.37+vec2f(time*0.07,time*0.047));
        let dust = smoothstep(0.,0.96,1.-dot(q,q)+0.76*(wisps.r-0.5));
        let glow = vec3f(1.,0.52,0.18)*state.z*0.78;
        return vec4f(mix(vec3f(0.18,0.27,0.39),vec3f(0.96),day)+glow,dust*(0.33+0.36*state.z+state.w*0.24));
    }
    // Brushed panels and trusses. Lighting follows the sun and ignition.
    let side = clamp(0.5+p.x/144.,0.,1.);
    let metal = 0.90+0.12*tex.g+0.09*tex.r+state.y*(side-0.5)*0.31;
    let flood = (1.-smoothstep(0.,78.,abs(p.x)))*(1.-smoothstep(0.,236.,-p.y));
    let ambient = mix(vec3f(0.14,0.21,0.32)+flood*vec3f(0.51,0.41,0.28),vec3f(1.),day);
    let warm = (1.-smoothstep(0.,165.,-p.y))*state.z;
    let hold = (1.-smoothstep(0.,80.,length(p-vec2f(-65.,-112.))))*state.w;
    let shade = in.ink.rgb*ambient*metal+warm*vec3f(0.37,0.13,0.03)+hold*vec3f(0.50,0.19,0.03);
    return vec4f(shade,in.ink.a);
}
