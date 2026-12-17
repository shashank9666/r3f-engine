#version 330 core
in vec2 uv;
uniform mat4 inv_vp;
uniform vec3 eye;
uniform int grid;
uniform int projection;
out vec4 result;
uniform float sky_brightness, cloud_cover, fog_density, sun_strength;
uniform vec3 sun, sun_tint;
uniform float sun_radius;
float hash2(vec2 v) {
    return fract(sin(dot(v,vec2(127.1,311.7))) * 43758.5453);
}
float cloud_noise(vec2 p) {
    vec2 i=floor(p), f=fract(p);
    f=f*f*(3.-2.*f);
    return mix(mix(hash2(i),hash2(i+vec2(1,0)),f.x),
        mix(hash2(i+vec2(0,1)),hash2(i+vec2(1,1)),f.x),f.y);
}
// DISPLAY_COLOR
void main() {
    vec4 world=inv_vp*vec4(uv,.96,1.);
    if (projection != 0) {
        vec3 p3 = world.xyz / world.w;
        vec2 p = projection <= 2 ? p3.xz : (projection <= 4 ? p3.xy : p3.zy);
        vec2 width = max(fwidth(p), vec2(.0005));
        vec2 line = abs(fract(p + .5) - .5) / width;
        vec2 major = abs(fract(p * .1 + .5) - .5) / (width * .1);
        float intensity = .085 * (1. - min(min(line.x,line.y),1.)) * (1. - smoothstep(.15,.8,max(width.x,width.y)));
        intensity += .09 * (1. - min(min(major.x,major.y),1.));
        vec3 rgb = vec3(.20,.24,.29) + (grid == 1 ? intensity : 0.);
        result = vec4(display_color(pow(rgb,vec3(2.2))), 1.);
        return;
    }
    vec3 rd=normalize(world.xyz/world.w-eye);
    vec3 sky=mix(vec3(.54,.67,.76),vec3(.14,.23,.35),smoothstep(-.05,.67,rd.y));
    if (cloud_cover > 0. && rd.y > .02) {
        vec2 p = rd.xz / (rd.y + .24) * 4.1 + vec2(4.8,8.6);
        float n = .56*cloud_noise(p) + .25*cloud_noise(p*2.13)
            + .125*cloud_noise(p*4.43) + .065*cloud_noise(p*8.75);
        float cloud = smoothstep(.78-cloud_cover*.51,.94-cloud_cover*.51,n)
            * smoothstep(.025,.19,rd.y);
        vec3 cloud_light = mix(vec3(.59,.66,.75),vec3(.97,.95,.87),smoothstep(.42,.72,n));
        sky = mix(sky,cloud_light,cloud*.94);
    }
    float direct = dot(rd,sun);
    if (sun_radius > 0.0 && sun.y>0.) {
        sky += sun_tint*pow(max(direct,0.),120.)*.24*sun_strength;
    }
    vec3 floorColor=mix(vec3(.47,.59,.69),vec3(.13,.18,.245),smoothstep(-.045,.79,-rd.y));
    float t=(-.68-eye.y)/min(rd.y,-.0001);
    vec2 p=eye.xz+rd.xz*t;
    vec2 width=max(fwidth(p),vec2(.0005));
    vec2 line=abs(fract(p-.5)-.5)/width;
    float strength=1.-min(min(line.x,line.y),1.);
    float fog=1.-smoothstep(12.,62.,length(p-eye.xz));
    if(grid==1 && t>0.) floorColor+=strength*fog*.083;
    vec3 rgb=mix(floorColor,sky,smoothstep(-.16,.08,rd.y));
    rgb+=vec3(.055,.042,.026)*pow(max(0.,1.-length(uv+vec2(.75,-.8))*.58),2.);
    rgb*=1.-.095*dot(uv,uv);
    float is_sky = smoothstep(-.16,.08,rd.y);
    vec3 linear_sky = pow(max(rgb, vec3(0.0)), vec3(2.2));
    linear_sky *= mix(1.0, sky_brightness, is_sky);
    if (sun_radius > 0.0 && sun.y > 0.0) {
        float pixel = max(fwidth(direct),0.000001);
        float disk = smoothstep(cos(sun_radius)-pixel, cos(sun_radius)+pixel, direct);
        linear_sky += sun_tint * disk * 8.0 * sun_strength;
    }
    if (fog_density > 0.) {
        float horizon = (1. - smoothstep(.0,.65,abs(rd.y))) * clamp(fog_density*25.,0.,.78);
        linear_sky = mix(linear_sky,vec3(.36,.49,.65)*sky_brightness,horizon);
    }
    result=vec4(display_color(linear_sky),1.);
}
