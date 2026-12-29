#version 300 es
precision highp float;
precision highp int;
precision highp usampler2D;
uniform uvec3 page;             // width and height in dots, pixels to a dot
uniform vec4 seam;              // how many dots in from the left, top, right and bottom the land thins out
uniform usampler2D dots;        // RGBA8UI, width by height, the first row the top one
out vec4 colour;

const uint KEY = 14u;
const float ORDER[16] = float[16](0., 8., 2., 10., 12., 4., 14., 6., 3., 11., 1., 9., 15., 7., 13., 5.);

uvec2 pixel() {
    return uvec2(uint(gl_FragCoord.x), page.y * page.z - 1u - uint(gl_FragCoord.y));
}

// The land thins out in a dot screen towards the picture's edges; keys, letters and cats stay whole.
bool gone(uvec2 dot, uint plane) {
    vec4 deep = (vec4(vec2(dot), vec2(page.xy - 1u - dot)) + 0.5) / max(seam, 0.001);
    return plane < KEY && min(min(deep.x, deep.y), min(deep.z, deep.w)) < (ORDER[(dot.y & 3u) * 4u + (dot.x & 3u)] + 0.5) / 16.0;
}
