// Procedural medieval castle ashlar masonry WGSL shader.
// Metal-safe: explicit Bevy 0.20 VertexOutput, strictly ascending smoothstep ranges, zero pow().

struct CastleStoneVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct CastleStoneUniform {
    lit_stone: vec4<f32>,
    shade_stone: vec4<f32>,
    moss_tint: vec4<f32>,
    torch_glow: vec4<f32>,
    // x = azimuth_x, y = daylight, z = elapsed_secs, w = celebration_boost
    params: vec4<f32>,
    // x = block_scale_x, y = block_scale_y, z = torch_strength, w = moss_height
    style: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> u: CastleStoneUniform;

@group(2) @binding(1) var tile: texture_2d<f32>;
@group(2) @binding(2) var repeat_tile: sampler;

@fragment
fn fragment(in: CastleStoneVertexOutput) -> @location(0) vec4f {
    let p = in.uv*u.style.xy;
    // One tone per block. Fade thin bevels as courses approach pixel size.
    let height = p.y;
    let footprint = fwidth(height);
    let course = floor(height);
    let stagger = fract(course*0.529);
    let block = vec2f(p.x*(0.82+stagger*0.37) + stagger, height);
    let stone = textureSampleLevel(tile,repeat_tile,(floor(block)+0.5)/256.,0.).g;
    let edge = abs(fract(block)-0.5)*vec2f(2.,1.);
    let joint = smoothstep(0.40,0.5,max(edge.x-0.5,edge.y));
    // Cylindrical normals, narrow cast shadow under the gallery, cool damp base.
    let x = in.uv.x*2.-1.;
    let z = sqrt(max(0.,1.-x*x));
    let slope = x*u.params.x + z*0.67;
    let facing = 0.12*z+0.85*smoothstep(-0.23,0.9,slope);
    var rgb = mix(u.shade_stone.rgb,u.lit_stone.rgb,facing);
    rgb *= (0.49+0.51*smoothstep(0.03,0.16,in.uv.y));
    rgb *= 0.92+0.16*stone;
    rgb *= 1.+(1.-smoothstep(0.18,0.62,footprint))*(0.14*(1.-smoothstep(0.06,0.22,fract(height)))-0.37*joint);
    let damp = smoothstep(0.74,1.0,in.uv.y+0.044*(stone-0.5));
    rgb = mix(rgb,u.moss_tint.rgb,0.64*damp);
    let lamp = max(0.,1.-x*x*1.3)*smoothstep(0.54,1.,in.uv.y);
    rgb += u.torch_glow.rgb*u.style.z*lamp*lamp*0.2;
    return vec4f(rgb,1.);
}
