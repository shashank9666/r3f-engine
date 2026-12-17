uniform vec4 weather_params; // time (seconds), intensity, size, lightning
uniform vec4 weather_motion; // wind XZ in metres/second, gust strength, wetness
uniform vec3 weather_funnel; // center XZ, strength
uniform vec2 weather_right;
uniform int weather_kind;

float weather_seed(vec2 p) {
    vec3 p3=fract(vec3(p.xyx)*vec3(.1031,.1099,.0973));
    p3+=dot(p3,p3.yzx+33.33);
    return fract((p3.x+p3.y)*p3.z);
}
vec2 effective_wind() {
    float t=weather_params.x, gust=weather_motion.z;
    return weather_motion.xy*(1.+gust*(.34*sin(t*1.65)+.19*sin(t*4.13)))+
           gust*vec2(sin(t*2.3),cos(t*1.47))*2.5;
}
vec4 weather_along(vec3 origin,vec3 ray,float limit,float pixel_width) {
    if(weather_kind==0 && weather_funnel.z<=0.) return vec4(0.);
    float t=weather_params.x;
    vec4 total=vec4(0.);
    if(weather_kind!=0 && weather_params.y>0.) {
        vec2 wind=effective_wind();
        float sideways=dot(wind,weather_right);
        for(int i=0;i<4;++i) {
            float layer=float(i), depth=3.8+layer*5.6;
            if(depth>=limit) continue;
            vec3 p=origin+ray*depth;
            bool flake=weather_kind==2 || (weather_kind==5 && i%2==1);
            bool rain=weather_kind==1 || (weather_kind==5 && i%2==0);
            bool hail=weather_kind==3;
            bool dust=weather_kind==4;
            float fall=rain?8.:flake?1.45:hail?6.9:.62;
            float scale=rain?4.3:flake?2.65:hail?3.65:2.15;
            float along=dot(p.xz,weather_right);
            float xz_phase=dot(p.xz,vec2(-weather_right.y,weather_right.x));
            // A shear aligns streaks with the same velocity that moves them.
            vec2 flow=vec2(along+p.y*sideways/fall, p.y+t*fall);
            if(!rain) flow.x+=.12*sin(t*2.4+p.y*.72+layer)+.11*xz_phase;
            vec2 uv=flow*scale+vec2(layer*13.17,layer*7.62);
            vec2 cell=floor(uv);
            float seed=weather_seed(cell);
            vec2 center=vec2(.23+.54*weather_seed(cell+vec2(17.,-4.)),.5);
            vec2 d=fract(uv)-center;
            float aa=clamp(pixel_width*depth*scale*.8,.008,.055);
            float size=weather_params.z;
            float soft=rain?
                (1.-smoothstep(.013*size,.013*size+aa,abs(d.x)))*
                (1.-smoothstep(.16*size,min(.49,.27*size)+aa,abs(d.y))):
                1.-smoothstep((flake?.044:hail?.034:.075)*size,(flake?.061:hail?.049:.15)*size+aa,length(d*vec2(1.,flake?1.1:.91)));
            if(rain) soft *= 1.-smoothstep(.43,.50,abs(d.y));
            float density=smoothstep(seed-.08,seed+.08,weather_params.y*(dust?.72:.57));
            float opacity=density*soft*(rain?.41:flake?.86:hail?.82:.29)*mix(1.,.5,layer/3.)
                *smoothstep(0.,2.,limit-depth);
            vec3 color=dust?vec3(.39,.25,.13):rain?vec3(.46,.63,.82):vec3(.86,.92,.99);
            total+=(1.-total.a)*opacity*vec4(color,1.);
        }
        if(weather_kind==4) {
            float haze=(1.-exp(-min(limit,140.)*.007*weather_params.y));
            total+=(1.-total.a)*haze*vec4(.48,.32,.18,1.);
        }
    }
    vec4 funnel=tornado_along(origin,ray,limit,t,weather_funnel.xy,weather_funnel.z);
    return total+(1.-total.a)*funnel;
}
