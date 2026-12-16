#version 330 core
layout(location=0) in vec3 position;
layout(location=1) in vec3 normal;
uniform mat4 model, vp, light_vp;
out vec3 world_pos, world_normal, local_pos, local_normal, shadow_pos;
void main(){
    vec4 p = model * vec4(position,1.);
    world_pos = p.xyz;
    local_pos = position;
    local_normal = normal;
    world_normal = transpose(inverse(mat3(model))) * normal;
    shadow_pos = (light_vp * p).xyz * .5 + .5;
    gl_Position = vp * p;
}
