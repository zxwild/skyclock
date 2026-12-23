// Procedural limestone pyramid face WGSL shader:
// horizontal stone courses, uneven joints,
// dynamic ridge illumination, and lower atmospheric sand haze.

struct PyramidVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct DesertPyramidUniform {
    lit_color: vec4<f32>,
    shade_color: vec4<f32>,
    haze_color: vec4<f32>,
    // x = face_lit [0..1], y = is_left_face (1.0 or 0.0), z = daylight_factor [0..1], w = sun_azimuth [-1..1]
    lighting: vec4<f32>,
    // x = courses count, y = aerial_haze [0..1], z = celebration_boost [0..1], w = sand_haze_dim [0..1]
    details: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> pyr: DesertPyramidUniform;

fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(127.1, 311.7));
    q += dot(q, q + 34.5);
    return fract(q.x * q.y);
}

fn noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash21(i), hash21(i + vec2<f32>(1.0, 0.0)), u.x),
        mix(hash21(i + vec2<f32>(0.0, 1.0)), hash21(i + vec2<f32>(1.0, 1.0)), u.x),
        u.y
    );
}

@fragment
fn fragment(in: PyramidVertexOutput) -> @location(0) vec4<f32> {
    let v = in.uv.y;
    let p = vec2f((1.0-in.uv.x)*mix(0.40,0.92,pyr.lighting.y),v)*pyr.details.x;
    let dust = hash21(floor(p*3.0));
    let wear = noise2(p*vec2f(0.62,0.16));
    let beds = p.y+0.21*(wear-0.5)+0.13*dust;
    // Cut the silhouette back to the uneven edge of each surviving course.
    let setback = (in.uv.x - v) * pyr.details.x;
    if setback < 0.54*(1.0-fract(beds)) + 0.20*wear {
        discard;
    }
    let row = floor(beds);
    let along = p.x*0.67 + hash21(vec2f(row,28.0))*3.5;
    let rubble = hash21(vec2f(floor(along),row));
    let lip = smoothstep(0.45,0.95,fract(beds))*0.22;
    let joint = smoothstep(0.74,1.0,fract(along))*0.14;
    let coarse = noise2(p*vec2f(0.073,0.14));
    let face = pyr.lighting.x;
    let light = mix(pyr.shade_color.rgb,pyr.lit_color.rgb,face);
    var stone = light * (0.41+0.30*wear+0.28*rubble+0.26*dust+0.13*coarse+lip-joint);
    // Broken casing along the arris and patches of bleached limestone near the top.
    let ridge = 1.0-smoothstep(0.0,1.25+wear,p.x);
    let casing = smoothstep(0.78,0.96,v+(coarse-0.5)*0.28);
    stone += pyr.lit_color.rgb * (0.16*face*casing + 0.10*rubble*ridge + pyr.details.z*0.21);
    let air = pyr.details.y + 0.48*(1.0-smoothstep(0.03,0.62,v+0.06*wear));
    return vec4f(mix(stone,pyr.haze_color.rgb,min(0.84,air+pyr.details.w*0.22)),1.0);
}
