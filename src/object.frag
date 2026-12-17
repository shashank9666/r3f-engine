#version 330 core
in vec3 world_pos, world_normal, local_pos, local_normal, shadow_pos;
uniform vec3 eye, color, sun;
uniform ivec3 flags; // selected, runway, grid
uniform int shading; // 0 lit, 1 unlit, 2 wireframe, 3 world normals
uniform sampler2DShadow shadow_map;
uniform sampler2D shadow_depth;
uniform float shadow_penumbra;
out vec4 result;
uniform float sky_brightness, sun_strength, fog_density;
uniform int casts_sun;
uniform vec3 sun_tint;
uniform int terrain_grid_on, terrain_components_on;
uniform vec4 terrain_grid;
uniform vec2 terrain_tile_scale;
uniform vec3 terrain_light, terrain_dark;
uniform int material_enabled;
uniform vec3 material_color, material_emission;
uniform vec2 material_values; // metallic, perceptual roughness
// WEATHER
// CLOUDS
// DISPLAY_COLOR
float shadow(){
    if(any(lessThan(shadow_pos,vec3(0.)))||any(greaterThan(shadow_pos,vec3(1.)))) return 1.;
    vec2 px = 1.0 / vec2(textureSize(shadow_map,0));
    // A fixed, deterministic pattern avoids frame-to-frame shadow shimmer.
    const vec2 taps[12] = vec2[12](
        vec2(-.63,-.22), vec2(.55,.31), vec2(-.28,.81), vec2(.27,-.86),
        vec2(-.9,.37), vec2(.86,-.36), vec2(.67,.71), vec2(-.60,-.72),
        vec2(.10,.53), vec2(.41,-.36), vec2(-.18,-.37), vec2(.08,.03));
    float receiver = shadow_pos.z - .00014;
    float gap = 0.;
    float blockers = 0.;
    float search = clamp(1.5 + max(receiver, 0.) * shadow_penumbra, 2.0, 12.0);
    for(int i=0; i<12; ++i) {
        float stored = texture(shadow_depth, shadow_pos.xy + taps[i]*px*search).r;
        if(stored < receiver) {
            gap += receiver - stored;
            blockers += 1.;
        }
    }
    if(blockers == 0.) return texture(shadow_map, vec3(shadow_pos.xy, receiver));
    float radius = clamp(gap / blockers * shadow_penumbra, 1.15, 12.0);
    float sum = 0.;
    for(int i=0; i<12; ++i) {
        sum += texture(shadow_map, vec3(shadow_pos.xy + taps[i]*px*radius, receiver));
    }
    return sum / 12.;
}
float line(float value,float w){
    float aa=max(fwidth(value),.00001);
    return 1.-smoothstep(w-aa*.5,w+aa*.5,abs(value));
}
vec3 deck(vec3 base) {
    vec2 p=local_pos.xz*vec2(14.,10.);
    vec2 edge=vec2(7.,5.)-abs(p);
    float border=min(edge.x,edge.y);
    vec3 chalk=vec3(.73,.84,.85);
    if (flags.z==1){
        vec2 grid=abs(fract(p-.5)-.5);
        float gridLine=max(line(grid.x,.010),line(grid.y,.010));
        base=mix(base,chalk,gridLine*.26);
        float circle=line(length(p)-3.3,.016);
        base=mix(base,chalk,circle*.55);
    }
    float rail=line(border-.33,.028);
    base=mix(base,chalk,rail*.85);
    if(edge.y<.25 && edge.y>.06 && abs(p.x)>4.25 && abs(p.x)<6.65){
        float stripe=step(.47,fract((p.x+p.y)*3.));
        base=mix(vec3(.095,.125,.16),vec3(1.,.64,.2),stripe);
    }
    if(edge.x<.23 && edge.x>.1 && abs(p.y)<4.2){
        base=mix(base,chalk,step(.8,fract(p.y*2.)));
    }
    if(edge.y<.72 && edge.y>.54 && abs(p.x)<1.8) base=mix(base,chalk,step(.92,fract(p.x*2.)));
    return base;
}
void main(){
    vec3 n=normalize(world_normal);
    if(shading==1) {result=vec4(material_enabled == 1 ? pow(material_color, vec3(1./2.2)) : color,1.);return;}
    if(shading==2) {
        result=vec4(flags.x==1 ? vec3(.33,1.,.76) : mix(color,vec3(1.),.44),1.);
        return;
    }
    if(shading==3) {result=vec4(n*.5+.5,1.);return;}
    vec3 v=normalize(eye-world_pos);
    float ground_tint=1.;
    vec3 albedo=color;
    if (flags.y==2) {
        // World-anchored checker material; the cell size is measured in metres.
        // Integrate each axis approximately at its pixel footprint and fade before aliasing.
        vec2 p=world_pos.xz;
        vec2 uv=p/terrain_tile_scale.x;
        vec2 width=max(fwidth(uv),vec2(.001));
        vec2 wave=smoothstep(-width,width,sin(uv*3.14159265))*2.-1.;
        float check=wave.x*wave.y*(1.-smoothstep(.35,1.10,max(width.x,width.y)));
        albedo=mix(terrain_dark,terrain_light,.5+.5*check);
        // Very low-amplitude broad variation keeps flat areas calm and lets the
        // heightfield's real normals, rather than repetitive bump stripes, shape the hills.
        ground_tint=.985+.015*sin(p.x*.21+p.y*.14+sin(p.y*.11));
    }
    if (flags.y==2 || flags.y==3) {
        vec2 g=world_pos.xz+terrain_grid.xy;
        vec2 aa=max(fwidth(g),vec2(.001));
        if (flags.y==2 && terrain_grid_on==1) {
            vec2 spacing=abs(fract(g/terrain_tile_scale.y+0.5)-0.5)*terrain_tile_scale.y/aa;
            float minor=(1.-smoothstep(.2,1.2,min(spacing.x,spacing.y)))
                       *(1.-smoothstep(.15,.7,max(aa.x,aa.y)));
            ground_tint*=1.-.32*minor;
        }
        if (terrain_components_on==1) {
            vec2 tile=abs(fract(g/terrain_grid.zw+.5)-.5)*terrain_grid.zw/aa;
            float major=1.-smoothstep(.35,1.8,min(tile.x,tile.y));
            ground_tint*=1.-.24*major;
        }
    }
    if ((flags.y==2 || flags.y==3) && abs(n.y)<.0001) {
        albedo=color*.64;
        ground_tint=1.;
    }
    float facing=clamp(dot(n,v),0.,1.);
    float edge=pow(1.-facing,3.);
    vec3 base=albedo*ground_tint;
    if(flags.y==1){
        if(local_normal.y>.95) base=deck(base);
        else if(abs(local_pos.y)<.20) base*=.54;
        else if(abs(local_pos.y+.31)<.027) base=vec3(.22,.73,.70);
    }
    float visibility=casts_sun==1 && dot(n,sun)>0. ? shadow() : 0.;
    float diffuse=max(dot(n,sun),0.)*visibility;
    vec3 ambient=mix(vec3(.21,.23,.29),vec3(.58,.70,.90),.5+.5*n.y);
    vec3 bounce=vec3(.12,.09,.06)*max(0.,-n.y);
    vec3 light=(ambient+bounce)*sky_brightness+sun_tint*diffuse*sun_strength;
    vec3 h=(v+sun)/max(.0001,length(v+sun));
    float spec=pow(max(0.,dot(n,h)),52.)*(flags.y==2 ? .10 : .53)*visibility*sun_strength;
    // The dry landscape should not pick up the generic actor grazing boost;
    // that strong blue term washed out the checker just where it fills the frame.
    float grazing=flags.y==2 ? .08 : 1.;
    vec3 rgb=pow(base,vec3(2.2))*light + sun_tint*spec + sky_brightness*max(0.,.11+.12*n.y)*edge*grazing*vec3(.76,.9,1.);
    if(material_enabled == 1) {
        // GGX direct term; the ambient term is sky fill, not a baked probe.
        float metal=material_values.x, rough=material_values.y;
        float nl=max(dot(n,sun),0.), nv=max(facing,.0001), nh=max(dot(n,h),0.), vh=max(dot(v,h),0.);
        float a2=pow(rough,4.);
        float denom=nh*nh*(a2-1.)+1.;
        float d=a2/max(3.14159265*denom*denom,.00001);
        float k=(rough+1.)*(rough+1.)*.125;
        float g=nv/(nv*(1.-k)+k) * nl/(nl*(1.-k)+k);
        vec3 f0=mix(vec3(.04),material_color,metal);
        vec3 f=f0+(1.-f0)*pow(1.-vh,5.);
        vec3 direct=((1.-f)*(1.-metal)*material_color/3.14159265 + f*d*g/max(4.*nv*nl,.0001))*nl;
        vec3 fill=(ambient+bounce)*sky_brightness*(material_color*(1.-metal)*.65+f0*(.08+.15*(1.-rough)));
        rgb=fill + direct*visibility*sun_tint*sun_strength + material_emission;
    }
    if(fog_density>0.) {
        float aerial = 1. - exp(-fog_density * length(eye-world_pos) * exp(-max(world_pos.y,0.)*.065));
        rgb = mix(rgb, vec3(.36,.49,.65) * sky_brightness, aerial);
    }
    rgb*=mix(1.,.62,weather_motion.w);
    if (sun.y<0.) rgb*=mix(.22,1.,smoothstep(-.24,0.,sun.y));
    vec3 sight=world_pos-eye;
    float sight_distance=length(sight);
    vec3 ray=sight/max(sight_distance,.001);
    float ray_width=length(fwidth(ray));
    vec4 cloud=clouds_along(eye,ray,sight_distance,ray_width,sun);
    rgb=rgb*(1.-cloud.a)+cloud.rgb*sky_brightness;
    vec4 atmosphere=weather_along(eye,ray,sight_distance,ray_width);
    rgb=rgb*(1.-atmosphere.a)+atmosphere.rgb+weather_params.w*vec3(.09,.12,.17);
    rgb=display_color(rgb);
    if(flags.x==1) {
        float rim=1.-smoothstep(.15,.25,facing);
        rgb=mix(rgb,linear_output == 1 ? pow(vec3(1.,.64,.045),vec3(2.2)) : vec3(1.,.64,.045),rim);
    }
    result=vec4(rgb,1.);
}
