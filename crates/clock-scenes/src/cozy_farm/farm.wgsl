// Each moving part shares the sky, field wind and time of day.
struct VertexOutput {
    @location(2) uv: vec2f,
    @location(4) ink: vec4f,
}
struct Sky {
    zenith: vec4f, horizon: vec4f, glow: vec4f,
    sun: vec4f, moon: vec4f, atmosphere: vec4f,
}
@group(2) @binding(0) var<uniform> sky: Sky;
@group(2) @binding(1) var<uniform> surface: vec4f;
@group(2) @binding(2) var tile: texture_2d<f32>;
@group(2) @binding(3) var linear_sampler: sampler;
// Sun direction, morning and evening weights, lantern intensity.
@group(2) @binding(4) var<uniform> light: vec4f;
@group(2) @binding(5) var leaves: texture_2d<f32>;
@group(2) @binding(6) var brush_sampler: sampler;
// Rotor phase, celebration age, stillness and rotor height.
@group(2) @binding(7) var<uniform> wind: vec4f;
fn noise(p:vec2f)->vec2f{
    return textureSample(tile,linear_sampler,p).rg;
}
fn sunlit()->vec3f {
    let gold=vec3f(1.)+vec3f(0.36,-0.15,-0.42)*light.y+vec3f(0.55,-0.33,-0.64)*light.z;
    return mix(vec3f(0.06,0.116,0.255),gold,sky.sun.w);
}

fn sky_color(uv:vec2f)->vec3f {
    let t=sky.moon.w;
    let p=uv*vec2f(2.4,1.15)-vec2f(t*0.0019,0.);
    let cloud=noise(p).r;
    let detail=noise(p*vec2f(2.8,3.8)+cloud*0.08).r;
    let mass=smoothstep(0.52,0.69,0.71*cloud+0.29*detail);
    let top=smoothstep(0.28,0.69,noise(p+vec2f(0.,0.033)).r+0.27*detail-0.16);
    let tint=mix(sky.glow.rgb,vec3f(1.),sky.sun.w*0.55);
    var col=mix(sky.zenith.rgb,sky.horizon.rgb,smoothstep(-0.04,1.23,uv.y));
    let grey=mix(vec3f(0.21,0.36,0.62),tint,0.48);
    let cumulus=mix(tint,grey,top);
    col=mix(col,cumulus,mass*(0.043+0.88*sky.sun.w)*smoothstep(0.,0.48,uv.y));
    let aspect=vec2f(1920./434.,1.);
    let ds=length((uv-sky.sun.xy)*aspect);
    let dm=length((uv-sky.moon.xy)*aspect);
    col+=sky.glow.rgb*smoothstep(-0.14,0.1,sky.sun.z)*(0.32/(1.+ds*ds*9.)+0.75/(1.+ds*ds*210.));
    col+=vec3f(0.12,0.18,0.31)*smoothstep(-0.14,0.18,sky.moon.z)/(1.+dm*dm*118.);
    let grid=uv*aspect*31.;
    let star=noise((floor(grid)+0.5)/256.).g;
    let center=0.16+0.68*fract(star*vec2f(31.27,73.14));
    let disc=1.-smoothstep(0.,0.11,length(fract(grid)-center));
    col+=smoothstep(0.86,1.,star)*disc*(1.-uv.y)*(1.-sky.sun.w);
    return col;
}

// Sample the soft channel off the tile axes. Keep timber grain and fine
// speckles out of the distant slopes, including the height of the haze.
fn relief(p:vec2f)->f32{
    return noise(vec2f(0.8*p.x-0.6*p.y,0.6*p.x+0.8*p.y)).r;
}
fn hills(p:vec2f,ink:vec3f)->vec3f{
    let fold=relief(p*0.0021);
    // Break up the sunlit ridges with small facets, keeping distant haze.
    let ridge=relief(p*0.009+fold*0.055);
    let facet=smoothstep(0.43,0.56,ridge+0.42*(fold-0.5));
    let passage=relief(p*vec2f(0.00058,0.00086)-vec2f(0.004*sky.moon.w,0.));
    let mist=smoothstep(-145.,68.,p.y+fold*27.);
    let col=ink*sunlit()*(0.74+0.38*fold+0.15*facet)*(0.69+passage*0.53);
    return mix(col,sky.horizon.rgb,mist*(0.34+light.y*0.47));
}

// One tapered stem per staggered cell. Sample the cell center so the
// lean, height and brightness stay fixed while the tip moves in the wind.
fn stem(p:vec2f,bend:f32)->f32{
    let grid=vec2f(p.x*0.38,p.y*0.19+p.x*0.047);
    let cell=grid+vec2f(floor(grid.y)*0.618,0.);
    let seed=noise((floor(cell)+0.5)/256.).g;
    let local=fract(cell);
    let h=local.y+0.27*(fract(seed*43.)-0.5);
    let lean=fract(seed*17.)-0.5;
    let x=local.x-0.5-(0.47*lean+0.33*bend)*(h-0.27);
    let tip=1.-smoothstep(0.61,0.98,h);
    let body=1.-smoothstep(0.04,0.31,abs(x)+0.13*h);
    return (seed-0.5)*body*tip*smoothstep(0.,0.17,h);
}

// The road broadens towards the viewer. Grain on the ears changes from
// diffuse ochre to pale glints as the gust travels down the field.
fn crop(uv:vec2f)->vec4f{
    let p=vec2f((uv.x-0.5)*1920.,-100.-264.*uv.y);
    let s=surface.y;
    let x=p.x+surface.z;
    let t=sky.moon.w;
    let depth=surface.w-p.y;
    let u=clamp(depth/(364.+surface.w),0.,1.);
    // Broad changes in grass cover follow the land. Only individual
    // blades are elongated, with a little variation from one clump to the next.
    let roll=relief(p*vec2f(0.00155,0.0021));
    let clump=p+vec2f(13.,-9.)*(roll-0.5);
    let stubble=noise(vec2f(clump.x+0.42*clump.y,clump.y-0.42*clump.x)*0.011);
    let breeze=relief(clump*vec2f(0.0022,0.0031)-vec2f(t*0.041,0.));
    let front=wind.y-0.37-x*0.0017-u*0.32;
    let gust=(1.-smoothstep(0.,0.79,abs(front)))*smoothstep(0.,0.28,wind.y)*(1.-smoothstep(2.2,2.6,wind.y));
    let bend=(breeze-0.5+0.73*gust)*(1.-wind.z);
    let blades=p+vec2f(1.9*bend,0.)+vec2f(2.8,-1.6)*(roll-0.5);
    let straw=noise(blades*vec2f(0.0048,0.0024)).g;
    let gold=mix(vec3f(0.42,0.178,0.024),vec3f(1.,0.718,0.21),clamp(roll+0.31*bend,0.,1.));
    let tips=stem(p+vec2f(3.,-4.)*(roll-0.5),bend);
    let rough=(0.21+0.35*u)*(straw-0.5)+0.46*(stubble.r-0.5)+(0.39+0.86*u)*tips;
    let wave=smoothstep(0.12,0.66,bend+rough*0.4);
    let grass=vec3f(0.19,0.31,0.041)*(0.68+rough+0.64*roll);
    let meadow=smoothstep(-32.,11.,p.x-surface.z+s*304.+depth*0.36+roll*49.);
    var col=mix(gold*(0.92+rough)+vec3f(0.32,0.286,0.21)*wave,grass,meadow);
    let lane=(139.+134.*u-49.*sin(u*4.8))*s;
    let width=7.+u*(40.+57.*s);
    let offset=abs(x-lane+(stubble.r-0.5)*13.+u*rough*23.);
    let margin=offset/width;
    let verge=1.-smoothstep(0.,0.4,abs(margin-0.95));
    col=mix(col,grass*0.71,verge*smoothstep(0.,0.31,u));
    let wheel=1.-smoothstep(0.14,0.32,abs(margin-0.52));
    let road=smoothstep(-8.,5.,depth)*(1.-smoothstep(0.76,0.98,margin));
    let dirt=vec3f(0.63,0.409,0.196)*(0.9+0.8*(stubble.r-0.5)+0.31*stubble.g);
    col=mix(col,mix(grass,dirt,0.25+0.75*wheel),road);
    let shadow=relief(p*vec2f(0.00074,0.0011)-vec2f(t*0.003,0.));
    col*=0.64+0.36*smoothstep(0.26,0.54,shadow);
    col*=1.-0.31*u*u;
    // Foreshorten the shadows on the ground plane. Their direction reverses at noon.
    let mill=vec2(x/s-139.,depth/s);
    let barn=vec2((p.x-surface.z)/s+179.,depth/s-7.);
    let skew=vec2(65.*light.x,-11.)*(0.51+abs(light.x));
    let base=length((mill+skew)/vec2f(64.+abs(skew.x),17.+rough*10.));
    let yard=length((barn+skew*0.64)/vec2f(128.+abs(skew.x)*0.6,26.+rough*10.));
    col*=0.48+0.52*smoothstep(0.42,1.09,min(base,yard));
    let threshold=length((barn-vec2(-52.,6.))/vec2f(55.,22.));
    let spill=light.w*(1.-smoothstep(0.,1.,threshold))*(0.7+rough);
    let fade=smoothstep(0.,0.112,uv.y+0.09*(roll-0.5)+0.022*stubble.g);
    return vec4f(col*sunlit()+vec3f(0.46,0.173,0.023)*spill,fade);
}

@fragment
fn fragment(in:VertexOutput)->@location(0) vec4f{
    let uv=in.uv;
    let kind=surface.x;
    if kind<0.5 {return vec4f(sky_color(uv),1.);}
    if kind<1.5 {return vec4f(hills(uv,in.ink.rgb),in.ink.a);}
    if kind<2.5 {return crop(uv);}
    if kind>4.5 && kind<5.5 {
        let foliage=textureSample(leaves,brush_sampler,uv).rg;
        let lit=0.25+foliage.r+light.x*(uv.x-0.75)*0.95;
        return vec4f(in.ink.rgb*sunlit()*lit,foliage.g);
    }
    let grain=noise(uv*vec2f(0.019,-0.004));
    var col=in.ink.rgb*sunlit();
    if kind<4.5 {
        col*=0.63+0.57*grain.r+0.17*grain.g;
        if kind>3.5 {
            let v=uv-vec2f(-14.*light.x,wind.w-12.);
            let axis=vec2f(cos(wind.x),sin(wind.x));
            let q=vec2f(dot(v,axis),dot(v,vec2f(-axis.y,axis.x)));
            let blade=min(abs(q.x+sign(q.y)*10.),abs(q.y-sign(q.x)*10.));
            let shade=(1.-smoothstep(8.,15.,blade))*(1.-smoothstep(106.,119.,length(q)));
            col*=(1.+0.013*uv.x*light.x)*(1.-0.4*shade*sky.sun.w);
        }
    }else{
        col*=0.94+0.12*grain.g;
    }
    return vec4f(col,in.ink.a);
}
