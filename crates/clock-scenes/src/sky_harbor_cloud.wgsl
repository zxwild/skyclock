struct VertexOutput {
    @location(0) world: vec4f,
    @location(2) uv: vec2<f32>,
}
struct SkyCloudUniform {
    lit: vec4f, shade: vec4f, base: vec4f, params: vec4f, style: vec4f,
}
@group(2) @binding(0) var<uniform> cloud: SkyCloudUniform;
@group(2) @binding(1) var relief: texture_2d<f32>;
@group(2) @binding(2) var linear_clamp: sampler;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4f {
    if dot(in.world.xy,in.world.xy)<cloud.style.x {discard;}
    let sample=textureSampleLevel(relief,linear_clamp,in.uv,0.);
    let n=sample.xy*2.-1.;
    let height=1.-fract(in.uv.y*4.);
    let side=cloud.params.z;
    let lighting=0.47*n.y+0.31*n.x*side+0.73*height+0.15*sample.z;
    let glow=1.-smoothstep(0.,0.46,sample.z);
    let shadow=mix(cloud.base.rgb,cloud.shade.rgb,smoothstep(0.,0.39,lighting));
    let color=mix(shadow,cloud.lit.rgb,smoothstep(0.19,0.84,lighting+0.18*glow));
    let rgb=mix(color,cloud.shade.rgb,cloud.style.y);
    return vec4f(rgb*(1.+0.16*cloud.params.w),sample.w*cloud.style.w);
}
