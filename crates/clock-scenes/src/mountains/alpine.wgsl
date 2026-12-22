// Local drawing coordinates travel with the moving banks. No extra render targets.
struct Light { tint: vec4f, sky: vec4f, sun: vec4f, air: vec4f };
@group(2) @binding(0) var<uniform> l: Light;

fn grain(p: vec2f) -> f32 {
    let a = fract(p*vec2f(0.1031,0.1137));
    let b = a+dot(a,a.yx+33.33);
    return fract(b.x*b.y*9.3);
}

@fragment
fn fragment(@location(0) world: vec4f, @location(2) p: vec2f, @location(4) ink: vec4f) -> @location(0) vec4f {
    let t=l.sun.x;
    let day=l.sun.y;
    let sun=l.sun.z;
    let twilight=l.air.y+l.air.z;
    let kind=l.air.w;
    if kind < 0.5 {
        // The snow line catches the last sun while the valley has already cooled.
        let snow=smoothstep(0.26,0.73,ink.b);
        let high=smoothstep(20.0,196.0,world.y);
        let stripe=grain(floor(vec2f(p.x*0.42+p.y*0.21,p.y*0.12)));
        let stone=ink.rgb*l.tint.rgb*(0.91+stripe*0.15);
        let summit=ink.rgb*mix(vec3f(0.24,0.38,0.68),vec3f(1.0),day);
        let rose=mix(vec3f(1.),vec3f(1.,0.51,0.42),twilight);
        let blush=vec3f(0.66,0.11,0.044)*twilight+vec3f(0.85,0.49,0.04)*l.sun.w;
        let light=high*snow;
        let shade=1.0+sun*(ink.r-0.32)*0.34;
        let ice=mix(stone,summit*rose,light)+light*blush;
        let haze=0.54*(1.0-smoothstep(-125.0,112.0,world.y));
        return vec4f(mix(ice*shade,l.sky.rgb,haze),1.0);
    }
    if kind < 1.5 {
        // Simplified, broken reflection of the ridge line in the glacial lake.
        let v=clamp((-world.y-130.0)/205.0,0.0,1.0);
        let x=world.x;
        let ripple=sin(x*0.061+t*0.85+p.y*0.041);
        let wave=sin(p.y*1.18+t*1.7+ripple*2.7)+sin(p.y*0.71-t*1.9+sin(x*0.09+t)*2.0);
        let glint=smoothstep(1.62,2.0,wave);
        let deep=mix(vec3f(0.004,0.022,0.088),vec3f(0.007,0.395,0.465),day);
        let axis=mix(l.air.x,sun,day)*345.0;
        let path=max(0.0,1.0-abs(world.x-axis+wave*20.0)/(30.0+v*98.0));
        // Same local coordinates as the peaks mesh, independent of the viewport.
        let px=p.x+13.0*wave;
        let ridge=max(0.49-abs(px+475.)*0.0025,0.42-abs(px-504.)*0.0026);
        let mirror=1.0-smoothstep(ridge-0.08,ridge+0.05,v);
        let snow=smoothstep(0.14,0.29,v+0.023*wave);
        let reflection=mix(l.tint.rgb*vec3f(0.021,0.115,0.19),l.sky.rgb,snow);
        var color=mix(deep,l.sky.rgb,0.11+0.05*wave);
        color=mix(color,reflection,0.54*mirror);
        color+=mix(vec3f(0.59,0.78,1.0),vec3f(1.0,0.85,0.46),day)*(path*(0.16+glint*0.8)+glint*(0.035+day*0.15));
        return vec4f(color,1.);
    }
    if kind < 2.5 {
        let swish=sin(p.x*0.093+p.y*0.021+t*1.45);
        let needles=grain(floor(p*vec2f(0.57,0.76)));
        return vec4f(ink.rgb*l.tint.rgb*(0.96+0.15*needles+0.09*swish),1.);
    }
    if kind < 3.5 {
        // p is relative to the foot of the cascade.
        let x=p.x+sin(p.y*0.11+t*1.2)*1.3;
        let edge=abs(x)/(12.0+0.055*(140.0-p.y));
        let streams=sin(x*1.18+0.8*sin(x*0.71+t)+sin(p.y*0.058+t*4.0));
        let spray=smoothstep(0.20,0.91,sin(p.y*0.20+t*10.0+streams*3.0));
        let col=mix(vec3f(0.105,0.48,0.78),vec3f(0.93,1.0,1.0),0.47+0.27*streams+0.24*spray);
        return vec4f(col*l.tint.rgb,1.0-smoothstep(0.74,1.22,edge));
    }
    // A wisp of fog bounded by the mesh, carried by the prevailing wind.
    let drift=sin(p.x*0.023-t*0.48)+0.52*sin(p.x*0.048+t*0.37);
    let mist=1.0-smoothstep(0.0,1.0,abs(p.y*0.03+drift*0.33));
    return vec4f(mix(l.sky.rgb,l.tint.rgb,0.65),mist*(0.16+0.49*l.air.y+0.18*l.air.z));
}
