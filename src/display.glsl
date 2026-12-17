uniform float exposure;
uniform int tone_mapping;
uniform int apply_post;
uniform int linear_output;
uniform vec4 post_frame;
uniform vec3 post_vignette;
uniform vec2 post_grade;
uniform vec2 post_balance; // brightness, hue turns
uniform vec3 post_tint; // grayscale, sepia, gamma
uniform int post_color_depth;

vec3 display_color(vec3 linear) {
    if (linear_output == 1) return max(linear, vec3(0.0));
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
    vec3 color = pow(clamp(x, 0.0, 1.0), vec3(1.0 / 2.2));
    if (apply_post == 0) return color;
    float gray = dot(color, vec3(0.2126, 0.7152, 0.0722));
    color = mix(vec3(gray), color, post_grade.x);
    color = clamp((color - 0.5) * post_grade.y + 0.5 + post_balance.x, 0.0, 1.0);
    if (post_balance.y != 0.0) {
        float hi = max(color.r, max(color.g,color.b));
        float lo = min(color.r, min(color.g,color.b));
        float chroma = hi-lo;
        if (chroma > 0.00001) {
            float hue;
            if (hi == color.r) hue = (color.g-color.b)/chroma;
            else if (hi == color.g) hue = 2.0+(color.b-color.r)/chroma;
            else hue = 4.0+(color.r-color.g)/chroma;
            vec3 shifted = clamp(abs(fract(hue/6.0+post_balance.y+vec3(0.0,2.0/3.0,1.0/3.0))*6.0-3.0)-1.0,0.0,1.0);
            color = lo + chroma*shifted;
        }
    }
    if (post_tint.x > 0.0) {
        color = mix(color, vec3((color.r + color.g + color.b) / 3.0), post_tint.x);
    }
    if (post_tint.y > 0.0) {
        float luminance = dot(color, vec3(0.2126, 0.7152, 0.0722));
        vec3 tea = mix(vec3(0.032, 0.014, 0.004), vec3(1.0, 0.90, 0.70), luminance);
        color = mix(color, tea, post_tint.y);
    }
    if (post_tint.z != 1.0) color = pow(color, vec3(1.0 / post_tint.z));
    if (post_color_depth < 8) {
        float levels = exp2(float(post_color_depth)) - 1.0;
        color = floor(color * levels + 0.5) / levels;
    }
    vec2 screen = 2.0 * ((gl_FragCoord.xy - post_frame.xy) / post_frame.zw) - 1.0;
    float d = length(screen) * 0.70710678;
    float edge = smoothstep(post_vignette.y, post_vignette.y + post_vignette.z, d);
    return color * (1.0 - edge * post_vignette.x);
}
