// Procedural sculpted desert sand dune WGSL shader:
// crisp sunlit ridge crest, wind-carved sand ripples on windward slope,
// leeward shadows in ochre by day and indigo by night,
// fine wind ripples in the foreground and optional sand mist.

struct DuneVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct DesertDuneUniform {
    sunlit_color: vec4<f32>,
    shadow_color: vec4<f32>,
    crest_rim_color: vec4<f32>,
    haze_color: vec4<f32>,
    // x = light azimuth [-1..1], y = daylight [0..1], z = elapsed_secs, w = light elevation
    params: vec4<f32>,
    // x = ridge_freq, y = ridge_phase, z = distance_haze [0..1], w = sand_mist_dim [0..1]
    contour: vec4<f32>,
    // x = morning weight, y = evening weight, z = celebration_boost, w = layer_depth
    accent: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> dune: DesertDuneUniform;

fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(123.34, 456.21));
    q += dot(q, q + 45.32);
    return fract(q.x * q.y);
}

@fragment
fn fragment(in: DuneVertexOutput) -> @location(0) vec4<f32> {
    let u = in.uv.x;
    let v = in.uv.y;
    let depth = dune.accent.w;
    let y = in.world_position.y;
    let x = (u - 0.5) * 1284.0;
    let p = u*6.2831853*dune.contour.x+dune.contour.y;
    let below = 1.0-v;
    // Carry each crest down a curved, steep slip face, then feather into the basin.
    let q = p-below*(4.6+0.60*sin(p+0.8)) + 3.7*below*below;
    let slope = cos(q)+0.46*cos(2.0*q+0.8);
    let azimuth = dune.params.x;
    let ridge = slope + 0.08 + 0.12*azimuth;
    let bank_light = smoothstep(-0.05,0.02+0.14*below,ridge);
    // As either light crosses the zenith, shallow slopes catch more light.
    let leeward = clamp(0.5 + (0.5-bank_light)*azimuth + (0.27-0.30*abs(slope))*dune.params.w, 0.0, 1.0);
    var light = mix(0.02+0.22*v,0.48+0.5*v,leeward);
    light -= 0.14*slope*azimuth + 0.14*sin(1.4*q+2.5*below);
    // Diffuse bounce light in the trough, strongest beneath the steepest bank.
    light += (1.-leeward)*0.27*smoothstep(0.22,0.49,below);
    let grain = hash21(floor(vec2f(x,y)*1.28));
    let warmth = dune.accent.x + dune.accent.y;
    var texture = 0.93+0.12*grain;
    if depth>2.5 {
        // The distance between ripples grows towards the camera. Two slightly
        // different wave trains produce broken ridges and branching troughs.
        let bend = 0.76*sin(x*0.029-y*0.025)+0.19*cos(x*0.11+y*0.06);
        let bank = y+0.18*x+12.0*sin(x*0.012+0.75*below)+2.1*bend;
        let phase = bank*(1.36+0.06*cos(x*0.008)) / (1.0+0.0011*abs(bank));
        let wave = sin(phase)+0.42*sin(phase*1.17+bend*1.8)+0.19*sin(phase*2.0);
        let mask = smoothstep(-0.55,1.0,0.62*bend+0.4*sin(x*0.014+y*0.047));
        texture += (0.038+0.11*mask)*wave*smoothstep(0.05,0.53,below);
        light = 0.28 + 0.45*v + 0.27*sin(x*0.015+y*0.038+0.32*bend) + 0.06*bend;
    }
    let tint = mix(dune.shadow_color.rgb,dune.sunlit_color.rgb,clamp(light,0.0,1.0));
    var col = tint * texture * (0.76+0.23*v+0.02*warmth);
    let sand = smoothstep(0.92,1.0,v);
    col = mix(col,dune.crest_rim_color.rgb,sand*(0.22+0.16*leeward));
    col = mix(col,dune.haze_color.rgb,dune.contour.z + 0.18*dune.contour.w);
    let spark = smoothstep(0.998,1.0,grain)*max(0.0,sin(u*230.0+dune.params.z*1.5));
    col += dune.crest_rim_color.rgb * (spark*0.35*dune.params.y + 0.1*dune.accent.z);
    return vec4f(col,1.0);
}
