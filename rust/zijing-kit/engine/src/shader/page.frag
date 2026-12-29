void main() {
    uvec2 dot = pixel() / page.z;
    uvec4 c = texelFetch(dots, ivec2(dot), 0);
    colour = gone(dot, c.a) ? vec4(0) : vec4(vec3(c.rgb) / 255.0, 1);
}
