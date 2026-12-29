struct VertexOutput {
    @location(0) world:vec4f,
    @location(2) uv:vec2f,
}
struct AquariumSandUniform {
    lit:vec4f, shade:vec4f, light:vec4f, haze:vec4f, params:vec4f, contour:vec4f,
}
@group(2) @binding(0) var<uniform> sand:AquariumSandUniform;
@group(2) @binding(1) var flow:texture_2d<f32>;
@group(2) @binding(2) var linear_repeat:sampler;

@fragment
fn fragment(in:VertexOutput)->@location(0) vec4f {
    let p=in.world.xy;
    if dot(p,p)<sand.contour.w {discard;}
    let t=sand.params.z;
    let near=sand.contour.x;
    let depth=clamp((-p.y-180.)/185.,0.,1.);
    let q=vec2f(p.x/(420.+depth*150.),-p.y/(160.+depth*24.));
    let contours=textureSampleLevel(flow,linear_repeat,q*0.63,0.);
    let a=textureSampleLevel(flow,linear_repeat,q+vec2f(t*0.016,0.)+0.073*contours.bg,0.);
    let b=textureSampleLevel(flow,linear_repeat,q*1.32-vec2f(0.01*t,0.015*t)+a.gb*0.043,0.);
    let crest=sin(q.y*92.+contours.b*4.2+contours.g*1.7+q.x*9.);
    let facing=0.53+0.45*contours.b+0.16*crest-0.25*smoothstep(0.61,1.,crest);
    var rgb=mix(sand.shade.rgb,sand.lit.rgb,facing);
    let glint=(a.r*0.66+b.r*0.56)*smoothstep(0.,0.93,a.g+b.b);
    rgb+=sand.light.rgb*(glint*0.32+0.08*b.b)*(0.16+sand.params.y+0.25*sand.params.w);
    let haze=sand.contour.z+(1.-in.uv.y)*0.19+0.055*sand.contour.y;
    rgb=mix(rgb,sand.haze.rgb,haze);
    return vec4f(rgb*(0.79+0.13*near+0.09*depth),1.);
}
