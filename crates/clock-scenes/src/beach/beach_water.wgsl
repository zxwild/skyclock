// Bay seen from a low viewpoint. Front crests broaden as they reach the sand.
struct VertexOutput {
    @location(0) world: vec4f,
    @location(2) uv: vec2f,
}
struct BeachWaterUniform {
    zenith: vec4f, sky: vec4f, deep: vec4f, shallow: vec4f,
    bed: vec4f, light: vec4f, foam: vec4f, params: vec4f, extra: vec4f, coast: vec4f,
}
@group(2) @binding(0) var<uniform> sea: BeachWaterUniform;
@group(2) @binding(1) var flow: texture_2d<f32>;
@group(2) @binding(2) var repeat_linear: sampler;

fn wave(p:vec2f) -> vec3f {
    return textureSampleLevel(flow, repeat_linear, p, 0.).rgb;
}
fn falloff(x:f32) -> f32 {return 1./(1.+x*x);}

@fragment
fn fragment(in:VertexOutput) -> @location(0) vec4f {
    let p=in.world.xy;
    if dot(p,p)<sea.coast.w {discard;}
    let t=sea.params.x;
    let x=p.x;
    let day=sea.params.y;
    let u=x/sea.extra.x;
    let d=(38.-p.y)/360.;
    let base=p.y+241.-52.*u*u+7.*sin(7.*u+0.52)+5.*sin(14.*u);
    if base < -38. {discard;}
    let tide=1.25*t+0.91*sin(0.014*x);
    let shore=base+7.*sin(tide)+2.*sin(2.*tide+0.6);
    let reflection=x-sea.params.z;
    let path=falloff(reflection/(24.+106.*d));
    if shore < -4. {
        // A thin film of retreating water mirrors the sky just behind the foam.
        let wet=smoothstep(-38.,-14.,base+3.*sin(0.05*x));
        return vec4f(sea.sky.rgb*0.38+sea.light.rgb*path*0.48,0.49*wet);
    }

    let q=vec2f(x/(269.+341.*d),7.4*d/(0.63+d));
    let long=wave(q*0.65-vec2f(0.009,0.046)*t);
    let mid=wave(q*vec2f(1.6,1.9)+long.gb*0.089+vec2f(0.017,-0.083)*t);
    let fine=wave(q*vec2f(3.8,3.4)-mid.bg*0.056-vec2f(0.048,0.15)*t);
    let slope=0.41*long.g+0.35*mid.g+0.24*fine.g;
    let crest=smoothstep(0.57,0.78,slope);
    let sparkle=smoothstep(0.67,0.85,0.6*mid.g+0.4*fine.g);
    let depth=shore+24.*(long.b-0.5)+8.*(mid.b-0.5);
    var rgb=mix(sea.bed.rgb,sea.shallow.rgb,smoothstep(0.,94.,depth));
    rgb=mix(rgb,sea.deep.rgb,smoothstep(84.,233.,depth));
    rgb*=0.68+0.44*slope+0.18*long.b;
    let sky=mix(sea.sky.rgb,sea.zenith.rgb,0.25+0.55*d);
    rgb=mix(rgb,sky,(0.09+0.24*crest)*(1.-0.78*d));
    // Broken reflections below each headland, and beneath the hull.
    let offset=(slope-0.5)*(20.+86.*d);
    let cape=smoothstep(0.58,0.96,abs(u+offset/sea.extra.x))*(1.-smoothstep(0.16,0.48,d));
    rgb*=1.-cape*(0.69-0.5*mid.b);
    let lamp=falloff((x-sea.coast.x+offset)/(4.+18.*d));
    let windows=falloff((x-sea.coast.x+113.+offset)/60.);
    rgb+=vec3f(1.,0.49,0.12)*sea.extra.y*(lamp+0.32*windows)*(0.09+sparkle+crest)*(1.-smoothstep(0.21,0.67,d));
    let hull=(vec2f(x+offset-sea.coast.y,p.y-sea.params.w))/max(sea.coast.z,0.01);
    if hull.y<0. {
        let sail=1.-smoothstep(0.,6.,abs(hull.x)-32.-hull.y*0.33);
        rgb=mix(rgb,sea.foam.rgb,0.49*sail*(0.15+crest));
    }
    let glint=falloff((reflection+offset)/(17.+89.*d));
    rgb+=sea.light.rgb*(glint*(0.12+1.12*sparkle+0.26*crest)+0.058*sparkle)
        *(0.55+0.43*day+0.32*sea.extra.z)*(1.-smoothstep(0.68,0.82,d));
    rgb=mix(rgb,sea.sky.rgb,0.37*(1.-smoothstep(0.,0.058,d)));
    // A correction sends one quiet swell to the beach.
    let miss=sea.extra.w;
    let ring=abs(depth-216.*miss);
    rgb=mix(rgb,sea.foam.rgb,0.31*(1.-smoothstep(0.,14.,ring))*smoothstep(0.,0.24,miss));
    if shore<111. {
        let lace=wave(vec2f(0.008*x,shore*0.024)+mid.bg*0.079+vec2f(0.,0.035*t));
        let distance=shore+3.*(fine.g-0.5)+5.*(mid.g-0.5);
        let rim=1.-smoothstep(0.8,4.8,distance);
        let bubbles=(1.-smoothstep(1.,21.,distance))*(0.22+0.65*lace.r+0.42*mid.g);
        let breaker=distance-51.+9.*sin(tide+0.45)+19.*(long.b-0.5);
        let curl=(1.-smoothstep(0.,11.,abs(breaker+lace.g*8.)))*smoothstep(0.26,0.64,mid.b)*(0.37+0.75*lace.g+0.5*lace.r);
        rgb+=vec3f(0.024,0.049,0.036)*day*lace.r;
        rgb*=1.-0.22*(1.-smoothstep(0.,9.,abs(breaker+5.)));
        rgb=mix(rgb,sea.foam.rgb,clamp(max(rim,bubbles)+curl,0.,1.));
        return vec4f(rgb,smoothstep(-2.,0.,distance));
    }
    return vec4f(rgb,1.);
}
