uniform usampler2D marks;       // as in the vertex stage
uniform usampler2D table;       // R16UI, 12 across, a letter a row
in vec2 spot;
flat in uvec4 tone;
flat in uvec3 which;
flat in uvec2 size;

void main() {
    uvec2 dot = pixel() / page.z, at = uvec2(spot) / (tone.a + 1u);
    if (texelFetch(dots, ivec2(dot), 0).a > which.y || gone(dot, which.y)) discard;
    uvec2 row;
    if (which.x < 0x8000u) {
        row = uvec2(texelFetch(table, ivec2(at.y, which.x), 0).r, 0u);
    } else {
        ivec2 from = ivec2(at.y * 2u, which.x - 0x8000u);
        row = uvec2(texelFetch(marks, from, 0).r, texelFetch(marks, from + ivec2(1, 0), 0).r);
    }
    // the leftmost pixel is the highest of the w bits; a bold letter is there again one pixel to the right
    bool on = false;
    for (uint k = 0u; k <= which.z; k++) {
        uint bit = size.x - 1u - at.x + k;
        on = on || (bit < size.x && ((bit < 32u ? row.x >> bit : row.y >> (bit - 32u)) & 1u) == 1u);
    }
    if (!on) discard;
    colour = vec4(vec3(tone.rgb) / 255.0, 1);
}
