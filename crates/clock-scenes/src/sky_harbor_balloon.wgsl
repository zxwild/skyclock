struct VertexOutput {
    @location(2) uv: vec2<f32>,
}
struct SkyBalloonUniform {
    primary: vec4f, secondary: vec4f, trim: vec4f, flame: vec4f,
    params: vec4f, style: vec4f,
}
@group(2) @binding(0) var<uniform> cloth: SkyBalloonUniform;

fn band(x:f32, w:f32) -> f32 {
    return 1. - smoothstep(w, w+0.009, abs(x));
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4f {
    let uv=in.uv;
    let sun=cloth.params.x;
    let day=cloth.params.y;
    let mode=cloth.style.x;
    let lift=cloth.style.z;
    let tint=mix(vec3f(0.082,0.137,0.235),vec3f(1.,0.98,0.95),day);
    let x=2.*uv.x-1.;
    let y=2.*uv.y-1.;
    if mode>2.5 {
        // Duralumin panels, longitudinal stiffeners and inspection ports.
        let a=asin(clamp(y,-1.,1.));
        let facet=fract(a*4.2);
        let seam=band(facet-0.5,0.044);
        let seam2=band(fract(uv.x*14.)-0.5,0.038);
        let blue=band(y-0.24,0.156);
        let gold=band(abs(y-0.24)-0.16,0.025);
        let cap=smoothstep(0.93,0.95,abs(x));
        let base=mix(cloth.primary.rgb,cloth.secondary.rgb,max(blue,cap));
        let paint=mix(base,cloth.trim.rgb,max(gold,band(abs(x)-0.904,0.012)));
        let sky=0.3+0.65*(1.-smoothstep(-0.87,0.85,y));
        let shine=band(y+0.47+0.13*x*sun,0.09);
        let ports=band(y-0.24,0.049)*band(fract(uv.x*21.)-0.5,0.21)*band(x,0.68);
        var metal=paint*(sky+0.12*sun*x+0.056*facet)*(1.-0.19*seam-0.09*seam2);
        metal+=vec3f(0.22,0.22,0.18)*shine;
        return vec4f(metal*tint+cloth.flame.rgb*ports*(0.32+0.68*lift),1.);
    }
    // Equal-width fabric gores in angle space compress around the silhouette.
    let u=asin(clamp(x,-1.,1.))/3.14159+0.5;
    let gore=u*cloth.style.y;
    let v=uv.y;
    let seam=abs(fract(gore)-0.5)*2.;
    let stripe=step(1.,floor(gore)%2.);
    let arch=0.045*(1.-seam*seam);
    var field=mix(cloth.primary.rgb,cloth.secondary.rgb,stripe);
    if mode<0.5 {
        let belt=abs(v-0.42)-arch;
        field=mix(field,cloth.trim.rgb,band(belt,0.034));
        field=mix(field,cloth.secondary.rgb,band(abs(v-0.42)+seam*0.098,0.046));
    }else if mode<1.5 {
        field=mix(field,cloth.trim.rgb,band(v+0.14*seam-0.57,0.049));
    }else {
        field=mix(field,cloth.trim.rgb,band(v-0.58+0.23*stripe,0.095));
    }
    field=mix(field,cloth.trim.rgb,max(band(v-0.1,0.017),band(v-0.82,0.022)));
    let nz=sqrt(max(0.,1.-x*x));
    let form=clamp(0.33+0.47*nz+0.37*sun*x-0.56*y,0.15,1.2);
    let fold=1.-0.21*seam*seam-0.19*smoothstep(0.90,0.99,seam);
    let spec=1.-smoothstep(0.,0.5,length(vec2f(x-sun*0.57,y+0.53)));
    var color=(field*form*fold+spec*spec*0.19)*tint;
    let heat=lift*smoothstep(0.29,1.,v)*(0.21+0.79*nz)*fold;
    color+=cloth.flame.rgb*heat*(0.39+field*0.84);
    return vec4f(color,1.);
}
