// Local coordinates keep the rock strata and grain attached during a panel slide.
struct DesertReliefUniform { tint: vec4f, haze: vec4f, params: vec4f };
@group(2) @binding(0) var<uniform> rock: DesertReliefUniform;

fn hash21(p: vec2f) -> f32 {
    var q = fract(p * vec2f(0.1031,0.1193));
    q += dot(q, q.yx + 33.33);
    return fract(q.x*q.y*9.71);
}

fn noise(p: vec2f) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f*f*(3.0-2.0*f);
    return mix(mix(hash21(i),hash21(i+vec2f(1.,0.)),u.x),
               mix(hash21(i+vec2f(0.,1.)),hash21(i+1.),u.x),u.y);
}

@fragment
fn fragment(@location(2) p: vec2f, @location(4) ink: vec4f) -> @location(0) vec4f {
    let grit = hash21(floor(p*1.22));
    let day = rock.params.y;
    let base = ink.rgb * rock.tint.rgb;
    let sky = vec3f(0.004,0.009,0.020)*(1.0-day);
    let grain = 0.83+0.34*grit;
    let strata = noise(p*vec2f(0.075,0.63)+0.35*grit);
    if rock.params.x > 0.5 {
        // Light across vertical gullies and horizontal beds of softer stone.
        let bend = noise(p*0.055);
        let x = p.x + bend*8.0 + p.y*0.14;
        let gully = noise(vec2f(x*0.17,p.y*0.027));
        let slope = smoothstep(0.36,0.63,gully+0.21*(strata-0.5));
        let crags = base * (0.51+0.62*slope+0.48*strata) * grain;
        let fog = 0.18 + 0.45*(1.-smoothstep(-26.,128.,p.y+bend*21.)) + 0.12*rock.params.w;
        return vec4f(mix(crags+sky,rock.haze.rgb,fog),ink.a);
    }
    let dust = rock.haze.rgb*(0.011+0.019*rock.params.z);
    let detail = grain*(0.81+0.38*strata);
    return vec4f(base*detail+sky+dust,ink.a);
}
