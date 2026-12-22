// One narrow strip above the forest floor, repeated at the foot of the waterfall.
struct Light { tint: vec4f, horizon: vec4f, sun: vec4f, air: vec4f };
@group(2) @binding(0) var<uniform> light: Light;

@fragment
fn fragment(@location(2) uv: vec2f) -> @location(0) vec4f {
    let x = uv.x * 23.0 - light.sun.x * 0.12;
    let y = uv.y * 2.0 - 1.0;
    let drift = sin(x + 1.7 * y) * 0.28 + sin(2.6 * x - y * 3.8 + light.sun.x * 0.53) * 0.12;
    let density = max(0.0, 1.0 - abs(y * 1.5 + drift));
    let fade = smoothstep(0.0, 0.15, min(uv.x, 1.0 - uv.x));
    return vec4f(mix(light.horizon.rgb, vec3f(0.67, 0.97, 0.94), 0.38), density * fade * light.air.y);
}
