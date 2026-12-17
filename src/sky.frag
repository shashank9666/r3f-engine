#version 330 core
in vec2 uv;
uniform mat4 inv_vp;
uniform vec3 eye;
uniform int grid;
uniform int projection;
out vec4 result;
uniform float sky_brightness, fog_density, sun_strength;
uniform vec3 sun, sun_tint;
uniform float sun_radius;
// WEATHER
// CLOUDS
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
    vec3 sky=mix(vec3(.60,.73,.84),vec3(.23,.43,.70),smoothstep(-.07,.62,rd.y));
    float daylight=smoothstep(-.22,.04,sun.y);
    sky=mix(vec3(.048,.072,.133),sky,daylight);
    float twilight=(1.-smoothstep(.03,.26,abs(sun.y))) *
        exp(-4.6*abs(rd.y-.035)) * pow(max(dot(normalize(vec3(rd.x,.001,rd.z)),
        normalize(vec3(sun.x,.001,sun.z))),0.),2.);
    sky=mix(sky,vec3(.96,.52,.29),twilight*.70);
    float ray_width=length(fwidth(rd));
    float direct = dot(rd,sun);
    if (sun_radius > 0.0 && sun.y>0.) {
        sky += sun_tint*pow(max(direct,0.),120.)*.24*sun_strength;
    }
    vec3 floorColor=mix(vec3(.47,.59,.69),vec3(.13,.18,.245),smoothstep(-.045,.79,-rd.y));
    floorColor *= mix(.38,1.,daylight);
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
    // Under a nearly solid deck, scatter skylight into the distant edge of
    // the same field instead of exposing a bright blue horizon stripe.
    float under_deck=1.-smoothstep(cloud_base_m,cloud_base_m+30.,eye.y);
    float diffuse_cloud=smoothstep(.81,.99,cloud_cover)*under_deck*is_sky;
    vec3 overcast_horizon=mix(vec3(.050,.067,.103),vec3(.60,.65,.71),daylight);
    linear_sky=mix(linear_sky,overcast_horizon*sky_brightness,diffuse_cloud);
    vec4 cloud=clouds_along(eye,rd,2400.,ray_width,sun);
    linear_sky=linear_sky*(1.-cloud.a)+cloud.rgb*sky_brightness;
    vec4 atmosphere=weather_along(eye,rd,1800.,ray_width);
    linear_sky=linear_sky*(1.-atmosphere.a)+atmosphere.rgb;
    linear_sky+=weather_params.w*vec3(.33,.42,.57);
    result=vec4(display_color(linear_sky),1.);
}
