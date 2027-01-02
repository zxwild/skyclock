// The sky, ground and vapour use the same small tile. No full-screen post pass.
struct VertexOutput {
    @location(2) uv: vec2f,
    @location(4) ink: vec4f,
}
struct Sky {
    zenith: vec4f, horizon: vec4f, glow: vec4f,
    sun: vec4f, moon: vec4f, atmosphere: vec4f,
}
@group(2) @binding(0) var<uniform> sky: Sky;
// Surface index, sun azimuth, launch light, correction light (ground: site scale).
@group(2) @binding(1) var<uniform> state: vec4f;
@group(2) @binding(2) var tile: texture_2d<f32>;
@group(2) @binding(3) var linear_sampler: sampler;
@group(2) @binding(4) var<uniform> geometry: vec4f;

fn weather(p: vec2f) -> vec2f {
    return textureSampleLevel(tile,linear_sampler,p,0.).rg;
}

// The lit rim and cooler underside follow the same moving cloud density.
fn sky_color(uv:vec2f) -> vec3f {
    let day=sky.sun.w;
    let drift=vec2f(sky.moon.w*0.0023,0.);
    let p=vec2f(uv.x*2.1+uv.y*0.29,uv.y*1.38)+drift;
    let cloud_data=weather(p);
    let mass=cloud_data.r;
    let fine=weather(p*vec2f(3.3,3.8)+mass*0.14-drift*0.65).r;
    let density=0.76*mass+0.24*fine;
    let height=smoothstep(0.02,0.99,uv.y);
    var col=mix(sky.zenith.rgb,sky.horizon.rgb,0.41*uv.y+0.59*height);
    let sun=(uv-sky.sun.xy)*vec2f(3.2,1.);
    let moon=(uv-sky.moon.xy)*vec2f(3.2,1.);
    let light=smoothstep(-0.14,0.16,sky.sun.z);
    let top=cloud_data.g;
    let rim=smoothstep(-0.055,0.14,density-top);
    let vapor=mix(vec3f(0.43,0.54,0.67),vec3f(1.,0.995,0.97),rim);
    let cloud=mix(sky.glow.rgb*0.85,vapor,smoothstep(0.04,0.53,sky.sun.z));
    let cover=smoothstep(0.525,0.68,density)*smoothstep(0.02,0.53,uv.y);
    col=mix(col,cloud,cover*(0.075+0.81*day));
    if day<1. {
        let dust=abs(uv.y-0.62+0.31*sin(uv.x*6.3-1.36)+0.26*(mass-0.5));
        let band=1.-smoothstep(0.,0.20,dust);
        let nebula=band*smoothstep(0.34,0.77,density)*(1.-day);
        col+=mix(vec3f(0.018,0.055,0.13),vec3f(0.098,0.06,0.135),fine)*nebula;
    }
    let ds=dot(sun,sun);
    col+=sky.glow.rgb*light*(0.22/(1.+ds*15.)+0.84/(1.+ds*325.));
    col+=vec3f(0.13,0.20,0.31)*smoothstep(-0.12,0.22,sky.moon.z)/(1.+dot(moon,moon)*235.);
    return col;
}

// Packed lateral normal, slope exposure, range index and skyline coverage.
fn foothills(uv:vec2f) -> vec4f {
    let ridge=textureSampleLevel(tile,linear_sampler,uv,0.);
    let near=min(1.,1.5*ridge.b);
    let forest=smoothstep(0.72,0.97,ridge.b);
    let facing=state.y*(ridge.r-0.5)+(ridge.g-0.50)*0.74;
    let sun=smoothstep(-0.27,0.36,facing);
    let rock=mix(mix(vec3f(0.12,0.174,0.239),vec3f(0.061,0.116,0.083),near),
                 vec3f(0.054,0.105,0.038),forest);
    let light=mix(vec3f(1.0,0.58,0.33),vec3f(1.),smoothstep(0.,0.6,sky.sun.z));
    let tint=rock*(0.38+sun*light+0.34*ridge.g);
    let air=mix(0.31,0.053,near)+0.14*smoothstep(0.39,0.96,uv.y)-0.15*forest;
    let lit=tint*mix(vec3f(0.045,0.081,0.16),vec3f(1.),sky.sun.w);
    return vec4f(mix(lit,sky.horizon.rgb,air),ridge.a);
}

// Project both shadows away from the sun on the foreshortened apron.
// The foreground stays anchored when the answering viewport changes.
fn site_light(p:vec2f) -> vec3f {
    let pad=(p-geometry.xy)/state.w-vec2f(0.,-31.);
    let hall=(p-geometry.zw)/state.w;
    let skew=state.y*(1.25+abs(state.y));
    let u=clamp(-pad.y/18.,0.,1.);
    let v=clamp(-hall.y/17.,0.,1.);
    let tower=abs(pad.x+86.+64.*skew*u)-42.+12.*u;
    let building=abs(hall.x+39.*skew*v)-143.+69.*v;
    let shade=min(max(tower,abs(pad.y+6.)-12.),max(building,abs(hall.y+6.)-11.));
    let shadow=1.-smoothstep(-2.,4.,shade);
    let pool=pad*vec2f(0.010,0.039);
    let entrance=hall*vec2f(0.012,0.052);
    let flood=vec3f(0.23,0.14,0.061)*(1.-smoothstep(0.,1.,dot(pool,pool)));
    let blue=vec3f(0.046,0.098,0.16)*(1.-smoothstep(0.,1.,dot(entrance,entrance)));
    let night=vec3f(0.038,0.072,0.152)+flood+blue;
    return mix(night,vec3f(1.)-shadow*vec3f(0.49,0.44,0.36),sky.sun.w)+flood*state.z*3.;
}

fn airfield(p:vec2f, ink:vec3f) -> vec3f {
    if p.y > -218. {
        return ink*mix(vec3f(0.04,0.08,0.14),vec3f(0.83),sky.sun.w)+sky.horizon.rgb*0.052;
    }
    let depth=clamp((-p.y-215.)/145.,0.,1.);
    let q=vec2f(p.x*0.81+p.y*0.58,p.y*0.81-p.x*0.58);
    let cover=weather(q*0.0025).r;
    let seam=weather(q*0.013+cover*0.058).r;
    var shade=0.71+0.50*cover+0.20*(seam-0.5);
    var base=ink;
    if ink.g>ink.r*1.13 && ink.g>ink.b*1.22 {
        // Extend the hardstands as the two sites move down into the verges.
        // Keep the launcher connected to the foreground fuel lines.
        let left=p.x<0.;
        let anchor=select(geometry.zw,geometry.xy,left);
        let local=(p-anchor)/state.w;
        let edge=select(-local.x-155.,local.x-136.,left)-0.5*local.y;
        if edge<0. && (left || local.y > -24.) {
            base=mix(vec3f(0.25,0.26,0.27),vec3f(0.53,0.41,0.19),smoothstep(-2.,-1.,edge));
        } else {
            let grass=weather(p*vec2f(0.0048,0.0026)+vec2f(0.012,-0.015)*cover).g;
            shade+=0.25*(cover-0.5)+0.25*(seam-0.5)+(0.12+depth*0.43)*(grass-0.5);
        }
    }
    var light=mix(vec3f(0.035,0.075,0.14),vec3f(1.),sky.sun.w);
    if abs(p.y-geometry.w+4.)<32. {light=site_light(p);}
    let reflection=sky.horizon.rgb*(0.009+0.043*(1.-depth));
    return base*light*shade+reflection;
}

fn vapor(uv:vec2f) -> vec4f {
    let q=2.*uv-1.;
    let drift=vec2f(sky.moon.w*0.047,sky.moon.w*0.037);
    let wisps=weather(q*0.26+drift).r;
    let eddy=weather(q*0.76+wisps*0.12-drift).r;
    let mask=1.-dot(q,q);
    let fog=smoothstep(0.,0.52,mask)*smoothstep(0.,1.26,mask+1.6*(wisps-0.5)+0.77*(eddy-0.5));
    let glow=vec3f(1.,0.46,0.12)*state.z*(1.-0.48*q.y);
    let color=mix(vec3f(0.12,0.21,0.34),vec3f(0.96,0.99,1.),sky.sun.w);
    return vec4f(color*(0.62+wisps*0.74)+glow,fog*(0.32+0.53*state.z+state.w*0.36));
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4f {
    let p=in.uv;
    if state.x<0.5 || state.x>4.5 {
        // The 3D clock is drawn by a later camera, without shared depth.
        let world=(p-0.5)*geometry.xy-vec2f(0.,geometry.z);
        if dot(world,world)<geometry.w {return vec4f(0.);}
        if state.x>4.5 {return foothills(p);}
        return vec4f(sky_color(p),1.);
    }
    if state.x<1.5 {return vec4f(airfield(p,in.ink.rgb),in.ink.a);}
    if state.x<2.5 {return vapor(p);}
    let pad=state.x<3.5;
    let side=clamp(p.x/128.,-1.,1.);
    let flood=1.-smoothstep(0.,98.,abs(p.x));
    let foot=1.-smoothstep(0.,254.,p.y);
    let spot=select(vec3f(0.11,0.19,0.29)*flood,vec3f(0.66,0.46,0.23)*flood*foot,pad);
    let night=vec3f(0.11,0.18,0.29)+spot;
    let lamp=1.-smoothstep(0.,52.,abs(p.x+84.));
    let glint=select(0.,lamp*0.18+flood*0.16,pad)*(1.-sky.sun.w);
    let warm=mix(vec3f(1.14,0.78,0.60),vec3f(1.),smoothstep(0.,0.5,sky.sun.z));
    let day=warm*(0.96+state.y*side*0.26);
    let ignition=(1.-smoothstep(0.,165.,p.y))*state.z;
    let hold=(1.-smoothstep(0.,80.,length(p-vec2f(-65.,112.))))*state.w;
    let shade=in.ink.rgb*(mix(night,day,sky.sun.w)+glint)+ignition*vec3f(0.37,0.13,0.03)+hold*vec3f(0.50,0.19,0.03);
    return vec4f(shade,in.ink.a);
}
