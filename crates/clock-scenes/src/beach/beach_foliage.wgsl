// Mediterranean palm fronds, cypress canopies, and coastal sea grass WGSL shader.
// Explicit VertexOutput avoids preprocessor imports for Metal / WebGPU compatibility.

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(4) color: vec4<f32>,
};

struct BeachFoliageUniform {
    tint: vec4<f32>,
    sunlit_rim: vec4<f32>,
    // x = elapsed_secs, y = daylight [0..1], z = twilight [0..1], w = celebration [0..1]
    params: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> leaf: BeachFoliageUniform;

fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(0.1031, 0.1137));
    q = q + dot(q, q.yx + 33.33);
    return fract(q.x * q.y * 9.3);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let p = in.uv;
    let t = leaf.params.x;
    let day = leaf.params.y;
    let twilight = leaf.params.z;
    let celeb = leaf.params.w;

    // Gentle wind shimmer across frond leaflets + subtle fibrous texture.
    let breeze = sin(in.world_position.x * 0.045 + in.world_position.y * 0.025 + t * 1.8);
    let fiber = hash21(floor(p * vec2<f32>(0.65, 0.85)));
    let shade = 0.90 + 0.16 * fiber + 0.07 * breeze;

    // Warm sunlit translucency on brighter/higher frond tips.
    let tip_glow = smoothstep(0.18, 0.56, in.color.g) * (0.24 * day + 0.34 * twilight + 0.22 * celeb);
    let night_cool = vec3<f32>(0.008, 0.018, 0.036) * (1.0 - day);
    let color = in.color.rgb * leaf.tint.rgb * shade + leaf.sunlit_rim.rgb * tip_glow + night_cool;
    return vec4<f32>(color, in.color.a);
}
