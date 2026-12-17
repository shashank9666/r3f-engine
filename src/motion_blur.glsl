#version 330 core
in vec2 uv; // fullscreen triangle NDC
out vec4 color;
uniform sampler2D image;
uniform sampler2D depth_image;
uniform mat4 current_to_previous;
uniform vec2 size;
uniform float shutter;
uniform vec2 bloom; // Intensity, exposed-linear threshold
uniform vec3 dof; // Strength, focus distance, in-focus transition width
uniform float ambient_occlusion;
uniform vec4 lens; // Grain, color fringe, sharpen, signed distortion
uniform int use_fxaa;
uniform vec4 post_screen_effects; // pixelation, scanlines, dot screen, tilt shift
uniform vec2 post_debug; // depth visualization, depth silhouette
// DISPLAY_COLOR

float linear_depth(float d) {
    return 0.03 / max(1.0 - d * (1.0 - 0.03 / 3000.0), 0.00001);
}
// POST_DEPTH

const vec3 LUMA = vec3(0.2126, 0.7152, 0.0722);
vec3 source(vec2 p) { return texture(image, p).rgb; }
float perceptual_luma(vec3 c) { return sqrt(clamp(dot(c, LUMA) * exposure, 0.0, 1.0)); }

vec3 blur_motion(vec2 p, vec3 center) {
    float depth = texture(depth_image, p).r;
    if (depth >= 0.999999) return center;
    vec4 previous = current_to_previous * vec4(p * 2.0 - 1.0, depth * 2.0 - 1.0, 1.0);
    if (previous.w <= 0.00001) return center;
    vec2 motion = ((previous.xy / previous.w) * 0.5 + 0.5 - p) * shutter;
    float pixels = length(motion * size);
    if (pixels < 0.5) return center;
    motion *= min(1.0, 16.0 / pixels);
    vec3 sum = center * 2.0;
    float weight = 2.0;
    float z = linear_depth(depth);
    for (int i = 1; i <= 6; ++i) {
        vec2 q = p + motion * (float(i) / 6.0);
        if (any(lessThan(q, vec2(0.0))) || any(greaterThan(q, vec2(1.0)))) continue;
        float d = texture(depth_image, q).r;
        if (d >= 0.999999 || abs(linear_depth(d) - z) > max(0.20, z * 0.08)) continue;
        sum += source(q);
        weight += 1.0;
    }
    return sum / weight;
}

vec3 highlight(vec3 c) {
    float energy = max(c.r,max(c.g,c.b));
    float value = energy * exposure;
    float knee = max(0.05,bloom.y*0.35);
    float soft = clamp(value-bloom.y+knee,0.0,2.0*knee);
    float contribution = max(value-bloom.y,soft*soft/(4.0*knee));
    return c * clamp(contribution / max(value,0.0001),0.0,1.0);
}

vec3 hdr_bloom(vec2 p) {
    // Two screen-space radii over the original linear HDR target.
    vec3 result = highlight(source(p)) * 0.06;
    vec2 step_size = vec2(max(5.0,size.y/115.0)) / size;
    for (int i=0; i<8; ++i) {
        float a = float(i) * 0.785398;
        vec2 d = vec2(cos(a),sin(a)) * step_size;
        result += highlight(source(p + d)) * 0.075;
        result += highlight(source(p + d*2.55)) * 0.0425;
    }
    return result * bloom.x;
}

vec3 fxaa(vec2 p, vec3 center) {
    vec2 px = 1.0 / size;
    float nw = perceptual_luma(source(p + px*vec2(-1.0,1.0)));
    float ne = perceptual_luma(source(p + px*vec2(1.0,1.0)));
    float sw = perceptual_luma(source(p + px*vec2(-1.0,-1.0)));
    float se = perceptual_luma(source(p + px*vec2(1.0,-1.0)));
    float m = perceptual_luma(center);
    float lo = min(m,min(min(nw,ne),min(sw,se)));
    float hi = max(m,max(max(nw,ne),max(sw,se)));
    if (hi-lo < max(0.04,0.13*hi)) return center;
    vec2 dir = vec2(-(nw+ne-sw-se), nw+sw-ne-se);
    float reduce = max((nw+ne+sw+se) * 0.03125, 0.0078125);
    dir = clamp(dir/(min(abs(dir.x),abs(dir.y))+reduce),vec2(-7.0),vec2(7.0))*px;
    vec3 a = (source(p-dir/6.0)+source(p+dir/6.0))*0.5;
    vec3 b = a*0.5+(source(p-dir*0.5)+source(p+dir*0.5))*0.25;
    float lum = perceptual_luma(b);
    return lum < lo || lum > hi ? a : b;
}

vec3 tilt_shift(vec2 p, vec3 center, float strength) {
    // In-focus stripe across the image center; no world-depth assumption.
    float band = smoothstep(0.12, 0.48, abs(p.y - 0.5));
    float radius = band * strength * clamp(size.y * 0.017, 6.0, 18.0);
    if (radius < 0.5) return center;
    vec3 sum = center * 2.0;
    for (int i = 0; i < 8; ++i) {
        vec2 q = p + POST_DEPTH_DIRS[i] * (radius / size);
        sum += source(q);
    }
    return sum * 0.1;
}

float depth_silhouette(vec2 p) {
    float z = linear_depth(texture(depth_image, p).r);
    float delta = 0.0;
    for (int i = 0; i < 8; i += 2) {
        vec2 q = p + POST_DEPTH_DIRS[i] / size;
        if (!post_depth_inside(q)) continue;
        float z2 = linear_depth(texture(depth_image, q).r);
        delta = max(delta, abs(z2 - z) / max(0.08, min(z2, z)));
    }
    return smoothstep(0.025, 0.14, delta);
}

vec3 print_screen(vec3 rgb, vec2 pixel, float amount) {
    // Rotate the dot lattice 45 degrees; radius tracks local darkness.
    vec2 lattice = vec2(pixel.x + pixel.y, pixel.y - pixel.x) / 8.5;
    float r = length(fract(lattice) - 0.5);
    float l = dot(rgb, LUMA);
    float ink_radius = sqrt(clamp(1.0 - l, 0.0, 1.0)) * 0.67;
    float ink = 1.0 - smoothstep(ink_radius - 0.09, ink_radius + 0.09, r);
    return mix(rgb, mix(vec3(0.92), vec3(0.06), ink), amount);
}

void main() {
    vec2 p = uv*0.5+0.5;
    vec2 pixel = p * size;
    if (post_screen_effects.x > 1.0) {
        float block = max(2.0, floor(post_screen_effects.x + 0.5));
        p = (floor(pixel / block) + 0.5) * block / size;
    }
    if (lens.w != 0.0) {
        vec2 q = p*2.0-1.0;
        float k = 0.09*lens.w;
        float crop = 1.0 + 2.0*max(k,0.0);
        p = 0.5 + 0.5*q*(1.0+k*dot(q,q))/crop;
    }
    p = clamp(p,vec2(0.0),vec2(1.0));
    vec3 rgb = source(p);
    if (use_fxaa != 0) rgb = fxaa(p,rgb);
    if (shutter > 0.0) rgb = blur_motion(p,rgb);
    if (dof.x > 0.0) rgb = post_dof(p,rgb,dof.x,dof.y,dof.z);
    if (ambient_occlusion > 0.0) rgb *= post_ao(p,ambient_occlusion);
    if (bloom.x > 0.0) rgb += hdr_bloom(p);
    if (post_screen_effects.w > 0.0) rgb = tilt_shift(p, rgb, post_screen_effects.w);
    if (lens.z > 0.0) {
        vec2 px = 1.0 / size;
        vec3 average = (source(p+vec2(px.x,0))+source(p-vec2(px.x,0))
                       +source(p+vec2(0,px.y))+source(p-vec2(0,px.y)))*0.25;
        rgb += clamp(source(p)-average,vec3(-0.24),vec3(0.24))*lens.z*0.85;
    }
    if (lens.y > 0.0) {
        vec2 offset = (p-0.5)*length(p-0.5)*lens.y*0.035;
        vec3 orig = source(p);
        rgb += vec3(source(p+offset).r-orig.r,0.0,source(p-offset).b-orig.b);
    }
    vec3 output_color = display_color(rgb);
    if (lens.x > 0.0) {
        float noise = fract(sin(dot(floor(gl_FragCoord.xy),vec2(12.9898,78.233))) * 43758.5453)-0.5;
        output_color += vec3(noise*(0.25+0.75*(1.0-dot(output_color,LUMA)))*lens.x*0.12);
    }
    if (post_screen_effects.y > 0.0) {
        float line = 0.5 + 0.5 * cos(pixel.y * 2.0943951);
        output_color *= 1.0 - 0.50 * post_screen_effects.y * line;
    }
    if (post_screen_effects.z > 0.0) {
        output_color = print_screen(output_color, pixel, post_screen_effects.z);
    }
    if (post_debug.y > 0.0) {
        output_color *= 1.0 - 0.83 * post_debug.y * depth_silhouette(p);
    }
    if (post_debug.x > 0.0) {
        float z = linear_depth(texture(depth_image, p).r);
        float value = 1.0 - clamp(log2(1.0 + z) / log2(301.0), 0.0, 1.0);
        output_color = mix(output_color, vec3(value), post_debug.x);
    }
    color=vec4(clamp(output_color,0.0,1.0),1.0);
}
