#include <metal_stdlib>
using namespace metal;

struct Page { uint2 dots; uint fine; uint reserved; float4 seam; };
struct Letter { int2 at; uchar4 ink; ushort glyph; uchar plane; uchar bold; };
struct Mark { uint2 rows[24]; uchar w, h, reserved[6]; };

constant uint KEY = 14, EM = 12, TYPED = 0x8000;
constant float ORDER[16] = { 0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5 };

// The land thins out in a dot screen towards the picture's edges; keys, letters and cats stay whole.
static bool gone(uint2 dot, uint plane, constant Page &page) {
    float4 deep = (float4(float2(dot), float2(page.dots - 1 - dot)) + 0.5) / max(page.seam, 0.001);
    return plane < KEY && min(min(deep.x, deep.y), min(deep.z, deep.w)) < (ORDER[(dot.y & 3) * 4 + (dot.x & 3)] + 0.5) / 16;
}

vertex float4 vista_page_vertex(uint i [[vertex_id]]) {
    return float4(i == 1 ? 3 : -1, i == 2 ? 3 : -1, 0, 1);
}

fragment float4 vista_page_fragment(float4 at [[position]], constant Page &page [[buffer(0)]], texture2d<uint> dots [[texture(0)]]) {
    uint2 dot = uint2(at.xy) / page.fine;
    uint4 c = dots.read(dot);
    return gone(dot, c.a, page) ? float4(0) : float4(float3(c.rgb) / 255, 1);
}

struct Set { float4 position [[position]]; float2 at; uint i [[flat]]; };

vertex Set vista_letter_vertex(uint corner [[vertex_id]], uint i [[instance_id]], constant Page &page [[buffer(0)]],
                               const device Letter *letters [[buffer(1)]], const device Mark *marks [[buffer(2)]]) {
    Letter l = letters[i];
    uint2 size = l.glyph < TYPED ? uint2(EM) : uint2(marks[l.glyph - TYPED].w, marks[l.glyph - TYPED].h);
    float2 at = float2(corner & 1, corner >> 1) * float2((size + uint2(l.bold, 0)) * (l.ink.a + 1));
    float2 p = (float2(l.at) + at) / float2(page.dots * page.fine);
    return { float4(p.x * 2 - 1, 1 - p.y * 2, 0, 1), at, i };
}

fragment float4 vista_letter_fragment(Set in [[stage_in]], constant Page &page [[buffer(0)]], const device Letter *letters [[buffer(1)]],
                                      const device Mark *marks [[buffer(2)]], const device ushort *table [[buffer(3)]],
                                      texture2d<uint> dots [[texture(0)]]) {
    Letter l = letters[in.i];
    uint2 dot = uint2(in.position.xy) / page.fine, at = uint2(in.at) / (l.ink.a + 1);
    if (dots.read(dot).a > l.plane || gone(dot, l.plane, page)) discard_fragment();
    uint w = EM;
    uint2 row;
    if (l.glyph < TYPED) {
        row = uint2(table[l.glyph * EM + at.y], 0);
    } else {
        w = marks[l.glyph - TYPED].w;
        row = marks[l.glyph - TYPED].rows[at.y];
    }
    // the leftmost pixel is the highest of the w bits; a bold letter is there again one pixel to the right
    bool on = false;
    for (uint k = 0; k <= l.bold; k++) {
        uint bit = w - 1 - at.x + k;
        on = on || (bit < w && (bit < 32 ? row.x >> bit : row.y >> (bit - 32)) & 1);
    }
    if (!on) discard_fragment();
    return float4(float3(l.ink.rgb) / 255, 1);
}
