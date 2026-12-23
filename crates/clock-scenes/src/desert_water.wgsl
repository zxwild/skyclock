// Procedural desert oasis pool WGSL shader:
// animated water ripples, live diurnal sky reflection, shimmering solar/lunar glint trail,
// flickering nighttime torch reflection, and soft wet-sand shoreline blending.

struct WaterVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct DesertWaterUniform {
    sky_zenith: vec4<f32>,
    sky_horizon: vec4<f32>,
    shore: vec4<f32>,
    deep_water: vec4<f32>,
    glint_color: vec4<f32>,
    // x = elapsed_secs, y = daylight [0..1], z = active_celestial_u [0..1], w = torch_glow [0..1]
    params: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> water: DesertWaterUniform;

// Use the village frame for the pool and reflections, keeping both at the same scale.
fn oasis(uv: vec2<f32>) -> vec4<f32> {
    let p = (uv*2.0 - 1.0)*1.055;
    let edge = dot(p,p) + 0.07*sin(p.x*9.0+p.y) - 0.03*sin(p.x*17.0);
    let depth = uv.y;
    let t = water.params.x;
    let wave = sin(depth*59.0 + 1.9*sin(uv.x*17.0 + depth*13.0) + t*1.45);
    let ripple = 0.53*wave + 0.47*cos(depth*79.0 - t*2.2 + 2.3*sin(uv.x*32.0+t));
    let u = uv.x + ripple*(0.006+depth*0.026);
    let day = water.params.y;
    let city = (u-water.shore.x)/water.shore.y;
    let height = 0.50 + 0.20*sin(floor(city*0.08)*18.7);
    let mirror = (1.0-smoothstep(55.0,134.0,abs(city)))*(1.0-smoothstep(0.0,height,depth));
    let sky = mix(water.sky_horizon.rgb,water.sky_zenith.rgb,0.42+0.21*depth);
    var rgb = mix(water.deep_water.rgb,sky,0.28+0.12*ripple+water.shore.z*0.15);
    rgb *= 1.0-mirror*0.78;
    let window = abs(fract(city/32.0+0.5)-0.5);
    rgb += vec3f(1.0,0.44,0.055) * (1.0-smoothstep(0.01,0.19,window)) * mirror * water.shore.w * (0.50+wave*0.47);
    let rel = (u-water.params.z)/(0.07+0.12*depth);
    let glint = smoothstep(0.62,1.0,ripple);
    rgb += water.glint_color.rgb * (0.07+0.77*exp(-rel*rel)) * glint;
    let bank = mix(vec3f(0.016,0.024,0.048),vec3f(0.35,0.19,0.088),day);
    let shore = edge + 0.035*wave + 0.051*sin(37.0*p.x);
    rgb = mix(rgb,bank,smoothstep(0.79,0.94,shore));
    return vec4f(rgb,1.0-smoothstep(0.93,1.0,shore));
}

@fragment
fn fragment(in: WaterVertexOutput) -> @location(0) vec4<f32> {
    if (water.shore.y > 0.0) { return oasis(in.uv); }
    let p = in.uv * 2.0 - 1.0;
    let time_s = water.params.x;
    let daylight = water.params.y;

    // Gentle organic oasis shoreline wobble around elliptical pool.
    let shore_wobble = sin(atan2(p.y, p.x) * 3.0 + 0.6) * 0.05
        + cos(atan2(p.y, p.x) * 5.0 - 0.9) * 0.03;
    let r = length(p) + shore_wobble;

    let pool_alpha = 1.0 - smoothstep(0.80, 0.98, r);
    if (pool_alpha < 0.002) {
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }

    // Multi-layered animated water ripples.
    let w1 = sin(in.uv.y * 44.0 - time_s * 2.6 + sin(in.uv.x * 16.0 + time_s * 0.9) * 1.4);
    let w2 = cos(in.uv.y * 72.0 + time_s * 1.9 - in.uv.x * 24.0);
    let ripple = w1 * 0.62 + w2 * 0.38;

    // Reflect live sky zenith & horizon colors blended with turquoise oasis depth.
    let reflect_t = clamp(in.uv.y * 0.85 + ripple * 0.08, 0.0, 1.0);
    let sky_refl = mix(water.sky_horizon.rgb, water.sky_zenith.rgb, reflect_t);
    let depth_factor = 1.0 - smoothstep(0.25, 0.90, r);
    var col = mix(sky_refl, water.deep_water.rgb, 0.34 + 0.22 * depth_factor);

    // Subtle bright turquoise shallows rim near shoreline.
    let shallow_rim = smoothstep(0.55, 0.84, r) * (1.0 - smoothstep(0.82, 0.96, r));
    col = mix(col, mix(water.deep_water.rgb * 1.35, water.sky_horizon.rgb, 0.45), shallow_rim * 0.45);

    // Dancing specular trail from the active Sun or Moon.
    let cel_u = clamp(water.params.z, 0.12, 0.88);
    let dx = abs(in.uv.x - cel_u + ripple * 0.045);
    let trail_width = 0.08 + 0.14 * (1.0 - in.uv.y);
    let t_ratio = dx / trail_width;
    let shimmer = exp(-(t_ratio * t_ratio)) * smoothstep(0.15, 0.85, ripple * 0.5 + 0.5);
    col += water.glint_color.rgb * shimmer * (0.48 + 0.34 * daylight);

    // Warm golden flickering torchlight reflection on the right bank at dusk/night!
    let torch_glow = water.params.w;
    if (torch_glow > 0.01) {
        let td = length(vec2<f32>((in.uv.x - 0.74) * 2.4, (in.uv.y - 0.48) * 1.5));
        let t_rip = 0.55 + 0.45 * sin(in.uv.y * 55.0 - time_s * 6.5 + in.uv.x * 18.0);
        let t_refl = exp(-td * 2.5) * t_rip * torch_glow;
        col += vec3<f32>(1.0, 0.62, 0.18) * t_refl * 0.72;
    }

    // Crisp horizontal ripple highlights across pool surface.
    col += water.sky_horizon.rgb * smoothstep(0.58, 0.96, ripple) * 0.14;

    return vec4<f32>(col, pool_alpha * 0.94);
}
