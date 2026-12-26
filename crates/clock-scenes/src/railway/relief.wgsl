// Positions are local to each painted layer. The grain stays attached on resize.
struct VertexOutput {
    @location(2) local: vec2f,
    @location(4) ink: vec4f,
}
struct Relief { tint: vec4f, air: vec4f, light: vec4f }
@group(2) @binding(0) var<uniform> scene: Relief;
@group(2) @binding(1) var tile: texture_2d<f32>;
@group(2) @binding(2) var bilinear: sampler;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4f {
    let p = in.local * vec2f(1.,-1.);
    let side = scene.light.y;
    let brush = textureSample(tile,bilinear,p/128.);
    let grain = brush.a-0.5;
    let blue = (1.-scene.light.x)*vec3f(0.003,0.008,0.019);
    let ink = in.ink.rgb*scene.tint.rgb;
    if scene.light.w < 0.5 {
        // Different spatial frequencies break up the repeating stand silhouettes.
        let leaf = textureSample(tile,bilinear,(p+3.*grain)/56.);
        let stand = textureSample(tile,bilinear,p/385.);
        let sunward = (brush.g-0.5)*side;
        let relief = 0.42*brush.r+0.36*leaf.r+0.22*stand.r+0.30*sunward;
        let lit = smoothstep(0.23,0.92,relief+0.09*grain);
        let copper = smoothstep(0.53,0.86,0.67*stand.b+0.33*brush.b);
        let woods = ink*mix(vec3f(1.),vec3f(2.85,0.76,0.24),copper);
        let haze = (1.-smoothstep(-116.,168.,p.y))*(0.34+0.26*scene.light.z);
        let mist = 0.072*stand.r+0.18*scene.light.z;
        return vec4f(mix(woods*(0.29+1.45*lit)+blue,scene.air.rgb,haze+mist),in.ink.a);
    }
    if scene.light.w < 1.5 {
        // Broken courses, pale mortar and light on the edge of each stone.
        let course = p.y/7. + 0.045*grain;
        let block = vec2f(p.x/16. + 0.48*floor(course)+0.04*grain,course);
        let cell = fract(block);
        let value = textureSample(tile,bilinear,(floor(block)+0.5)/128.).a;
        let joint = smoothstep(0.,0.085,min(cell.x*2.,cell.y));
        let edge = (1.-smoothstep(0.,0.135,cell.y))*joint;
        let grainLight = 0.78 + 0.3*value + 0.27*grain + 0.16*brush.r;
        return vec4f(ink*(0.55+0.45*joint+0.25*edge)*grainLight+blue,in.ink.a);
    }
    if scene.light.w < 2.5 {
        // A soft puff with an irregular edge.
        let swirl = textureSample(tile,bilinear,p/275.);
        return vec4f(ink+blue*3.,in.ink.a*(0.35+0.75*swirl.r+0.26*brush.r));
    }
    if p.y > 144. {
        // Furrows follow the slope, with finer detail at the back of the valley.
        let furrow = fract(0.16*p.x+0.33*p.y+0.3*brush.g);
        let stripe = smoothstep(0.06,0.37,furrow)*(1.-smoothstep(0.55,1.,furrow));
        let crop = 0.68+0.24*brush.r+0.22*brush.b+0.18*stripe+0.12*grain;
        return vec4f(ink*crop+blue,in.ink.a);
    }
    return vec4f(ink*(0.94+0.09*grain+0.06*brush.r)+blue,in.ink.a);
}
