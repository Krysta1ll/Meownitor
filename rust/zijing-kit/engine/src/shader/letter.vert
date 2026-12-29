#version 300 es
precision highp int;
precision highp usampler2D;
// one letter an instance, straight from the list of 16 bytes each
layout(location = 0) in ivec2 at;       // GL_INT, 0
layout(location = 1) in uvec4 ink;      // GL_UNSIGNED_BYTE, 8
layout(location = 2) in uint glyph;     // GL_UNSIGNED_SHORT, 12
layout(location = 3) in uvec2 lie;      // GL_UNSIGNED_BYTE, 14: plane, bold
uniform uvec3 page;
uniform usampler2D marks;               // R32UI, 50 across, a mark a row
out vec2 spot;
flat out uvec4 tone;
flat out uvec3 which;                   // glyph, plane, bold
flat out uvec2 size;

void main() {
    size = uvec2(12u);
    if (glyph >= 0x8000u) {
        uint s = texelFetch(marks, ivec2(48, int(glyph - 0x8000u)), 0).r;
        size = uvec2(s & 255u, s >> 8 & 255u);
    }
    spot = vec2(gl_VertexID & 1, gl_VertexID >> 1) * vec2((size + uvec2(lie.y, 0u)) * (ink.a + 1u));
    vec2 p = (vec2(at) + spot) / vec2(page.xy * page.z);
    gl_Position = vec4(p.x * 2.0 - 1.0, 1.0 - p.y * 2.0, 0.0, 1.0);
    tone = ink;
    which = uvec3(glyph, lie);
}
