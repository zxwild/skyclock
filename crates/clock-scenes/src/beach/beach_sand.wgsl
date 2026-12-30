struct VertexOutput {
    @location(0) world: vec4f,
    @location(2) uv: vec2f,
}
struct BeachSandUniform {
    dry:vec4f, wet:vec4f, sky:vec4f, shade:vec4f, params:vec4f, extra:vec4f,
}
@group(2) @binding(0) var<uniform> sand:BeachSandUniform;

@fragment
fn fragment(in:VertexOutput) -> @location(0) vec4f {
    let p=in.world.xy;
    if dot(p,p)<sand.extra.z {discard;}
    let u=p.x/sand.params.w;
    let shore=-241.+52.*u*u-7.*sin(7.*u+0.52)-5.*sin(14.*u);
    let y=shore-p.y;
    let ridge=sin(0.29*y+0.041*p.x+1.6*sin(0.034*p.x-0.057*y));
    let dry=smoothstep(13.,58.,y+1.8*ridge);
    let sunlight=sand.params.y;
    let toe=smoothstep(0.48,1.,abs(u))*smoothstep(65.,170.,y);
    let color=mix(sand.wet.rgb,sand.dry.rgb,dry);
    let lit=color*(0.96+0.025*ridge*dry+0.05*sunlight+0.06*sand.extra.y);
    return vec4f(mix(lit,lit*sand.shade.rgb,toe),1.);
}
