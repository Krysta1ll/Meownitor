//! The type the land is set in: 俐方體 at its own twelve pixels, hair thin, many times finer than the dots of the things that stand
//! in the land. It lies in rows, one letter to a cell, as a page is set; what a letter is and how dark it stands follow the land.

use crate::dots::{bayer, plane, Frame, Ink};
use crate::keys::Mark;

/// Letters of one use, lightest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pool {
    Bopo,
    Pinyin,
    Hira,
    Kata,
    Pixel,
    Crest,
    Swell,
    Trough,
    Flat,
    Rise,
    Fall,
    Grass,
    Leaf,
    Star,
    Snow,
    Rock,
    Stem,
    Blade,
    Bird,
    Dust,
}

/// Where each pool begins in the table, and how many it has.
const SPANS: [(u16, u16); 20] = [
    (0, 41), (41, 38), (79, 46), (125, 46), (171, 16), (187, 4), (191, 5), (196, 4), (200, 6), (206, 3),
    (209, 3), (212, 8), (220, 8), (228, 4), (232, 6), (238, 7), (245, 3), (248, 4), (252, 5), (257, 8),
];

/// Twelve rows of twelve bits a letter, little endian, the leftmost dot highest.
static TABLE: &[u8] = include_bytes!("../assets/type.bin");
/// The side of a letter in pixels of the screen.
pub const EM: i32 = 12;

/// From here on a glyph is not one of the table but a letter that has been typed, by its number ([`crate::engine::Vista::typed`]).
pub const TYPED: u16 = 0x8000;

/// One letter: its top left corner in pixels of the screen, and the plane it lies in. Dots of a nearer plane hide it. A graphics
/// processor takes a list of them as it lies in memory. The ink's highest byte is by how many pixels of the screen more than one a
/// pixel of the letter is enlarged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct Set {
    pub x: i32,
    pub y: i32,
    pub ink: Ink,
    pub glyph: u16,
    pub plane: u8,
    pub bold: bool,
}

impl Pool {
    pub const ALL: [Self; 20] = [
        Self::Bopo, Self::Pinyin, Self::Hira, Self::Kata, Self::Pixel, Self::Crest, Self::Swell, Self::Trough, Self::Flat, Self::Rise,
        Self::Fall, Self::Grass, Self::Leaf, Self::Star, Self::Snow, Self::Rock, Self::Stem, Self::Blade, Self::Bird, Self::Dust,
    ];

    /// The letter of this pool that stands as dark as `rank`, 0 to 1.
    #[must_use]
    pub fn pick(self, rank: f32) -> u16 {
        let (at, n) = SPANS[self as usize];
        at + ((rank.clamp(0.0, 0.999) * f32::from(n)) as u16).min(n - 1)
    }
}

/// The whole table as it lies in memory: twelve little endian rows of 16 bits a letter, the leftmost dot in bit 11.
#[must_use]
pub fn table() -> &'static [u8] {
    TABLE
}

/// The rows of a letter of the table.
#[must_use]
pub fn rows(glyph: u16) -> [u16; EM as usize] {
    let at = usize::from(glyph) * EM as usize * 2;
    std::array::from_fn(|j| TABLE.get(at + j * 2..at + j * 2 + 2).map_or(0, |b| u16::from_le_bytes([b[0], b[1]])))
}

/// Where the middle of a letter's strokes lies in its cell, in pixels: across and down.
#[must_use]
pub fn middle(glyph: u16) -> (i32, i32) {
    let (mut n, mut x, mut y) = (0, 0, 0);
    for (j, row) in (0..).zip(rows(glyph)) {
        for i in (0..EM).filter(|i| row >> (EM - 1 - i) & 1 == 1) {
            (n, x, y) = (n + 1, x + i, y + j);
        }
    }
    (x / n.max(1), y / n.max(1))
}

/// Whether a dot is left out of the picture: towards its edges the land thins out in a dot screen, for what lies beyond them is the
/// system's. Keys, letters and cats stay whole.
#[must_use]
pub fn gone(f: &Frame, x: i32, y: i32, plane: u8, seam: &[f32; 4]) -> bool {
    let deep = |from: i32, wide: f32| (from as f32 + 0.5) / wide.max(0.001);
    let shown = deep(x, seam[0]).min(deep(y, seam[1])).min(deep(f.w - 1 - x, seam[2])).min(deep(f.h - 1 - y, seam[3]));
    plane < plane::KEY && shown < bayer(x, y)
}

/// Dots and type together, `fine` pixels to a dot: what a screen shows, 0 where there is nothing. A platform with a graphics processor does this there, from
/// the same two lists. `marks` are the letters that are not in the table; `out` has room for the whole picture.
pub fn compose(f: &Frame, type_: &[Set], marks: &[Mark], fine: i32, seam: &[f32; 4], out: &mut [u32]) {
    let (w, h) = (f.w * fine, f.h * fine);
    for (y, rows) in (0..f.h).zip(out.chunks_exact_mut((w * fine) as usize)) {
        let (row, more) = rows.split_at_mut(w as usize);
        for (x, dot) in (0..f.w).zip(row.chunks_exact_mut(fine as usize)) {
            let c = f.px[(y * f.w + x) as usize];
            dot.fill(if gone(f, x, y, (c >> 24) as u8, seam) { 0 } else { c | 0xff00_0000 });
        }
        more.chunks_exact_mut(w as usize).for_each(|r| r.copy_from_slice(row));
    }
    for t in type_ {
        let mark = t.glyph.checked_sub(TYPED).map(|i| &marks[usize::from(i)]);
        let (wide, tall, table) = mark.map_or((EM, EM, rows(t.glyph)), |m| (i32::from(m.w), i32::from(m.h), [0; 12]));
        let grain = (t.ink >> 24) as i32 + 1;
        for j in 0..tall * grain {
            let y = t.y + j;
            let j = (j / grain) as usize;
            let row = mark.map_or_else(|| u64::from(table[j]), |m| m.rows[j]);
            if row == 0 || y < 0 || y >= h {
                continue;
            }
            let row = u128::from(row) << 1 | if t.bold { u128::from(row) } else { 0 };
            for i in 0..(wide + 1) * grain {
                let x = t.x + i;
                let i = i / grain;
                if row >> (wide - i) & 1 == 1 && x >= 0 && x < w && f.plane_at(x / fine, y / fine) <= t.plane && !gone(f, x / fine, y / fine, t.plane, seam) {
                    out[(y * w + x) as usize] = t.ink | 0xff00_0000;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{SPANS, TABLE};

    #[test]
    fn the_pools_cover_the_table() {
        let mut at = 0;
        for (from, n) in SPANS {
            assert_eq!(from, at);
            at += n;
        }
        assert_eq!(TABLE.len(), usize::from(at) * 24);
    }
}
