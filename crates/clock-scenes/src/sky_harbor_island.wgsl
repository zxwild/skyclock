struct VertexOutput {
    @location(2) uv: vec2<f32>,
    @location(4) ink: vec4f,
}
struct SkyIslandUniform {
    light: vec4f, haze: vec4f, water: vec4f, fire: vec4f,
    params: vec4f, style: vec4f,
}
@group(2) @binding(0) var<uniform> port: SkyIslandUniform;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4f {
    let mode=port.style.x;
    let t=port.params.z;
    let uv=in.uv;
    let day=port.params.y;
    let win=port.params.w;
    let lamp=port.style.z;
    let lit=in.ink.rgb*port.light.rgb;
    if mode<3.5 {
        return vec4f(mix(lit,port.haze.rgb,port.style.y),in.ink.a);
    }
    if mode<4.5 {
        return vec4f(in.ink.rgb*(1.+0.4*win),in.ink.a*lamp);
    }
    if mode<5.5 {
        // Water separates into ribbons, accelerates and evaporates below the cliff.
        let y=uv.y;
        let x=(uv.x-0.5)*2.+0.22*y*y+0.026*sin(15.*y-2.*t);
        let fall=sqrt(y+0.05)*23.-5.*t;
        let edge=1.-smoothstep(0.28+0.25*y,0.4+0.55*y,abs(x));
        let mist=1.-smoothstep(0.47,1.,y);
        let spray=sin(x*33.+0.4*sin(fall))+sin(55.*x+0.5*sin(fall+7.*x));
        let crest=1.-smoothstep(0.,0.072,y);
        let foam=clamp(0.28+0.18*spray+0.15*sin(fall+x*25.)+crest,0.,1.);
        return vec4f(mix(port.water.rgb,port.light.rgb,foam),edge*mist*(0.78+0.22*foam));
    }
    if mode<6.5 {
        let fade=(1.-uv.x)*(1.-smoothstep(0.,0.04+uv.x*0.46,abs(uv.y-0.5)));
        return vec4f(port.fire.rgb,fade*lamp*0.46);
    }
    if mode<7.5 {
        let rgb=0.53+0.47*cos(vec3f(0.,-2.09,-4.19)+uv.y*5.);
        let alpha=smoothstep(0.,0.23,uv.y)*(1.-smoothstep(0.72,1.,uv.y));
        return vec4f(rgb,alpha*win*min(1.,in.ink.a*3.6));
    }
    return vec4f(in.ink.rgb,in.ink.a*port.style.w);
}
