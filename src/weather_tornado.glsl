// Analytic cinematic funnel. Inputs and distances use metres, ray is normalized,
// center is the ground anchor on XZ. RGB is premultiplied linear scene color.
vec4 tornado_along(vec3 eye, vec3 ray, float limit, float time, vec2 center, float strength) {
    float amount = clamp(strength, 0.0, 1.0);
    if (amount <= .001 || limit <= 0.0) return vec4(0.0);
    const float height = 65.0;
    const float radius = 28.0;
    vec2 offset = eye.xz - center;
    float a = dot(ray.xz,ray.xz);
    float b = dot(offset,ray.xz);
    float c = dot(offset,offset) - radius*radius;
    float near_t = 0.0;
    float far_t = limit;
    if (a > .0000001) {
        float discriminant = b*b - a*c;
        if (discriminant <= 0.0) return vec4(0.0);
        float s = sqrt(discriminant);
        near_t = max(near_t,(-b-s)/a);
        far_t = min(far_t,(-b+s)/a);
    } else if (c >= 0.0) {
        return vec4(0.0);
    }
    if (abs(ray.y) > .000001) {
        float ground_t = -eye.y/ray.y;
        float top_t = (height-eye.y)/ray.y;
        near_t = max(near_t,min(ground_t,top_t));
        far_t = min(far_t,max(ground_t,top_t));
    } else if (eye.y <= 0.0 || eye.y >= height) {
        return vec4(0.0);
    }
    if (far_t <= near_t) return vec4(0.0);

    const int max_steps = 36;
    // A conservative cylinder limits work to the projected tornado bounds.
    // Short segments use fewer samples; the last sample never crosses a surface.
    int steps = int(clamp(ceil((far_t-near_t)/1.15), 1.0, float(max_steps)));
    float dt = (far_t-near_t)/float(steps);
    vec4 color = vec4(0.0);
    for (int i=0; i<max_steps; ++i) {
        if (i >= steps || color.a >= .985) break;
        vec3 p = eye + (near_t + (float(i)+.5)*dt)*ray;
        float h = clamp(p.y/height,0.0,1.0);
        // Tilts away from the foot; asymmetry gently precesses along the funnel.
        vec2 lean = h*h*vec2(5.1,-4.4) + h*vec2(
            sin(h*7.0-time*.39)-sin(-time*.39),
            cos(h*6.2-time*.43)-cos(-time*.43))*1.75;
        vec2 q = p.xz-center-lean;
        float d = length(q);
        // Angular phase is only used at integer multiples, so there is no seam
        // at the wrap. Guard the singular center when looking straight down.
        float angle = d > .0001 ? atan(q.y,q.x) : 0.0;
        float phase = angle + h*5.4 - time*(1.62-.59*h);
        float band = sin(phase*3.0 + sin(h*27.0-time*.63));
        float braid = sin(phase*6.0-h*12.0+d*.77);
        float filament = sin(phase*9.0+h*20.5+d*.39);
        float contour = .65*band+.25*braid+.10*filament;
        float funnel_r = mix(1.32+10.2*pow(h,1.54),2.12+12.4*pow(h,1.54),amount);
        float shell_r = funnel_r*(1.0+.20*contour);
        float shell = 1.0-smoothstep(shell_r*.81,shell_r*1.13,d);
        float core = mix(.64,1.0,smoothstep(.19,.58,d/max(shell_r,.001)));
        float vapor = clamp(.66+.24*band+.12*braid+.08*filament,.16,1.0);
        float fade = smoothstep(0.0,.022,h)*(1.0-smoothstep(.71,1.0,h));

        // Local dust skirt roots the condensation funnel to the ground plane.
        float dust_r = mix(2.7,5.8,amount)*(1.0+.22*sin(3.0*angle-time*2.25));
        float dust = (1.0-smoothstep(dust_r*.32,dust_r,d))
            * smoothstep(0.0,.35,p.y)*(1.0-smoothstep(.8,5.7,p.y));
        float condensed = shell*core*vapor*fade;
        float extinction = amount*(.67*condensed + .51*dust);
        float alpha = 1.0-exp(-dt*extinction);
        float light = clamp(.47+.25*band+.10*braid+.17*h,.12,1.0);
        vec3 gray = mix(vec3(.105,.126,.158),vec3(.39,.45,.55),light);
        vec3 dust_color = mix(vec3(.14,.104,.077),vec3(.37,.28,.192),light);
        vec3 sample_rgb = mix(gray,dust_color,dust/(dust+condensed+.001));
        color.rgb += (1.0-color.a)*sample_rgb*alpha;
        color.a += (1.0-color.a)*alpha;
    }
    return color;
}
