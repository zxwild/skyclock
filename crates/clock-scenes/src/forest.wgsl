// All surfaces share one clock, one direction of light and the same wind.
struct VertexOutput {
    @location(0) world: vec4f,
    @location(2) uv: vec2f,
    @location(4) ink: vec4f,
}
struct Sky {
    zenith:vec4f, horizon:vec4f, glow:vec4f,
    sun:vec4f, moon:vec4f, atmosphere:vec4f,
}
@group(2) @binding(0) var<uniform> sky: Sky;
@group(2) @binding(1) var<uniform> scene: vec4f;
@group(2) @binding(2) var tile: texture_2d<f32>;
@group(2) @binding(3) var repeat_sampler: sampler;
// Solar azimuth, morning, evening and night weights.
@group(2) @binding(4) var<uniform> light: vec4f;
@group(2) @binding(5) var plants: texture_2d<f32>;
@group(2) @binding(6) var brush_sampler: sampler;
@group(2) @binding(7) var<uniform> ripple: vec4f;

// Linear woodland light and the area safely covered by the 3D dial.
@group(2) @binding(8) var<uniform> cover: vec4f;

// These generated textures have only a base level. Explicit LOD permits
// early exits in non-uniform control flow on WebGL as well as WebGPU.
fn field(p:vec2f)->vec2f {
    return textureSampleLevel(tile,repeat_sampler,p,0.).rg;
}
fn air()->vec3f {
    return mix(sky.horizon.rgb,sky.glow.rgb,0.15+0.23*(light.y+light.z));
}
fn sky_color(uv:vec2f)->vec3f {
    let t=sky.moon.w;
    let aspect=vec2f(1920./532.,1.);
    let d=length((uv-sky.sun.xy)*aspect);
    let m=length((uv-sky.moon.xy)*aspect);
    let cloud=field(uv*vec2f(2.4,1.75)-vec2f(0.002*t,0.)).r;
    var col=mix(sky.zenith.rgb,air(),smoothstep(-0.12,0.76,uv.y+0.27*(cloud-0.5)));
    col+=vec3f(0.26,0.23,0.14)*smoothstep(0.53,0.85,cloud)*sky.sun.w;
    col+=sky.glow.rgb*smoothstep(-0.14,0.11,sky.sun.z)*(0.37/(1.+d*d*7.)+0.8/(1.+d*d*196.));
    col+=vec3f(0.16,0.24,0.43)*smoothstep(-0.14,0.16,sky.moon.z)/(1.+m*m*115.);
    // Thin lines of trunks on the opposite slope seen through the gaps.
    if uv.y>0.34 {
        let q=vec2f(uv.x*4.7+uv.y*0.029,uv.y*0.22);
        let distant=field(q).r;
        let stems=field(q*vec2f(2.3,0.15)+distant*0.015).g;
        let ridge=uv.y+0.19*(distant-0.5);
        let density=smoothstep(0.44,0.7,ridge);
        let thicket=smoothstep(0.72,0.95,ridge);
        let trees=0.12+0.25*smoothstep(0.56,0.83,stems);
        col=mix(col,vec3f(0.064,0.19,0.13)*cover.rgb,density*trees+0.4*thicket);
    }
    if light.w<0.001 {return col;}
    let grid=uv*aspect*24.;
    let star=field((floor(grid)+0.5)/256.).g;
    let center=0.15+0.7*fract(star*vec2f(36.27,97.14));
    let dot_mask=1.-smoothstep(0.,0.09,length(fract(grid)-center));
    return col+smoothstep(0.83,1.,star)*dot_mask*(1.-uv.y)*light.w;
}
fn sun_patch(p:vec2f)->f32 {
    let wind=vec2f(0.006,0.001)*sky.moon.w;
    let q=vec2f(p.x-light.x*0.5*p.y,p.y);
    let gap=field(q*vec2f(0.0012,0.0021)-wind).r;
    let leaves=field(q*vec2f(0.006,0.011)+wind).r;
    return smoothstep(0.4,0.69,gap*0.78+leaves*0.38-0.07);
}
// Radiance between the receding tree lines. Narrow streaks share a
// vanishing point with the sun, broad drift stays close to the ground.
fn haze(p:vec2f,base:vec3f,near:bool)->vec3f {
    let t=sky.moon.w;
    let d=field(p*vec2f(0.0008,0.0023)-vec2f(0.003*t,0.)).r;
    let low=1.-smoothstep(-133.,88.,p.y-81.*(d-0.5));
    let ray=(p.x-1920.*(sky.sun.x-0.5))/(510.-p.y);
    let slit=field(vec2f(ray*0.45,0.7+t*0.0019)).r;
    let shafts=smoothstep(0.48,0.8,slit)*sky.sun.w;
    let veil=select(0.37,0.047,near)+low*(0.19+0.37*light.y)+0.17*(d-0.5);
    let mist=mix(mix(air(),sky.zenith.rgb,0.26),vec3f(0.013,0.049,0.089),light.w);
    return mix(base,mist,clamp(veil,0.,0.88))+shafts*sky.glow.rgb*(0.16+0.25*light.y);
}
// Grain is sampled along the local arc length of a curved branch.
// A second, shorter scale breaks the ridges into plates of bark.
fn bark(input:VertexOutput,birch:bool)->vec3f {
    let u=input.uv.x;
    let v=input.uv.y;
    let x=(u-0.5)*input.ink.r*2.;
    let q=vec2f(x,v)+input.ink.g*91.;
    let bend=field(q*vec2f(0.005,0.0021)).r;
    let detail=field(q*vec2f(0.019,0.006)+bend*0.092);
    let grain=field(q*vec2f(0.049,0.005)+detail.r*0.087+bend*0.18);
    let ridge=smoothstep(0.29,0.6,grain.r);
    let dark=vec3f(0.041,0.021,0.015);
    var col=mix(dark,vec3f(0.23,0.146,0.071),ridge*detail.r*1.6);
    if birch {
        let knot=field(q*vec2f(0.008,0.059)+bend*0.09).r;
        col=mix(dark,vec3f(0.54,0.51,0.41),smoothstep(0.22,0.39,knot+0.38*(bend-0.5)+0.23*(detail.r-0.5)));
    }
    let p=input.world.xy;
    let moss=smoothstep(0.58,0.71,bend+0.38*(detail.r-0.5)+0.15*(grain.g-0.5)-0.00062*p.y);
    col=mix(col,vec3f(0.077,0.159,0.017)*(0.54+grain.g),moss);
    let side=1.-abs(2.*u-1.-0.43*light.x);
    let rim=smoothstep(0.84,1.,u)*(1.-smoothstep(0.,79.,-p.y));
    let spot=sun_patch(p);
    return col*(0.61+0.75*grain.g)*(0.31+0.79*max(0.,side)+0.91*rim)*(0.59+spot*1.11)*cover.rgb;
}
fn ring(p:vec2f,r:f32)->f32 {
    let d=abs(length(p*vec2f(1.,3.8))-r);
    return 1.-smoothstep(0.,3.7,d);
}
fn pond(p:vec2f,depth:f32)->vec3f {
    let t=sky.moon.w;
    let ripples=field(p*vec2f(0.0032,0.028)+vec2f(t*0.007,-t*0.039));
    let wave=field(p*vec2f(0.0017,0.014)+vec2f(-t*0.006,t*0.017)).r;
    let dx=(ripples.r+wave-1.)*(16.+depth*0.47);
    let root=(p.x-scene.z+dx)/scene.w;
    let channel=smoothstep(-33.,115.,root)*smoothstep(42.,270.,scene.y-p.x+dx);
    let light_strip=field(vec2f((p.x+dx)*0.0029,0.5)).r;
    let pool=vec3f(0.009,0.094,0.109)*cover.rgb;
    let sky_reflection=mix(pool,mix(air(),sky.zenith.rgb,0.53),0.013+0.76*smoothstep(0.27,0.94,light_strip));
    var col=mix(vec3f(0.032,0.069,0.036)*cover.rgb,sky_reflection,channel*(0.46+wave*0.56));
    let age=max(0.,ripple.z);
    let fall=p-vec2f(scene.z,-283.);
    let splash=ring(fall,fract(0.86*t)*48.)*(1.-fract(0.86*t));
    let leaf=p-ripple.xy;
    let wavefront=age*49.;
    let touch=(ring(leaf,wavefront)+0.61*ring(leaf,wavefront-15.))*smoothstep(0.,0.09,age)*(1.-smoothstep(0.31,1.42,age));
    let fleck=smoothstep(0.66,0.84,ripples.r+0.35*(wave-0.5));
    col*=0.36+0.64*smoothstep(0.,13.,depth);
    col+=vec3f(0.9,0.99,0.87)*(0.24+0.76*sky.sun.w)*(0.47*touch+0.51*splash+0.46*fleck);
    return col;
}
fn floor_color(p:vec2f)->vec4f {
    let wide=field(p*vec2f(0.0016,0.0044)).r;
    let tufts=field(p*vec2f(0.013,0.009)+wide*0.048);
    let depth=-p.y-265.+(wide-0.5)*30.+(tufts.r-0.5)*11.
        -48.*(1.-smoothstep(124.,287.,(scene.y-p.x)/scene.w))
        -52.*(1.-smoothstep(-95.,-27.,(p.x-scene.z)/scene.w));
    if depth>1.5 {return vec4f(pond(p,depth),1.);}
    let rough=0.57*tufts.r+0.43*tufts.g;
    let spots=sun_patch(p);
    var col=mix(vec3f(0.024,0.062,0.016),vec3f(0.36,0.44,0.057),wide*0.77+rough*0.31);
    let shadow=field(vec2f((p.x+light.x*p.y*1.66)*0.0013,p.y*0.00031)).r;
    col*=(0.43+rough)*(0.36+1.13*spots+shadow*0.28);
    col*=0.28+0.72*smoothstep(-16.,87.,p.x-scene.z+170.*scene.w);
    col=mix(col*cover.rgb,air(),(0.43+0.29*light.y)*smoothstep(-215.,-119.,p.y));
    col*=1.-0.63*smoothstep(-32.,1.,depth);
    if depth> -1.4 {col=mix(col,pond(p,max(0.,depth)),smoothstep(-1.4,1.5,depth));}
    // The clearing must be opaque by the bottom of the sky at y = -164.
    let edge=1.-smoothstep(-148.,-103.,p.y+15.-wide*18.-tufts.r*12.);
    return vec4f(col,edge);
}

@fragment
fn fragment(input:VertexOutput)->@location(0) vec4f {
    let p=input.world.xy;
    if dot(p,p)<cover.w {return vec4f(0.);}
    let kind=scene.x;
    let ink=input.ink;
    if kind==0. {return vec4f(sky_color(input.uv),1.);}
    if kind==5. {return floor_color(p);}
    if kind==10. {return vec4f(ink.rgb,ink.a*min(1.,light.w*1.25+ripple.w*0.54));}
    if kind==11. {
        let flow=field(input.uv*vec2f(0.043,0.009)+vec2f(0.,sky.moon.w*0.96));
        return vec4f(ink.rgb*(0.48+0.95*flow.r)*cover.rgb,ink.a*(0.3+flow.r*0.76));
    }
    var col=ink.rgb*cover.rgb;
    var alpha=ink.a;
    if kind==2. || kind==4. || kind==8. {
        var uv=input.uv;
        if kind==8. {
            let wind=field(p*0.002+vec2f(sky.moon.w*0.016,0.)).r;
            uv.x+=(wind-0.5)*0.009;
        }
        let brush=textureSampleLevel(plants,brush_sampler,uv,0.).rg;
        if brush.g<0.002 {return vec4f(0.);}
        col*=0.18+1.66*brush.r;
        alpha*=brush.g;
        if kind==8. {
            let sunlight=field(vec2f(p.x-light.x*0.46*p.y,p.y)*vec2f(0.0014,0.002)-vec2f(sky.moon.w*0.006,0.)).r;
            col*=0.54+0.88*smoothstep(0.31,0.69,sunlight);
            if uv.y>0.5 && uv.x<0.5 {
                alpha*=smoothstep(0.51,0.65,uv.y)*(1.-smoothstep(0.8,0.985,uv.y));
            }
        }
    }
    if kind<=4. {
        col=haze(p,col,kind>=3.);
        // Each stand disappears into its own low bank of mist, including
        // through the gaps in the bushes on a wide viewport.
        let base=select(-107.,-149.,kind>=3.);
        alpha*=smoothstep(base+3.,base+39.,p.y);
    }else if kind==6. || kind==7. {
        col=bark(input,kind==7.);
    }else if kind==9. {
        let grit=field(p*0.011);
        col*=(0.55+0.65*grit.r+0.31*grit.g)*(0.65+0.67*sun_patch(p));
    }else if kind==12. {
        col*=(0.93+0.2*field(p*vec2f(0.009,0.024)).g);
        col+=ink.rgb*light.w*vec3f(0.09,0.18,0.22);
    }
    if kind<=8. && p.y>31. {
        let body=select(sky.moon,sky.sun,sky.sun.z>0.);
        let source=vec2f(1920.*(body.x-0.5),368.-532.*body.y);
        let gap=1.-smoothstep(24.,127.,length(p-source));
        col+=mix(vec3f(0.045,0.097,0.18),sky.glow.rgb,sky.sun.w)*gap*gap*0.37;
        alpha*=1.-gap*gap*0.85;
    }
    return vec4f(col,alpha);
}
