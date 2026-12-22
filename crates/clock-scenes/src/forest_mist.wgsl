// Procedural drifting woodland mist WGSL shader (layered fBm noise):
// softly curls over the mossy mushroom glade at dawn, dusk, and during gentle feedback,
// with smooth vertical and horizontal fadeout so there are zero hard polygon edges.

struct MistVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct ForestMistUniform {
    mist_color: vec4<f32>,
    accent_color: vec4<f32>,
    // x = elapsed_secs, y = opacity [0..1], z = drift_speed, w = seed_offset
    params: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> mist: ForestMistUniform;

fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(127.1, 311.7));
    q += dot(q, q + 41.27);
    return fract(q.x * q.y);
}

fn value_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash21(i), hash21(i + vec2<f32>(1.0, 0.0)), u.x),
        mix(hash21(i + vec2<f32>(0.0, 1.0)), hash21(i + vec2<f32>(1.0, 1.0)), u.x),
        u.y
    );
}

fn fbm(p_in: vec2<f32>) -> f32 {
    var p = p_in;
    var val = 0.0;
    var amp = 0.52;
    for (var i = 0; i < 4; i = i + 1) {
        val += amp * value_noise(p);
        p = p * 2.05 + vec2<f32>(17.3, 9.7);
        amp *= 0.5;
    }
    return val;
}

@fragment
fn fragment(in: MistVertexOutput) -> @location(0) vec4<f32> {
    let u = in.uv.x;
    let v = in.uv.y;
    let t = mist.params.x * mist.params.z;
    let opacity = mist.params.y;
    let seed = mist.params.w;

    if (opacity < 0.004) {
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }

    // Two counter-drifting fBm mist wisps creating organic curling woodland fog.
    let n1 = fbm(vec2<f32>(u * 6.5 + t * 0.24 + seed, v * 2.6 + sin(u * 6.283 + t * 0.4) * 0.16));
    let n2 = fbm(vec2<f32>(u * 11.5 - t * 0.14 + seed * 1.7, v * 4.2 + 3.1));
    let wisp = smoothstep(0.30, 0.82, n1 * 0.65 + n2 * 0.35);

    // Smooth bell-shaped vertical envelope (transparent at both bottom and top edges).
    let v_fade = smoothstep(0.0, 0.38, v) * (1.0 - smoothstep(0.55, 1.0, v));
    // Gentle side fade so mist never clips at wide aspect ratios.
    let h_fade = smoothstep(0.0, 0.12, u) * (1.0 - smoothstep(0.88, 1.0, u));

    let col = mix(mist.mist_color.rgb, mist.accent_color.rgb, smoothstep(0.35, 0.78, n2) * 0.45);
    let alpha = clamp(wisp * v_fade * h_fade * opacity, 0.0, 0.72);

    return vec4<f32>(col, alpha);
}
