// UVs are in local stonework units. Mortar stays locked to the moving temple.
struct Light { tint: vec4f, horizon: vec4f, sun: vec4f, air: vec4f };
@group(2) @binding(0) var<uniform> light: Light;

fn hash(p: vec2f) -> f32 {
    let v = fract(p * vec2f(0.1031, 0.11369));
    let q = v + dot(v, v.yx + 19.19);
    return fract(q.x * q.y * 3.17);
}

@fragment
fn fragment(@location(2) p: vec2f, @location(4) ink: vec4f) -> @location(0) vec4f {
    let day = light.sun.y;
    let sun = light.sun.z;
    let row = floor(p.y / 10.0);
    let grid = vec2f((p.x + row * 11.0) / 23.0, p.y / 10.0);
    let cell = floor(grid);
    let local = fract(grid);
    let seed = hash(cell);
    let grain = hash(floor(p * 0.53));
    let edge = min(local, 1.0 - local) * vec2f(23.0, 10.0);
    let joint = smoothstep(0.0, 1.15, min(edge.x, edge.y));
    let crack = abs(local.x - seed + 0.12 * abs(local.y - 0.6) + 0.07 * grain);
    let fissure = step(0.87, seed) * (1.0 - smoothstep(0.0, 0.043, crack));
    let damp = hash(floor(p * 0.12)) * 0.4 + 0.33 * grain + 0.31 * seed;
    let moss = smoothstep(0.67, 0.86, damp + 0.12 * (1.0 - smoothstep(0.0, 85.0, p.y)));
    let side = smoothstep(0.0, 32.0, p.x - 80.0 + 0.25 * p.y);
    let stair_shadow = 1.0 - smoothstep(0.0, 7.0, abs(abs(p.x - 6.0 * sun) - (48.0 - 0.14 * p.y)));
    let shade = (1.0 + 0.43 * side * sun * day) * (1.0 - 0.26 * stair_shadow);
    var stone = ink.rgb * (0.81 + seed * 0.25 + grain * 0.11) * (0.64 + 0.36 * joint - 0.34 * fissure);
    stone = mix(stone, vec3f(0.036, 0.19, 0.054), moss * 0.73);
    var color = stone * light.tint.rgb * shade;
    let jade = step(ink.r * 1.65, ink.g) * step(0.16, ink.b);
    let phase = clamp(light.sun.w * 1.8 - (1.0 - clamp(p.y / 240.0, 0.0, 1.0)) * 0.8, 0.0, 1.0);
    color += jade * (vec3f(0.018, 0.32, 0.23) * (1.0 - day) + vec3f(1.0, 0.67, 0.08) * phase);
    let fire = max(0.0, 1.0 - length(vec2f(abs(p.x) - 49.0, p.y - 225.0)) / 45.0);
    color += vec3f(0.82, 0.28, 0.038) * fire * fire * (1.0 - day) * (0.88 + 0.12 * sin(light.sun.x * 11.0));
    return vec4f(color, ink.a);
}
