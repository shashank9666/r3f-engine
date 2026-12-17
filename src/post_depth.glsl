// Shared by the fullscreen composite. Inputs use normalized texture UV,
// the current perspective depth buffer and (for blur) linear scene RGB.
const vec2 POST_DEPTH_DIRS[8] = vec2[8](
    vec2(1., 0.), vec2(0.7071, 0.7071), vec2(0., 1.), vec2(-0.7071, 0.7071),
    vec2(-1., 0.), vec2(-0.7071, -0.7071), vec2(0., -1.), vec2(0.7071, -0.7071)
);

bool post_depth_inside(vec2 p) {
    vec2 half_texel = 0.5 / size;
    return all(greaterThanEqual(p, half_texel)) && all(lessThanEqual(p, 1.0 - half_texel));
}

vec3 post_dof(vec2 uv, vec3 original, float strength, float focus_distance, float focus_range) {
    if (strength <= 0.0) return original;
    float d = texture(depth_image, uv).r;
    if (d >= 0.999999) return original;
    float z = linear_depth(d);
    float range = max(focus_range, 0.03);
    float distance_from_focus = abs(z - focus_distance);
    float amount = smoothstep(0.2 * range, 1.2 * range, distance_from_focus);
    float radius = clamp(strength, 0.0, 1.0) * amount * min(13.0, size.y * 0.013);
    if (radius < 0.75) return original;

    vec3 sum = original * 2.0;
    float weight = 2.0;
    for (int i = 0; i < 8; ++i) {
        float ring = (i % 2 == 0) ? 0.52 : 1.0;
        vec2 q = uv + POST_DEPTH_DIRS[i] * (ring * radius) / size;
        if (!post_depth_inside(q)) continue;
        float sample_d = texture(depth_image, q).r;
        if (sample_d >= 0.999999) continue;
        float sample_z = linear_depth(sample_d);
        // Don't bleed sharply separated silhouettes or in-focus surfaces
        // into a defocused surface. This single-layer gather can't spill
        // foreground bokeh across an occluded background.
        float depth_tolerance = max(0.08 * z, max(0.06, range * 0.18));
        float w = 1.0 - smoothstep(depth_tolerance, depth_tolerance * 2.0, abs(sample_z - z));
        w *= smoothstep(0.15 * range, 0.80 * range, abs(sample_z - focus_distance));
        if (w <= 0.0) continue;
        sum += texture(image, q).rgb * w;
        weight += w;
    }
    return sum / weight;
}

float post_ao(vec2 uv, float intensity) {
    if (intensity <= 0.0) return 1.0;
    float depth = texture(depth_image, uv).r;
    // Derivatives must be taken before the per-pixel sky early-out. Predict
    // a local plane in depth-buffer space (perspective planes are affine).
    vec2 slope = vec2(dFdx(depth), dFdy(depth));
    if (depth >= 0.999999) return 1.0;
    float z = linear_depth(depth);
    float near_gate = max(0.015, z * 0.007);
    float range = max(0.18, z * 0.13);
    float radius = clamp(size.y * 0.009, 2.0, 10.0);

    // Very sharp derivatives usually come from a silhouette. Limit the
    // affine prediction there to preserve contact without a thick outline.
    float max_slope = (1.0 - depth) * 0.025;
    slope = clamp(slope, vec2(-max_slope), vec2(max_slope));
    float occluded = 0.0;
    for (int i = 0; i < 8; ++i) {
        float ring = (i % 2 == 0) ? 0.55 : 1.0;
        vec2 pixel_offset = POST_DEPTH_DIRS[i] * (ring * radius);
        vec2 q = uv + pixel_offset / size;
        if (!post_depth_inside(q)) continue;
        float sample_d = texture(depth_image, q).r;
        if (sample_d >= 0.999999) continue;
        float expected_depth = clamp(depth + dot(slope, pixel_offset), 0.0, 0.999999);
        float separation = linear_depth(expected_depth) - linear_depth(sample_d);
        float rise = smoothstep(near_gate, near_gate * 3.0, separation);
        float fall = 1.0 - smoothstep(range * 0.5, range, separation);
        occluded += rise * fall;
    }
    // Fixed denominator prevents missing taps darkening the screen edges.
    return 1.0 - 0.55 * clamp(intensity, 0.0, 1.0) * (occluded / 8.0);
}
