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
// Integer corner identities are shared by both cells touching a boundary.
float cloud_hash(ivec2 corner) {
    uvec2 bits = uvec2(corner);
    uint h = bits.x * 0x9e3779b1u ^ bits.y * 0x85ebca77u ^ 0x68bc21ebu;
    h ^= h >> 16;
    h *= 0x7feb352du;
    h ^= h >> 15;
    h *= 0x846ca68bu;
    h ^= h >> 16;
    return float(h >> 8) * (1.0 / 16777216.0);
}
float cloud_noise(vec2 p) {
    ivec2 i = ivec2(floor(p));
    vec2 f = fract(p);
    // Quintic weights keep value and first two derivatives continuous at lattice edges.
    f = f*f*f*(f*(f*6.0-15.0)+10.0);
    return mix(mix(cloud_hash(i),cloud_hash(i+ivec2(1,0)),f.x),
        mix(cloud_hash(i+ivec2(0,1)),cloud_hash(i+ivec2(1,1)),f.x),f.y);
}
float cloud_detail(vec2 p, float footprint) {
    // Keep the mean when an octave falls below the pixel footprint.
    return mix(cloud_noise(p), .5, smoothstep(.24, .72, footprint));
}
float cloud_density(vec2 p, float footprint) {
    vec2 bend = vec2(cloud_noise(p*.57+vec2(4.4,-2.1)),
                     cloud_noise(p*.57+vec2(-3.3,5.9))) - .5;
    p += bend*.72;
    const mat2 rotate = mat2(.8,.6,-.6,.8);
    float density = .54*cloud_detail(p,footprint);
    p = rotate*p*2.06 + vec2(13.3,7.1);
    density += .25*cloud_detail(p,footprint*2.06);
    p = rotate*p*2.03 + vec2(-5.7,9.4);
    density += .125*cloud_detail(p,footprint*4.19);
    p = rotate*p*2.01 + vec2(4.9,-11.7);
    density += .06*cloud_detail(p,footprint*8.41);
    p = rotate*p*2.04 + vec2(-8.7,3.2);
    return density + .025*cloud_detail(p,footprint*17.16);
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
    // The bounded projection is continuous above the horizon and at zenith.
    // Take screen-space derivatives before the per-fragment altitude branch.
    vec2 cloud_uv = rd.xz / (max(rd.y,0.) + .24) * 4.4 + vec2(4.8,8.6);
    vec2 cloud_pixel = fwidth(cloud_uv);
    float cloud_footprint = max(cloud_pixel.x,cloud_pixel.y);
    if (cloud_cover > 0. && rd.y > .015) {
        float n = cloud_density(cloud_uv,cloud_footprint);
        float threshold = mix(.89,.34,clamp(cloud_cover,0.,1.));
        float feather = .15 + min(cloud_footprint*.20,.07);
        float optical = smoothstep(threshold,threshold+feather,n)
            * smoothstep(.015,.21,rd.y);
        float cloud = 1.0-exp(-3.05*optical);
        // One nearby density sample suggests soft sun-side highlights without
        // running a volumetric ray march in the native preview.
        vec2 sun_offset = sun.xz*.42;
        float light_edge = cloud_noise(cloud_uv) - cloud_noise(cloud_uv+sun_offset);
        float lit_cloud = clamp(.33 + (n-threshold)*1.45 + light_edge*.36,0.,1.);
        vec3 cloud_light = mix(vec3(.64,.69,.77),vec3(.99,.97,.92),lit_cloud);
        sky = mix(sky,cloud_light,cloud);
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
