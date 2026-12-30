struct VertexOutput {
    @location(0) world:vec4f,
    @location(2) uv:vec2f,
    @location(4) ink:vec4f,
}
struct BeachFoliageUniform {
    tint:vec4f, sun:vec4f, params:vec4f,
}
@group(2) @binding(0) var<uniform> leaf:BeachFoliageUniform;

@fragment
fn fragment(in:VertexOutput) -> @location(0) vec4f {
    let t=leaf.params.x;
    let wind=sin(in.world.x*0.036+in.world.y*0.019+t*1.65);
    var pigment=in.ink.rgb;
    var alpha=in.ink.a;
    if leaf.params.z>0.5 {
        let u=in.uv.x;
        let v=in.uv.y*2.-1.;
        let edge=abs(v);
        let rib=1.-smoothstep(0.016,0.056,edge);
        let blade=fract(u*24.-edge*(1.5+1.3*u+0.18*wind)+v*0.46);
        let gap=abs(blade-0.5);
        let tip=0.96+0.079*sin(56.*u)-edge;
        let cover=smoothstep(-0.05,0.09,tip)*smoothstep(-0.06,0.08,0.54-0.26*edge-gap);
        alpha*=max(cover,rib);
        pigment*=0.41+0.34*u+0.44*blade+0.22*v;
        pigment+=vec3f(0.26,0.18,0.041)*rib;
    }
    let rim=leaf.sun.rgb*smoothstep(0.14,0.44,pigment.g)*0.085;
    return vec4f(pigment*leaf.tint.rgb*(0.96+0.045*wind+0.08*leaf.params.w)+rim,alpha);
}
