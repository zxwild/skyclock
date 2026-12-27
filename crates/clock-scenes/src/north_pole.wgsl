// The painted meshes carry position in local units, with positive y pointing up.
struct VertexOutput {
    @location(2) local: vec2f,
    @location(4) ink: vec4f,
}
struct Polar {
    tint: vec4f, air: vec4f, sky: vec4f,
    light: vec4f, wave: vec4f,
}
@group(2) @binding(0) var<uniform> scene: Polar;
@group(2) @binding(1) var tile: texture_2d<f32>;
@group(2) @binding(2) var brush: sampler;

// Shared by the sky and its broken reflection. The wave travels along the lead.
fn crest(x: f32) -> f32 {
    return scene.wave.z * (1.-smoothstep(0.,215.,abs(x-scene.wave.y)));
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4f {
    let p = in.local;
    let day = scene.light.x;
    let az = scene.light.y;
    let t = scene.light.z;
    let mode = scene.light.w;
    let light = scene.wave.x;
    let pulse = crest(p.x);
    let ink = in.ink.rgb * scene.tint.rgb;
    let air = scene.air.rgb;
    if mode < 0.5 {
        // Thin bands of sunlit ice fog, stretched by the prevailing wind.
        let h = clamp((p.y+72.)/436.,0.,1.);
        let cirrus = textureSample(tile,brush,p/vec2f(840.,168.)-vec2f(t*0.003,0.));
        let depth = smoothstep(0.,1.,h);
        let haze = smoothstep(0.46,0.83,cirrus.r+0.07*cirrus.b)*(1.-depth)*0.54;
        let sun = vec2f(scene.wave.w,scene.light.y);
        let delta = (p-sun)/110.;
        let wash = (1.-smoothstep(-65.,66.,-p.y))*0.08;
        let glow = scene.sky.a * (0.04+day*0.77)/(1.+dot(delta,delta));
        let tint = mix(vec3f(0.42,0.65,1.),vec3f(1.,0.74,0.44),day);
        let col = mix(air,scene.sky.rgb,0.52*h+0.48*depth);
        return vec4f(mix(col,air*1.28,haze)+glow*tint+wash*air,1.);
    }
    if mode < 1.5 {
        // One curved strip. Its ray mask is precomputed, only the fold drifts.
        let u = p.x*0.0026;
        let fold = textureSample(tile,brush,vec2f(u*0.41-t*0.017,0.42+t*0.008)).r;
        let v = (p.y-21.*sin(u*5.+t*0.32)-62.*(fold-0.5))/160.;
        let x = u+0.11*sin(u*4.+0.21*t)+0.27*fold-v*0.064;
        let ray = textureSample(tile,brush,vec2f(x-0.038*t,0.)).g;
        let bloom = textureSample(tile,brush,vec2f(x*0.24+t*0.023,0.4)).r;
        let curtain = smoothstep(-0.11,0.024,v)*(1.-smoothstep(0.,1.,v/(0.52+0.56*ray)));
        let rim = 1.-smoothstep(0.,0.115,abs(v));
        let color = mix(vec3f(0.05,1.,0.44),vec3f(0.045,0.69,0.82),smoothstep(0.,0.32,v));
        let veil = mix(color,vec3f(0.46,0.18,0.97),smoothstep(0.26,0.72,v));
        let a = (0.08+0.92*bloom)*(0.36*rim+curtain*(0.12+ray*ray));
        return vec4f(veil*(0.76+0.55*pulse),min(0.88,a*(1.+pulse)*light)*in.ink.a);
    }
    if mode < 2.5 {
        // Short wavelets become closer together in the distance.
        let depth = max(0.,-p.y-64.);
        let uv = vec2f(p.x/(294.+depth),depth/(28.+depth*0.125));
        let waves = textureSample(tile,brush,uv+vec2f(-t*0.055,t*0.011));
        let swell = textureSample(tile,brush,uv*0.56-vec2f(-t*0.031,t*0.009));
        let ripples = waves.b*0.5+swell.r*0.5;
        let glint = smoothstep(0.58,0.79,ripples);
        let mirror = 1.-smoothstep(0.,1.,abs(p.x-scene.wave.w+110.*(waves.b-0.5))/(22.+depth*0.84));
        let shine = scene.sky.a * (0.28+day)*vec3f(1.,0.94,0.79)*mirror*glint;
        let green = light*(0.12+0.31*pulse)*smoothstep(0.32,0.85,swell.r)*smoothstep(0.26,0.77,waves.b);
        let water = ink*(0.51+0.90*ripples)+air*(0.19*glint+0.38*(1.-smoothstep(0.,35.,depth)));
        return vec4f(water+shine+green*vec3f(0.06,0.88,0.65),1.);
    }
    let detail = textureSample(tile,brush,p*vec2f(0.003,0.014));
    if mode < 3.5 {
        let flake = textureSample(tile,brush,p/124.);
        let slope = (detail.r-0.5)*0.19+(flake.a-0.5)*0.038;
        let fleck = smoothstep(0.91,1.,flake.a)*day;
        let light_band = pulse*day*smoothstep(0.48,0.91,flake.a);
        let snow = ink*(1.+slope+0.15*az*(detail.b-0.5))+0.1*fleck+0.46*light_band;
        return vec4f(snow+vec3f(0.,0.035,0.019)*light*detail.r,in.ink.a);
    }
    // Move the animal through a fixed waterline, preserving its silhouette.
    if mode > 5.5 && p.y < scene.light.z { discard; }
    // A wash of blue skylight preserves detail on the shadowed side of the ice.
    let cold = (1.-day)*vec3f(0.002,0.006,0.012);
    return vec4f(ink*(0.96+0.08*detail.a)+cold,in.ink.a);
}
