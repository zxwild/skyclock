struct VertexOutput {
    @location(0) world:vec4f,
    @location(2) uv:vec2f,
    @location(4) ink:vec4f,
}
struct AquariumCoralUniform {
    tint:vec4f, haze:vec4f, params:vec4f, style:vec4f,
}
@group(2) @binding(0) var<uniform> reef:AquariumCoralUniform;
@group(2) @binding(1) var flow:texture_2d<f32>;
@group(2) @binding(2) var linear_repeat:sampler;

fn skin(uv:vec2f,kind:f32)->vec3f {
    let y=2.*uv.y-1.;
    let x=uv.x;
    let ink=vec3f(0.005,0.008,0.021);
    var rgb=vec3f(1.,0.21,0.009);
    if kind<8.5 {
        let band=min(abs(x-0.12+0.023*y)-0.042,
            min(abs(x-0.424-0.052*y*y+0.026*y)-0.069,abs(x-0.727-0.047*y*y)-0.061));
        rgb=mix(rgb,ink,1.-smoothstep(0.019,0.032,band));
        rgb=mix(rgb,vec3f(0.86,0.95,1.),1.-smoothstep(-0.01,0.008,band));
    }else if kind<9.5 {
        let stripe=abs(uv.y-0.51+0.37*sin(x*2.94))-0.088;
        let island=length((uv-vec2f(0.43,0.47))*vec2f(0.93,0.74))-0.22;
        let marking=min(stripe,island);
        let blue=vec3f(0.015,0.23,0.97);
        rgb=mix(blue,ink,1.-smoothstep(-0.008,0.016,marking));
        rgb=mix(rgb,blue,1.-smoothstep(0.093,0.113,length((uv-vec2f(0.46,0.5))*vec2f(0.93,0.8))));
        rgb=mix(rgb,vec3f(1.,0.68,0.018),1.-smoothstep(0.,0.025,x-0.21+abs(y)*0.21));
    }else{
        let rib=abs(fract((x+0.12*y)*11.)-0.5);
        rgb=mix(vec3f(1.,0.62,0.035),vec3f(1.,0.96,0.7),smoothstep(0.27,0.48,rib));
        rgb=mix(rgb,ink,1.-smoothstep(0.053,0.071,abs(x-0.814-0.098*y)));
        let spot=length((uv-vec2f(0.36,0.21))*vec2f(1.,0.68));
        rgb=mix(rgb,vec3f(1.),1.-smoothstep(0.096,0.106,spot));
        rgb=mix(rgb,ink,1.-smoothstep(0.073,0.083,spot));
    }
    let facing=sqrt(max(0.,1.-y*y));
    rgb*=0.18+0.83*facing-0.17*y;
    let shine=1.-smoothstep(0.,0.23,abs(y+0.51));
    return rgb+vec3f(0.18,0.26,0.27)*shine*shine*sin(x*3.14);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4f {
    let p=in.world.xy;
    if dot(p,p)<reef.style.z {discard;}
    let kind=reef.params.x;
    let t=reef.params.z;
    let day=reef.params.y;
    let night=reef.style.w;
    var pigment=in.ink.rgb;
    if kind>7.5 && pigment.r<0. {pigment=skin(in.uv,kind);}
    var rgb=pigment*reef.tint.rgb;
    var alpha=in.ink.a;
    if kind<0.5 {
        return vec4f(rgb,alpha);
    }
    let q=p*vec2f(0.0021,0.0038);
    let drift=textureSampleLevel(flow,linear_repeat,q-vec2f(t*0.016,0.005*t),0.);
    if kind<1.5 {
        let haze=smoothstep(-240.,-36.,p.y);
        let ray=textureSampleLevel(flow,linear_repeat,vec2f(p.x*0.0017-0.005*t,0.00053*p.y+0.004*t),0.).g;
        rgb=mix(reef.haze.rgb*0.64,rgb,0.43+0.19*haze);
        rgb+=vec3f(0.002,0.087,0.108)*haze*(0.23+0.47*drift.b+0.83*ray*ray)*day;
    }else if kind>4.5 && kind<6.5 {
        rgb=pigment*vec3f(0.69,0.93,1.)*(0.84+night*0.48);
        if kind<5.5 {alpha*=0.64+0.35*night;}
    }else{
        let lit=textureSampleLevel(flow,linear_repeat,q*1.34+drift.gb*0.053+vec2f(0.,0.017*t),0.);
        let light=0.76+0.32*drift.b+0.33*lit.r+0.14*reef.style.x;
        rgb*=light;
        if kind>3.5 && kind<4.5 {
            rgb+=pigment*vec3f(0.33,0.57,0.82)*night*(0.7+0.23*drift.g);
        }
        if kind>6.5 {
            rgb+=pigment*night*0.13;
        }
        rgb+=vec3f(0.,0.009,0.017)*(1.-night*0.72);
    }
    return vec4f(rgb,alpha);
}
