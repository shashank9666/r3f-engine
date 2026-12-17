uniform float cloud_cover, cloud_base_m;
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
// Keep each bank continuous across world space. A broad moisture field
// clusters smaller structures; irregular wisps and overlapping density
// build the visible edge without a separately outlined sprite or cell.
float cloud_detail(vec2 p, float footprint) {
    return mix(cloud_noise(p), .5, smoothstep(.22,.80,footprint));
}
float cloud_shape(vec2 p, float footprint) {
    const mat2 turn=mat2(.80,.60,-.60,.80);
    float n=.49*cloud_detail(p,footprint);
    p=turn*p*2.01+vec2(8.1,12.2); footprint*=2.01;
    n+=.25*cloud_detail(p,footprint);
    p=turn*p*2.03+vec2(-13.5,6.7); footprint*=2.03;
    n+=.14*cloud_detail(p,footprint);
    p=turn*p*2.07+vec2(7.1,-11.4); footprint*=2.07;
    n+=.08*cloud_detail(p,footprint);
    p=turn*p*2.04+vec2(23.9,11.8); footprint*=2.04;
    return n+.04*cloud_detail(p,footprint);
}
vec2 cloud_field(vec2 p, float footprint, float coverage, vec2 sun_dir) {
    const mat2 drift=mat2(.91,.41,-.41,.91);
    vec2 bank_pos=(drift*p)*vec2(.36,.60)+vec2(17.6,-11.9);
    float bank=.65*cloud_detail(bank_pos,footprint*.60)
              +.35*cloud_detail(bank_pos*1.83+vec2(-14.,8.),footprint*1.1);
    vec2 q=p+vec2(cloud_detail(p*.74+vec2(6.1,9.4),footprint*.74),
                  cloud_detail(p*.61+vec2(-9.6,11.2),footprint*.61))*.72;
    float body=cloud_shape(q,footprint);
    float trailing=cloud_detail((drift*p)*vec2(2.15,4.75)+vec2(-11.2,6.3),footprint*4.75);
    float density=.68*body+.32*bank;
    float base=mix(.70,.41,coverage);
    float edge= density-base;
    float vapor=smoothstep(-.080,-.012,edge+(trailing-.5)*.034)*.16;
    float core=1.-exp(-max(0.,edge+.018)*13.);
    // The cloud itself contributes thickness; never alpha-composite the
    // component noise lobes independently, which would reveal their rims.
    float a=vapor+(1.-vapor)*core;
    float lit=cloud_detail(q*.79+sun_dir*.19,footprint*.79)-cloud_detail(q*.79-sun_dir*.19,footprint*.79);
    float light=clamp(.59+lit*1.18+(trailing-.5)*.17-core*.15,.15,.97);
    return vec2(a,light);
}

// Bounded world-space altitude layers. Sample the ray segment before the
// surface (or before the sky range) so terrain gets clouds in front of it
// only when the camera ray actually crosses one of the two layers.
vec4 cloud_layer(vec3 origin, vec3 ray, float max_t, float ray_width,
                 float bottom, float thickness, float scale, vec2 offset, float cover, vec3 sun_dir) {
    float vertical=ray.y;
    if (abs(vertical)<.00001 && (origin.y<=bottom || origin.y>=bottom+thickness)) return vec4(0.);
    float denominator=abs(vertical)<.00001 ? .00001 : vertical;
    vec2 interval=(vec2(bottom,bottom+thickness)-origin.y)/denominator;
    float start=max(0., min(interval.x,interval.y));
    float in_layer=smoothstep(bottom-18.,bottom+14.,origin.y)
                  *(1.-smoothstep(bottom+thickness-14.,bottom+thickness+18.,origin.y));
    float range=mix(1550.,390.,in_layer);
    float finish=min(min(max_t,range),max(interval.x,interval.y));
    float distance=finish-start;
    if(distance<=.001 || cover<=.001) return vec4(0.);
    float warm=clamp(sun_dir.y,0.,1.);
    vec3 shade=pow(mix(vec3(.59,.66,.77),vec3(.72,.77,.83),warm),vec3(2.2));
    vec3 bright=pow(mix(vec3(.96,.91,.88),vec3(.995,.985,.97),warm),vec3(2.2));
    vec2 plane_sun=sun_dir.xz/max(length(sun_dir.xz),.001);
    vec4 accum=vec4(0.);
    int taps=in_layer>.01 ? 6 : 3;
    float weight=min(distance/thickness,1.48)/float(taps);
    for (int i=0;i<taps;++i) {
        float t=start+(float(i)+.5)*distance/float(taps);
        vec3 pos=origin+ray*t;
        float height=clamp((pos.y-bottom)/thickness,0.,1.);
        float envelope=smoothstep(0.,.27,height)*(1.-smoothstep(.73,1.,height));
        float attenuation=1.-smoothstep(range*.32,range,t);
        vec2 p=(pos.xz-weather_motion.xy*weather_params.x*.20)*scale+offset+vec2(.42,-.31)*height;
        vec2 field=cloud_field(p, max(.0001,t*ray_width*scale),cover,plane_sun);
        float tau=field.x*envelope*attenuation*weight;
        float alpha=1.-exp(-tau*1.9);
        vec3 color=mix(shade,bright,field.y);
        accum+=(1.-accum.a)*alpha*vec4(color,1.);
    }
    if (in_layer>.001) {
        // Nearly horizontal rays inside a cloud see local mist rather than
        // a row of distant, equally spaced samples at the ray-length limit.
        vec3 nearby=origin+ray*min(max_t*.5,48.);
        float moisture=cloud_noise(nearby.xz*scale+offset+vec2(.27,-.19)*nearby.y*.04);
        float mist=(1.-exp(-max_t*.021))*(.44+.38*moisture)*smoothstep(0.,.55,cover);
        float blend=in_layer*(1.-smoothstep(.04,.31,abs(vertical)));
        vec3 mist_color=mix(shade,bright,.53+.18*moisture);
        accum=mix(accum,vec4(mist_color*mist,mist),blend);
    }
    return accum;
}

vec4 clouds_along(vec3 origin, vec3 ray, float max_t, float ray_width, vec3 sun_dir) {
    if(cloud_cover<=0.) return vec4(0.);
    // Skip terrain and nearby props when the entire segment is below the clouds.
    if(origin.y<cloud_base_m && origin.y+ray.y*max_t<cloud_base_m) return vec4(0.);
    vec4 low=cloud_layer(origin,ray,max_t,ray_width,cloud_base_m,46.,.028,vec2(4.8,8.6),cloud_cover,sun_dir);
    vec4 high=cloud_layer(origin,ray,max_t,ray_width,cloud_base_m+110.,38.,.022,vec2(-16.8,31.2),cloud_cover*.73,sun_dir);
    high*=.52;
    return ray.y>=0. ? low+(1.-low.a)*high : high+(1.-high.a)*low;
}
