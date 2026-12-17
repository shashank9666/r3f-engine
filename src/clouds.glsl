uniform float cloud_cover, cloud_base_m;
uniform vec2 cloud_advection_m;

// Value noise in a continuous 3D lattice. In particular y is a noise
// coordinate, not merely a vertical mask or an offset on a cloud texture.
float cloud_hash(ivec3 i) {
    uvec3 u=uvec3(i);
    uint h=u.x*0x9e3779b1u ^ u.y*0x85ebca77u ^ u.z*0xc2b2ae3du;
    h=(h^(h>>16))*0x7feb352du;
    h=(h^(h>>15))*0x846ca68bu;
    return float((h^(h>>16))>>8)*(1.0/16777216.0);
}
float cloud_noise(vec3 p) {
    ivec3 i=ivec3(floor(p));
    vec3 f=fract(p);
    f=f*f*f*(f*(f*6.-15.)+10.);
    vec2 lo=mix(vec2(cloud_hash(i),cloud_hash(i+ivec3(0,1,0))),
                vec2(cloud_hash(i+ivec3(1,0,0)),cloud_hash(i+ivec3(1,1,0))),f.x);
    vec2 hi=mix(vec2(cloud_hash(i+ivec3(0,0,1)),cloud_hash(i+ivec3(0,1,1))),
                vec2(cloud_hash(i+ivec3(1,0,1)),cloud_hash(i+ivec3(1,1,1))),f.x);
    return mix(mix(lo.x,lo.y,f.y),mix(hi.x,hi.y,f.y),f.z);
}
float cloud_filtered(vec3 p, float span) {
    if(span>.88) return .5;
    return mix(cloud_noise(p),.5,smoothstep(.22,.88,span));
}
vec2 cloud_density(vec3 world, float bottom, float thickness, float span, float cover, float overcast) {
    float height=(world.y-bottom)/thickness;
    vec3 pos=vec3(world.x-cloud_advection_m.x,world.y-bottom,world.z-cloud_advection_m.y);
    // Shift and rotate detail off the macro lattice. Separate scales
    // create coherent banks and broken billowing edges instead of tiling.
    vec3 macro_pos=pos*vec3(.0058,.0071,.0067)+vec3(13.73,8.81,-5.19);
    float bank=cloud_filtered(macro_pos,span*.0071);
    vec3 p=pos+vec3(17.,12.,-20.)*(bank-.5);
    float core=cloud_filtered(vec3(.82*p.x-.57*p.z,p.y,.57*p.x+.82*p.z)*.017
                               +vec3(-17.25,4.76,29.85),span*.017);
    float detail=cloud_filtered(vec3(.65*p.x+.76*p.y,-.76*p.x+.65*p.y,p.z)*.036
                                 +vec3(6.91,-8.87,2.41),span*.036);
    float n=.43*bank+.38*core+.19*detail;
    float envelope=smoothstep(.0,.30,height)*(1.-smoothstep(.66,1.,height));
    float threshold=mix(.706,.371,cover)+(1.-envelope)*.23;
    float body=smoothstep(threshold-.023,threshold+.084,n);
    float density=envelope*mix(body,max(body,.58+.13*core),overcast);
    return vec2(density,bank*.54+core*.36+detail*.10);
}

vec4 clouds_along(vec3 origin, vec3 ray, float max_t, float ray_width, vec3 sun_dir) {
    if(cloud_cover<.0001) return vec4(0.);
    const float thickness=104.;
    float bottom=cloud_base_m, top=bottom+thickness;
    bool parallel=abs(ray.y)<.00001;
    if(parallel && (origin.y<=bottom || origin.y>=top)) return vec4(0.);
    vec2 interval=parallel ? vec2(0.,max_t) : (vec2(bottom,top)-origin.y)/ray.y;
    float start=max(0.,min(interval.x,interval.y));
    float finish=min(min(max_t,1550.),max(interval.x,interval.y));
    if(start>=finish) return vec4(0.);
    float overcast=smoothstep(.75,.99,cloud_cover);
    float warm=clamp(sun_dir.y,0.,1.);
    float daylight=smoothstep(-.22,.095,sun_dir.y);
    vec3 shade=mix(vec3(.036,.053,.087),mix(vec3(.32,.37,.48),vec3(.46,.52,.61),warm),daylight);
    vec3 bright=mix(vec3(.093,.112,.158),mix(vec3(1.03,.83,.68),vec3(1.13,1.12,1.10),warm),daylight);
    float forward_scatter=pow(max(dot(ray,sun_dir),0.),7.)*.17*daylight;
    // Fixed upper work bound; soften detail by both projected footprint and
    // march spacing. Distant segments approach the haze rather than raking
    // a coarse sequence of horizontal slices across the horizon.
    const int taps=8;
    float inside=smoothstep(bottom,bottom+24.,origin.y)*(1.-smoothstep(top-24.,top,origin.y));
    float sample_bias=inside*.92;
    vec4 accum=vec4(0.);
    for(int i=0;i<taps;++i) {
        float lo=float(i)/float(taps), hi=(float(i)+1.)/float(taps);
        float ray_lo=mix(lo,lo*lo*lo,sample_bias), ray_hi=mix(hi,hi*hi*hi,sample_bias);
        float step_m=(finish-start)*(ray_hi-ray_lo);
        float t=start+(finish-start)*(ray_lo+ray_hi)*.5;
        vec3 pos=origin+ray*t;
        // The full integration segment is the longitudinal filter footprint:
        // undersampling it would reveal a separate copy of the cloud at each tap.
        float span=max(step_m*mix(1.45,.52,smoothstep(.34,.86,abs(ray.y))),t*ray_width/max(.11,abs(ray.y)));
        vec2 field=cloud_density(pos,bottom,thickness,span,cloud_cover,overcast);
        float near_fade=1.-smoothstep(360.,1050.,t);
        float optical=field.x*min(step_m,41.)*mix(.037,.051,overcast)*near_fade;
        float alpha=1.-exp(-optical);
        float elevation=(pos.y-bottom)/thickness;
        float lighting=clamp(.38+.39*elevation+(field.y-.5)*1.57
                            -.34*field.x+forward_scatter,.08,.97);
        vec3 color=mix(shade,bright,lighting);
        accum+=(1.-accum.a)*alpha*vec4(color,1.);
        if(accum.a>.994) break;
    }
    return accum*(1.-smoothstep(470.,1090.,start));
}
