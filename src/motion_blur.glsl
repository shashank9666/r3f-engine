#version 330 core
in vec2 uv; // sky.vert supplies NDC, not sampled UV
out vec4 color;
uniform sampler2D image;
uniform sampler2D depth_image;
uniform mat4 current_to_previous;
uniform vec2 size;
uniform float shutter;

float linear_depth(float d) {
    // Same clip planes as perspective Camera::vp.
    return 0.03 / max(1.0 - d * (1.0 - 0.03 / 3000.0), 0.00001);
}

void main() {
    vec2 p = uv * 0.5 + 0.5;
    color = texture(image, p);
    float depth = texture(depth_image, p).r;
    if (depth >= 0.999999) return; // No reliable sky velocity in this camera-only pass.
    vec4 previous = current_to_previous * vec4(uv, depth * 2.0 - 1.0, 1.0);
    if (previous.w <= 0.00001) return;
    vec2 motion = ((previous.xy / previous.w) * 0.5 + 0.5 - p) * shutter;
    float pixels = length(motion * size);
    if (pixels < 0.5) return;
    motion *= min(1.0, 16.0 / pixels);
    // The existing scene shaders emit display-encoded values. Decode for the
    // weighted average and re-encode once; this is not a new HDR stage.
    vec3 sum = pow(max(color.rgb, vec3(0.0)), vec3(2.2)) * 2.0;
    float weight = 2.0;
    float z = linear_depth(depth);
    for (int i = 1; i <= 6; ++i) {
        vec2 q = p + motion * (float(i) / 6.0);
        if (any(lessThan(q, vec2(0.0))) || any(greaterThan(q, vec2(1.0)))) continue;
        float d = texture(depth_image, q).r;
        if (d >= 0.999999 || abs(linear_depth(d) - z) > max(0.20, z * 0.08)) continue;
        sum += pow(max(texture(image, q).rgb, vec3(0.0)), vec3(2.2));
        weight += 1.0;
    }
    color.rgb = pow(sum / weight, vec3(1.0 / 2.2));
}
