// Glass, iridescent rim and up to sixteen sparks on a single UI quad.
@group(0) @binding(1) var<uniform> time: f32;
@group(1) @binding(0) var<uniform> rim: vec4<f32>;
@group(1) @binding(1) var<uniform> sheen: vec4<f32>;
@group(1) @binding(2) var<uniform> bubble: vec4<f32>;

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
    var shower = vec4<f32>(0.0);
    if burst && r > 0.64 {
        let elapsed = time - sheen.w;
        shower = sparks(p,clamp(select(elapsed,elapsed+3600.0,elapsed<0.0)/0.68,0.0,1.0));
    }
    // A closed bubble uses no halo. Skip the transparent area outside its rim.
    let opened = bubble.w > 0.5;
    if r > select(0.98 + aa, 1.64, opened) {
        return shower;
    }

    let white = vec3<f32>(1.0);
    let edge = 1.0 - smoothstep(0.98-aa, 0.98+aa, r);

    // A tinted, transparent center and a more reflective film at grazing angles.
    // The slow drift stays inside the bubble. The rim and reflections stay still.
    let depth = sqrt(max(0.0, 1.0-r*r));
    let grazing = 1.0-depth;
    let drift = depth*sin(time*0.68 + rim.w + 2.4*p.x + 3.1*p.y);
    let tint = mix(bubble.rgb, rim.rgb, 0.13 + 0.09*drift);
    let film = mix(tint, sheen.rgb, 0.08 + 0.34*grazing);
    let light = 0.36 + 0.14*p.y + 0.26*grazing + 0.025*drift;
    var surface = film * light;
    var opacity = 0.55 + 0.22*grazing + 0.06*bubble.w;

    // A crescent of transmitted light collects below the center.
    let lower = length(p + vec2<f32>(0.10, 0.39));
    let crescent = smoothstep(1.02, 1.29, lower) * (1.0-smoothstep(0.82, 0.97, r));
    surface = mix(surface, mix(film, white, 0.38), 0.87*crescent);

    // Curved softbox and a smaller pin reflection on the upper left.
    let normal = dot(p, vec2<f32>(-0.60,-0.80));
    let arc = (1.0-smoothstep(0.015, 0.125, abs(r-0.735)))
        * smoothstep(0.81, 0.985, normal/max(r, 0.001));
    let spot = 1.0-smoothstep(0.034, 0.094, length(p-vec2<f32>(-0.73,-0.19)));
    let reflection = max(arc,spot);
    surface = mix(surface, white, 0.94*reflection);
    opacity = mix(opacity, 0.98, reflection);

    // A hairline at the water-air boundary catches the sky.
    let fresnel = smoothstep(0.86, 0.98, r);
    let pearl = mix(film, white, 0.49 + 0.30*normal);
    surface = mix(surface, pearl, fresnel);
    opacity = mix(opacity, 0.95, fresnel);
    var rgb = mix(film, surface, edge);
    var alpha = opacity*edge;

    if opened {
        let t = time*1.65 + rim.w;
        let orbit = vec2<f32>(cos(t), sin(t));
        let glint = sparkle((p-orbit*0.94)*3.1) + sparkle((p+orbit*0.94)*4.9);
        let aura = max(0.0, 1.0-abs(r-0.97)*1.52);
        let halo = aura*aura*(0.36+0.10*sin(t*2.0));
        rgb += vec3<f32>(glint) + film*fresnel*0.22;
        alpha += (1.0-edge)*halo + glint;
    }
    return vec4<f32>(mix(rgb,shower.rgb,shower.a),max(alpha,shower.a));
}
