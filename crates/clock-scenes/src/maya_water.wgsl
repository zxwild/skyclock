// A shallow lagoon. Two intersecting wave trains break up the reflection of the sky.
struct Light { tint: vec4f, horizon: vec4f, sun: vec4f, air: vec4f };
@group(2) @binding(0) var<uniform> light: Light;

@fragment
fn fragment(@location(2) uv: vec2f, @location(0) world: vec4f) -> @location(0) vec4f {
    let t = light.sun.x;
    let day = light.sun.y;
    let u = uv.x;
    let v = 1.0 - uv.y;
    let waves = sin(139.0 * v + t * 1.9 + 1.9 * sin(u * 38.0 + t * 0.5))
              + sin(83.0 * v - t * 1.35 + sin(u * 57.0 - t));
    let caustic = smoothstep(1.54, 1.96, waves);
    let axis = mix(light.air.x, light.sun.z, day) * 345.0;
    let dx = (world.x - axis + 22.0 * waves) / (34.0 + 40.0 * v);
    let path = max(0.0, 1.0 - abs(dx));
    let glint = mix(vec3f(0.5, 0.86, 1.0), vec3f(1.0, 0.85, 0.46), day);
    let deep = mix(vec3f(0.003, 0.042, 0.082), vec3f(0.0, 0.32, 0.29), day);
    var col = mix(deep, light.horizon.rgb, clamp(0.42 - v * 0.4 + waves * 0.05, 0.0, 0.6));
    col += glint * (path * (0.11 + caustic * 0.75) + caustic * 0.115);
    let rings = length(vec2f((u - 0.77) * 5.6, v - 0.32));
    let ripple = abs(fract(rings * 5.0 - t * 0.79) - 0.5);
    col += vec3f(0.35, 0.95, 0.85) * (1.0 - smoothstep(0.0, 0.11, ripple)) * max(0.0, 0.48 - rings);
    return vec4f(col, 1.0);
}
