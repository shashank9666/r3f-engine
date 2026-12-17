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
// A bounded field of seeded puff clusters. Like Drei Clouds, each cluster has
// a few overlapping soft silhouettes instead of treating the noise field as
// the silhouette. This analytic native variant needs no texture or network.
vec2 cloud_field(vec2 p, float footprint, float coverage, vec2 sun_dir) {
    ivec2 tile = ivec2(floor(p));
    vec2 loc = fract(p);
    float opacity = 0.;
    float sunlight = 0.;
    float feather = min(footprint * .82, .22);
    for (int y = -1; y <= 1; ++y) {
        for (int x = -1; x <= 1; ++x) {
            ivec2 cell = tile + ivec2(x,y);
            float chance = cloud_hash(cell);
            float population = smoothstep(chance-.10,chance+.10,mix(.02,1.,coverage));
            if (population < .001) continue;
            vec2 shift = vec2(cloud_hash(cell+ivec2(311,-718)),
                              cloud_hash(cell+ivec2(-29,101))) - .5;
            vec2 q = loc - (vec2(x,y) + .5 + shift*.86);
            if (abs(q.x) > 1.05 || abs(q.y) > 1.05) continue;
            float angle = (cloud_hash(cell+ivec2(104,77))-.5)*2.1;
            float c=cos(angle), sn=sin(angle);
            mat2 rotate=mat2(c,sn,-sn,c);
            float skew=cloud_hash(cell+ivec2(-173,-89));
            q=(rotate*q)*vec2(mix(.77,1.27,skew),mix(.82,1.18,1.-skew));
            vec2 local_sun=rotate*sun_dir;
            float thickness = 0.;
            float shading = 0.;
            for (int i=0; i<4; ++i) {
                float t = float(i) / 3.;
                float rnd = cloud_hash(cell+ivec2(97+i*71,481+i*37));
                vec2 center=vec2((t-.5)*mix(.40,.75,skew),(rnd-.5)*mix(.52,.77,skew));
                vec2 radius=vec2(.24+rnd*.12,.19+(1.-rnd)*.12)*mix(.86,1.23,coverage);
                vec2 d=(q-center)/radius;
                float d2=dot(d,d);
                // A compact, continuous radial profile has no square tile
                // cutoff. The distance field is softened by the pixel width.
                float puff=1.-smoothstep(.08,max(1.+feather*3.,.10),d2);
                thickness += puff;
                shading += puff * clamp(.62 + dot(d,local_sun)*.29 - puff*.18,.20,1.);
            }
            if (thickness > .001) {
                // Erode the silhouette slightly at two filtered texture scales.
                float fine=mix(cloud_noise(p*8.4),.5,smoothstep(.031,.11,footprint));
                float wisps=mix(cloud_noise(p*21.7+vec2(3.,-7.)),.5,
                    smoothstep(.012,.043,footprint));
                float body=max(thickness-(.30-fine*.22-wisps*.11),0.);
                float alpha=population*(1.-exp(-2.7*body));
                sunlight += (1.-opacity)*alpha*shading/max(thickness,.001);
                opacity += (1.-opacity)*alpha;
            }
        }
    }
    return vec2(opacity,sunlight/max(opacity,.001));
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
    // Each altitude layer has its own stable 3-D direction mapping and seed
    // offset. Screen-space derivatives are taken before branching.
    vec2 near_uv=rd.xz/(max(rd.y,0.)+.31)*2.9+vec2(4.8,8.6)+eye.xz*.009;
    vec2 high_uv=rd.xz/(max(rd.y,0.)+.47)*4.7+vec2(-16.8,31.2)+eye.xz*.004;
    near_uv += .72*(vec2(cloud_noise(near_uv*.46),cloud_noise(near_uv*.39+vec2(21.,22.)))-.5);
    high_uv += .58*(vec2(cloud_noise(high_uv*.41),cloud_noise(high_uv*.46+vec2(6.,27.)))-.5);
    vec2 near_pixel=fwidth(near_uv), high_pixel=fwidth(high_uv);
    if (cloud_cover > 0. && rd.y > .008) {
        float coverage=clamp(cloud_cover,0.,1.);
        vec2 sunlight=sun.xz/max(length(sun.xz),.001);
        vec2 high=cloud_field(high_uv,max(high_pixel.x,high_pixel.y),coverage*.54,sunlight);
        vec2 low=cloud_field(near_uv,max(near_pixel.x,near_pixel.y),coverage,sunlight);
        float horizon=smoothstep(.008,.15,rd.y)*smoothstep(0.,.16,coverage);
        float warm=clamp(sun.y,0.,1.);
        vec3 shade=mix(vec3(.56,.63,.73),vec3(.69,.74,.79),warm);
        vec3 highlight=mix(vec3(.96,.87,.83),vec3(.995,.985,.97),warm);
        vec3 high_rgb=mix(shade,highlight,.48+high.y*.5);
        vec3 low_rgb=mix(shade,highlight,smoothstep(.24,.89,low.y));
        sky=mix(sky,high_rgb,high.x*horizon*.34);
        sky=mix(sky,low_rgb,low.x*horizon*.94);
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
