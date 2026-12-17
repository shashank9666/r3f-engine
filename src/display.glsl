uniform float exposure;
uniform int tone_mapping;

vec3 display_color(vec3 linear) {
    vec3 x = max(vec3(0.0), linear * exposure);
    if (tone_mapping == 1) {
        // Real-time ACES-inspired fit, not an ACES color-management pipeline.
        x = clamp((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14), 0.0, 1.0);
    } else if (tone_mapping == 2) {
        // Neutral shoulder: leaves diffuse midtones and highlight hues intact.
        float peak = max(x.r, max(x.g, x.b));
        if (peak > 0.76) {
            float shoulder = 1.0 - 0.0576 / (peak - 0.52);
            x *= shoulder / peak;
        }
    }
    return pow(clamp(x, 0.0, 1.0), vec3(1.0 / 2.2));
}
