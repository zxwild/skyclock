// Procedural castle moat water WGSL shader with sky reflection, ripples & warm lantern/torch glints.
// Metal-safe: explicit Bevy 0.20 VertexOutput, strictly ascending smoothstep ranges, zero pow().

struct CastleWaterVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct CastleWaterUniform {
    shallow_tint: vec4<f32>,
    deep_tint: vec4<f32>,
    glint_color: vec4<f32>,
    torch_reflect: vec4<f32>,
    // x = elapsed_secs, y = daylight, z = light x, w = celebration_boost
    params: vec4<f32>,
    // x = night_glow, y = mist, z = gate anchor, w = span
    details: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> u: CastleWaterUniform;

@group(2) @binding(1) var tile: texture_2d<f32>;
@group(2) @binding(2) var repeat_tile: sampler;

@fragment
fn fragment(in: CastleWaterVertexOutput) -> @location(0) vec4f {
    let p = in.world_position.xy;
    let t = u.params.x;
    let depth = in.uv.y;
    let a = textureSample(tile,repeat_tile,p*vec2f(0.0017,0.009)+t*vec2f(0.013,-0.017)).r;
    let b = textureSample(tile,repeat_tile,p*vec2f(0.0035,0.018)-t*vec2f(0.023,0.019)).r;
    let ripple = a+b-1.;
    let sheen = smoothstep(0.18,0.44,ripple);
    let x = p.x + (b-0.5)*21.;
    let y = -p.y-206.+ripple*(5.+depth*29.);
    let span = u.details.w;
    // Reflect the same repeated arch and piers as the bridge mesh.
    let dx = abs(fract(x/span+0.5)-0.5)*span;
    let arch = length(vec2f(dx,y*1.12));
    let wall = smoothstep(55.,61.,arch)*(1.-smoothstep(83.,90.,y))*smoothstep(-4.,2.,y);
    let bank = smoothstep(u.details.z-146.,u.details.z+8.,abs(x));
    let shade = max(bank*0.68,wall*0.74);
    var rgb = mix(u.shallow_tint.rgb,u.deep_tint.rgb,depth);
    rgb *= (1.-shade)*(0.97+0.25*ripple);
    let streak = 1.-smoothstep(1.,86.+depth*44.,abs(x-u.params.z));
    rgb += u.glint_color.rgb*(0.045*sheen + streak*(0.06+0.94*sheen))*(1.-shade);
    let lamp = 1.-smoothstep(1.,18.,span*0.5-dx);
    let base = 1.-smoothstep(0.,70.,abs(abs(x)-u.details.z));
    rgb += u.torch_reflect.rgb*(base*0.6+lamp*0.85)*smoothstep(-8.,46.,y)
        * (0.08+smoothstep(0.04,0.31,ripple))*(u.details.x+u.params.w*0.35);
    let mist = u.details.y*(1.-smoothstep(0.,0.78,depth+0.23*ripple));
    return vec4f(mix(rgb,vec3f(0.48,0.62,0.72),mist*0.58),1.);
}
