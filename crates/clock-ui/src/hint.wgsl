// Glass, iridescent rim and up to sixteen sparks on a single UI quad.
@group(0) @binding(1) var<uniform> time: f32;
@group(1) @binding(0) var<uniform> rim: vec4<f32>;
@group(1) @binding(1) var<uniform> sheen: vec4<f32>;

fn sparkle(point: vec2<f32>) -> f32 {
    let p = abs(point);
    return 1.0 - smoothstep(0.14, 1.0, p.x + p.y + 10.0*p.x*p.y);
}

// Each pixel visits one angular sector. No particle buffers or per-spark draws.
fn sparks(p: vec2<f32>, age: f32) -> vec4<f32> {
    let fall = vec2<f32>(0.0, 0.72*age*age);
    let angle = atan2(p.y-fall.y, p.x) + 3.141593;
    let index = floor(angle * (16.0 / 6.283185));
    let seed = fract(0.61803 * index + rim.w);
    let a = (index+0.5) * (6.283185 / 16.0) - 3.141593;
    let dir = vec2<f32>(cos(a), sin(a));
    let reach = 0.88 + (1.6 + 1.32*seed)*age*(2.0-age);
    let delta = (p - fall - dir*reach) / (0.12+0.16*seed);
    let core = sparkle(delta);
    let trail = length(vec2<f32>(dot(delta,dir)*0.32, dot(delta,vec2<f32>(-dir.y,dir.x))));
    let halo = max(0.0, 1.0 - trail);
    let tint = mix(sheen.rgb, vec3<f32>(1.0,0.75,0.18),seed);
    return vec4<f32>(tint + core, (core+0.6*halo)*(1.0-smoothstep(0.28,1.0,age)));
}

@fragment
fn fragment(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    let burst = sheen.w >= 0.0;
    let p = (2.0*uv-1.0) * select(1.7,4.6,burst);
    let r = length(p);
    let aa = max(fwidth(r), 0.007);
    let t = time*1.65 + rim.w;
    var shower = vec4<f32>(0.0);
    if burst && r > 0.64 {
        let elapsed = time - sheen.w;
        shower = sparks(p,clamp(select(elapsed,elapsed+3600.0,elapsed<0.0)/0.68,0.0,1.0));
    }
    if r > 1.64 {
        return shower;
    }

    let orbit = vec2<f32>(cos(t), sin(t));
    let phase = dot(p,orbit);
    let gleam = 0.5+0.5*sin(4.5*phase + 1.9*t);
    let jewel = mix(rim.rgb, sheen.rgb, 0.5+0.5*sin(phase*3.3-t));
    let pearl = mix(jewel, vec3<f32>(1.0), 0.12 + 0.58*gleam*gleam);
    let edge = 1.0-smoothstep(0.98-aa,0.98+aa,r);
    let core = 1.0-smoothstep(0.88-aa,0.88+aa,r);
    let aura = max(0.0,1.0-abs(r-0.97)*1.52);
    let halo = aura*aura*(0.44+0.18*sin(t*2.0));
    let inner = smoothstep(0.60,0.93,r);
    let caustic = max(0.0,1.0-abs(p.y + 0.7 - 0.24*p.x + 0.22*p.x*p.x)*6.5);
    let lens = vec3<f32>(0.008,0.014,0.058) + jewel*(0.030+0.018*gleam+inner*0.20)
        + vec3<f32>(caustic * caustic * 0.19);
    let glint = sparkle((p-orbit*0.94)*3.1) + sparkle((p+orbit*0.94)*4.9);
    let rgb = mix(mix(jewel,pearl,edge),lens,core) + vec3<f32>(glint);
    let alpha = mix(halo, 0.99-0.12*core,edge) + glint;
    return vec4<f32>(mix(rgb,shower.rgb,shower.a),max(alpha,shower.a));
}
