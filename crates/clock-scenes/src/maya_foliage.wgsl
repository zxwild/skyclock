// Local leaf coordinates: x runs from stalk to tip, y from -1 to 1 across the blade.
struct Light { tint: vec4f, horizon: vec4f, sun: vec4f, air: vec4f };
@group(2) @binding(0) var<uniform> light: Light;

@fragment
fn fragment(@location(2) uv: vec2f, @location(4) ink: vec4f, @location(0) world: vec4f) -> @location(0) vec4f {
    let wind = sin(world.x * 0.022 + world.y * 0.035 + light.sun.x * 0.88);
    let y = abs(uv.y);
    let vein = abs(fract(uv.x * 8.0 - y * 0.96) - 0.5);
    let ribs = 1.0 - smoothstep(0.0, 0.12, vein);
    let ridge = 1.0 - smoothstep(0.0, 0.092, y);
    let wet = smoothstep(0.82, 1.0, wind) * smoothstep(0.6, 0.9, y);
    let shade = 0.78 + 0.23 * uv.y + 0.29 * uv.x + 0.16 * wind + ribs * 0.16;
    var leaf = ink.rgb * shade + vec3f(0.20, 0.36, 0.05) * ridge;
    leaf += vec3f(0.12, 0.25, 0.13) * wet * (0.54 + light.air.z);
    return vec4f(leaf * light.tint.rgb, ink.a);
}
