struct VertexOutput {
    @location(0) world: vec4f,
    @location(2) uv: vec2f,
}
struct AquariumWaterUniform {
    shallow: vec4f, deep: vec4f, light: vec4f, surface: vec4f,
    params: vec4f, details: vec4f,
}
struct Sky {
    zenith:vec4f, horizon:vec4f, glow:vec4f,
    sun:vec4f, moon:vec4f, atmosphere:vec4f,
}
@group(2) @binding(0) var<uniform> water: AquariumWaterUniform;
@group(2) @binding(1) var flow: texture_2d<f32>;
@group(2) @binding(2) var linear_repeat: sampler;
@group(2) @binding(3) var<uniform> sky: Sky;

fn field(p:vec2f)->vec4f {
    return textureSampleLevel(flow,linear_repeat,p,0.);
}

fn sky_color(uv:vec2f)->vec3f {
    let aspect=vec2f(2000./226.,1.);
    let s=(uv-sky.sun.xy)*aspect;
    let m=(uv-sky.moon.xy)*aspect;
    let h=smoothstep(-0.15,0.91,uv.y);
    var rgb=mix(sky.zenith.rgb,sky.horizon.rgb,h);
    let q=uv*vec2f(2.7,1.1)-vec2f(0.003*sky.moon.w,0.);
    let cloud=field(q).b+field(q*1.46).g*0.28;
    rgb=mix(rgb,sky.glow.rgb,sky.atmosphere.z*smoothstep(0.75,1.13,cloud)*sky.sun.w);
    rgb+=sky.glow.rgb*smoothstep(-0.14,0.1,sky.sun.z)*(0.51/(1.+dot(s,s)*4.)+0.53/(1.+dot(s,s)*54.));
    rgb+=vec3f(0.13,0.23,0.39)*smoothstep(-0.14,0.1,sky.moon.z)/(1.+dot(m,m)*36.);
    if sky.sun.w<0.56 {
        let grid=uv*aspect*10.;
        let star=field((floor(grid)+0.5)/192.).a;
        let center=0.17+fract(star*vec2f(47.4,67.9))*0.66;
        rgb+=smoothstep(0.78,1.,star)*(1.-smoothstep(0.,0.083,length(fract(grid)-center)))
            *(1.-h)*(1.-smoothstep(0.,0.56,sky.sun.w))*sky.atmosphere.x;
    }
    return rgb;
}

@fragment
fn fragment(in:VertexOutput)->@location(0) vec4f {
    let p=in.world.xy;
    if dot(p,p)<water.details.w {discard;}
    if water.details.z>0.5 {return vec4f(sky_color(in.uv),1.);}
    let t=water.params.x;
    let day=water.params.y;
    let x=p.x;
    let light=water.details.y;
    let crest=170.+2.6*sin(x*0.028+1.26*t)+1.4*sin(x*0.068-2.1*t)+0.8*sin(x*0.129+t);
    let y=crest-p.y;
    if y<0. {discard;}
    let depth=clamp(y/390.,0.,1.);
    let toward=(x-light)/(540.+y);
    let q=vec2f(0.54*toward-0.004*t,y*0.00031+t*0.002);
    let wide=field(q).b;
    let narrow=field(q*vec2f(2.5,1.8)+wide*0.031).g;
    let shaft=smoothstep(0.47,0.97,wide*0.59+narrow*0.6);
    let glint=1./(1.+toward*toward*5.);
    var col=mix(water.shallow.rgb,water.deep.rgb,smoothstep(0.,1.,depth+0.07*(wide-0.5)));
    col*=0.76+0.24*wide+0.15*shaft;
    col+=water.light.rgb*(0.21+0.79*day)*(0.16*glint+0.15*shaft)*(1.-depth);
    // Receding ripples on the underside of the surface.
    if y<119. {
        let u=vec2f(x/(380.+y*4.),y/(32.+y));
        let a=field(u+vec2f(t*0.008,0.015*t));
        let b=field(u*vec2f(1.9,2.4)-vec2f(t*0.018,0.011*t)+a.b*0.058);
        let flare=smoothstep(0.59,0.88,a.g*0.59+b.g*0.58);
        let reflect=mix(col*0.62,water.surface.rgb,flare*0.83+0.17*b.r);
        col=mix(col,reflect,1.-smoothstep(9.,100.,y));
        col+=water.light.rgb*(0.13+glint*0.66)*flare*(1.-smoothstep(5.,76.,y));
        col=mix(col,water.surface.rgb,(1.-smoothstep(0.2,3.1,y))*0.81);
    }
    let wave=water.details.x;
    let front=abs(depth-(1.-wave)*1.28+wide*0.047);
    col+=vec3f(0.09,0.21,0.24)*wave*(1.-smoothstep(0.,0.19,front));
    return vec4f(col*(1.+water.params.w*0.21),1.);
}
