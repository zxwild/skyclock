struct Light { tint: vec4f, horizon: vec4f, sun: vec4f, air: vec4f };
@group(2) @binding(0) var<uniform> light: Light;

@fragment
fn fragment(@location(2) uv: vec2f) -> @location(0) vec4f {
    let t = light.sun.x;
    let v = uv.y;
    let width = 0.26 + 0.19 * v * v;
    let u = (uv.x - 0.5 + 0.035 * sin(v * 4.8) + 0.014 * sin(t * 2.0 + v * 14.0)) / width;
    let lane = sin(u * 21.0 + 0.35 * sin(u * 42.0));
    let rush = sin(v * (21.0 - 6.0 * v) - 12.0 * t + lane * 2.6);
    let froth = smoothstep(0.82, 0.97, v + 0.04 * lane + rush * 0.047);
    let alpha = 1.0 - smoothstep(0.81, 1.0, abs(u) + 0.07 * lane - froth * 0.21);
    let shine = clamp(0.40 + lane * 0.22 + rush * 0.15 + froth * 0.8, 0.0, 1.0);
    let water = mix(vec3f(0.028, 0.42, 0.54), vec3f(0.84, 1.0, 0.96), shine);
    return vec4f(water * (light.tint.rgb * 0.82 + vec3f(0.045, 0.10, 0.16)), alpha * (0.87 + froth * 0.13));
}
