// Mediterranean calanque limestone cliffs and foreground coastal boulders.
// Explicit VertexOutput avoids preprocessor imports for strict Metal / WebGPU compatibility.

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(4) color: vec4<f32>,
};

struct BeachCliffUniform {
    tint: vec4<f32>,
    haze: vec4<f32>,
    warm_rim: vec4<f32>,
    // x = is_cliff (1.0 cliff, 0.0 boulder), y = daylight [0..1], z = sun_dir [-1..1], w = twilight [0..1]
    params: vec4<f32>,
    // x = celebration [0..1], y = haze_strength, z = wet_line_y, w = unused
    extra: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> cliff: BeachCliffUniform;

fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(0.1031, 0.1193));
    q = q + dot(q, q.yx + 33.33);
    return fract(q.x * q.y * 9.71);
}

fn vnoise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash21(i);
    let b = hash21(i + vec2<f32>(1.0, 0.0));
    let c = hash21(i + vec2<f32>(0.0, 1.0));
    let d = hash21(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let p = in.uv;
    let day = cliff.params.y;
    let sun_dir = cliff.params.z;
    let twilight = cliff.params.w;
    let celeb = cliff.extra.x;

    let grit = hash21(floor(p * 1.15));
    let grain = 0.87 + 0.24 * grit;
    let strata_fine = vnoise(vec2<f32>(p.x * 0.045, p.y * 0.34) + vec2<f32>(0.0, grit * 0.25));
    let strata_broad = vnoise(vec2<f32>(p.x * 0.018, p.y * 0.11));
    let strata = mix(strata_broad, strata_fine, 0.55);

    let night_fill = vec3<f32>(0.012, 0.028, 0.058) * (1.0 - day);
    let base = in.color.rgb * cliff.tint.rgb;

    if (cliff.params.x > 0.5) {
        // Stratified white-ochre Provence limestone escarpment with vertical weathered fissures.
        let bend = vnoise(p * 0.032);
        let fx = p.x + bend * 11.0 + p.y * 0.12;
        let fissure = vnoise(vec2<f32>(fx * 0.14, p.y * 0.022));
        let ledge = smoothstep(0.32, 0.68, fissure + 0.28 * (strata - 0.5));
        let crack = 1.0 - smoothstep(0.0, 0.11, abs(fract(p.y * 0.042 + bend * 0.65) - 0.5));
        let face_shade = (0.64 + 0.44 * ledge + 0.22 * strata) * (1.0 - 0.16 * crack) * grain;

        // Warm golden rim along sunlit upper cliff shoulders.
        let sun_catch = smoothstep(0.45, 0.85, ledge) * (0.22 + 0.55 * twilight + 0.25 * day);
        let warm_catch = cliff.warm_rim.rgb * sun_catch * (0.35 + 0.25 * abs(sun_dir) + 0.30 * celeb);
        let lit = base * face_shade + warm_catch + night_fill;

        // Mediterranean atmospheric blue sea haze rising softly from the waterline.
        let low_haze = 1.0 - smoothstep(-95.0, 145.0, in.world_position.y + bend * 24.0);
        let fog = clamp(cliff.extra.y * (0.28 + 0.72 * low_haze), 0.0, 0.72);
        return vec4<f32>(mix(lit, cliff.haze.rgb, fog), in.color.a);
    }

    // Foreground coastal boulders: crisp limestone grain + wet darkened splash base near waterline.
    let wet = 1.0 - smoothstep(cliff.extra.z - 28.0, cliff.extra.z + 24.0, in.world_position.y);
    let wet_darken = mix(1.0, 0.58, wet);
    let wet_spec = wet * (0.08 + 0.14 * day + 0.12 * twilight) * smoothstep(0.55, 0.92, strata);
    let detail = grain * (0.84 + 0.30 * strata);
    let rock_col = base * detail * wet_darken + cliff.haze.rgb * wet_spec + night_fill;
    return vec4<f32>(rock_col, in.color.a);
}
