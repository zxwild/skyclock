struct VertexOutput {
    @location(0) world:vec4f,
    @location(2) local:vec2f,
    @location(4) ink:vec4f,
}
struct BeachCliffUniform {
    tint:vec4f, haze:vec4f, rim:vec4f, params:vec4f, extra:vec4f,
}
@group(2) @binding(0) var<uniform> cliff:BeachCliffUniform;

@fragment
fn fragment(in:VertexOutput) -> @location(0) vec4f {
    let layer=cliff.params.x;
    let p=in.local;
    var rgb=in.ink.rgb*cliff.tint.rgb;
    var air=cliff.extra.y;
    if layer<0.5 {
        air*=1.-0.006*clamp(p.y-38.,0.,105.);
    }else if layer<1.5 {
        let warm=smoothstep(0.19,0.87,in.ink.r);
        let ledge=sin(p.y*0.62+p.x*0.12+sin(p.x*0.054));
        let side=cliff.params.z*sign(in.world.x);
        rgb*=0.72+0.21*warm-0.14*side+0.042*ledge;
        rgb+=cliff.rim.rgb*0.12*warm;
        let water=(1.-smoothstep(2.,16.,p.y))*(1.-smoothstep(0.51,0.92,in.ink.b));
        rgb=mix(rgb,rgb*vec3f(0.33,0.52,0.69),water);
        rgb+=vec3f(0.,0.073,0.098)*water*cliff.params.y;
    }else{
        rgb*=0.91+0.07*sin(p.x*0.13+p.y*0.24);
    }
    return vec4f(mix(rgb,cliff.haze.rgb,air),in.ink.a);
}
