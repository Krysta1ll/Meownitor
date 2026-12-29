//! Where a cat can stay without touching a letter. Everything that is written is laid down as dots, and against those each pose a cat
//! rests in.

use crate::cats::Act;
use crate::keys::Mark;

/// The poses a cat rests in, each with every dot it takes in it over time and in any clothes: [`ROWS`] rows
/// from [`UP`] over the feet, the lowest bit [`LEFT`] dots left of the middle of its feet. A test holds the drawings to it.
pub const POSES: [(Act, [u64; ROWS]); 6] = [
    (Act::Stand, [
        0, 0, 0, 0, 0, 0, 0x6_0000_0000, 0xf_e800_1c00, 0xf_fc00_3f80,
        0xf_fe00_7fc0, 0xf_fe00_7fc0, 0x1f_ff00_3fc0, 0x1f_ff00_3f80, 0x1f_ff00_3f80, 0x1f_fffe_1f00, 0x1f_ffff_bf00, 0x1f_ffff_fe00, 0xf_ffff_fe00,
        0xf_ffff_fc00, 0xf_ffff_f800, 0x7_ffff_f000, 0x1_ffff_e000, 0xffff_c000, 0x7fff_8000, 0xffff_8000, 0xfe7f_8000, 0x7c3f_0000,
        0,
    ]),
    (Act::Sit, [
        0, 0, 0, 0, 0, 0, 0, 0x3_0000_0000, 0x7_f400_0000,
        0x7_fe00_0000, 0x7_ff00_0000, 0x7_ff00_0000, 0xf_ff80_0000, 0xf_ff80_03c0, 0xf_ff80_07e0, 0xf_fffe_07f0, 0xf_ffff_03f8, 0x7_ffff_83f0,
        0x7_ffff_c3f0, 0x3_ffff_c7e0, 0x1_ffff_efc0, 0x1_ffff_ffc0, 0xffff_ff80, 0xffff_fe00, 0xffff_b000, 0xffff_0000, 0x6eec_0000,
        0,
    ]),
    (Act::Wash, [
        0, 0, 0, 0, 0, 0, 0, 0x3_0000_0000, 0x7_f400_0000,
        0x7_fe00_0000, 0x7_ff00_0000, 0x7_ff00_0000, 0xf_ff80_0000, 0xf_ff80_0040, 0xf_ff80_00e0, 0xf_fffe_01e0, 0xf_ffff_01e0, 0xf_ffff_81e0,
        0xf_ffff_c1e0, 0x7_ffff_c3c0, 0x7_ffff_efc0, 0x3_ffff_ff80, 0x1_ffff_ff00, 0xffff_fe00, 0x7fff_b000, 0x1fff_0000, 0xeec_0000,
        0,
    ]),
    (Act::Gaze, [
        0, 0, 0, 0, 0, 0, 0x1_8000_0000, 0x3_fa00_0000, 0x3_ff00_0000,
        0x3_ff80_0000, 0x3_ff80_0000, 0x7_ffc0_0000, 0x7_ffc0_0180, 0x7_ffc0_03e0, 0x7_ffc0_03f0, 0x7_fffe_03f8, 0x3_ffff_03f8, 0x3_ffff_83f8,
        0x3_ffff_c3f0, 0x1_ffff_c7e0, 0x1_ffff_ffc0, 0x1_ffff_ff80, 0xffff_ff00, 0xffff_fc00, 0xffff_8000, 0xffff_0000, 0x6eec_0000,
        0,
    ]),
    (Act::Loaf, [
        0, 0, 0, 0, 0, 0, 0, 0x3_0000_0000, 0x7_f400_0000,
        0x7_fe00_0000, 0x7_ff00_0000, 0x7_ff00_0000, 0xf_ff80_0000, 0xf_ff80_0000, 0xf_ff80_0000, 0xf_fffc_0000, 0xf_fffe_0000, 0xf_ffff_0000,
        0x7_ffff_8000, 0xf_ffff_8000, 0x7_ffff_8000, 0x3_ffff_8000, 0x1_ffff_8000, 0xffff_8000, 0x7fff_0000, 0x3ffe_0000, 0x1f8_0000,
        0,
    ]),
    (Act::Stretch, [
        0, 0, 0x3_f000, 0xf_f800, 0x1f_f800, 0xf_fc00, 0xf_fc00, 0x6_0007_fe00, 0xf_e803_fe00,
        0xf_fc03_fe00, 0xf_fe01_fe00, 0x1f_fe01_fe00, 0x1f_ff3f_fe00, 0x1f_ffff_fe00, 0x1f_ffff_fe00, 0x3f_ffff_fe00, 0x3f_ffff_fe00, 0x3f_ffff_fc00,
        0x3f_ffff_fc00, 0x3f_ffff_f800, 0x1f_ffff_f000, 0x1f_ffff_e000, 0x1f_ffff_c000, 0x3f_ffff_8000, 0x7f_ffff_8000, 0x7f_ff7f_8000, 0x3f_fe3f_0000,
        0x400_0000,
    ]),
];
pub const UP: i32 = 25;
pub const ROWS: usize = 28;
pub const LEFT: i32 = 24;

/// Everything that is written on a board, a bit to a dot.
#[derive(Default)]
pub struct Written {
    w: i32,
    h: i32,
    wide: usize,
    bits: Vec<u64>,
}

impl Written {
    pub fn clear(&mut self, w: i32, h: i32) {
        (self.w, self.h, self.wide) = (w, h, w as usize / 64 + 1);
        self.bits.clear();
        self.bits.resize(self.wide * h as usize, 0);
    }

    fn dot(&mut self, x: i32, y: i32) {
        if (0..self.w).contains(&x) && (0..self.h).contains(&y) {
            self.bits[y as usize * self.wide + x as usize / 64] |= 1 << (x % 64);
        }
    }

    pub fn rect(&mut self, [x, y, w, h]: [i32; 4]) {
        for v in y..y + h {
            (x..x + w).for_each(|u| self.dot(u, v));
        }
    }

    pub fn mark(&mut self, m: &Mark, (x, y): (i32, i32)) {
        for j in 0..i32::from(m.h).min(24) {
            (0..i32::from(m.w)).filter(|i| m.on(*i, j)).for_each(|i| self.dot(x + i, y + j));
        }
    }

    /// Whether a cat of `k` dots to a cell touches nothing in a pose, with the middle of its feet at (`x`, `y`).
    #[cfg(test)]
    pub fn on(&self, x: i32, y: i32) -> bool {
        (0..self.w).contains(&x) && (0..self.h).contains(&y) && self.bits[y as usize * self.wide + x as usize / 64] >> (x % 64) & 1 == 1
    }

    fn free(&self, pose: &[u64; ROWS], (x, y): (i32, i32), k: i32) -> bool {
        let on = |u: i32, v: i32| (0..self.w).contains(&u) && (0..self.h).contains(&v) && self.bits[v as usize * self.wide + u as usize / 64] >> (u % 64) & 1 == 1;
        (0..).zip(pose).all(|(j, row)| {
            let (mut row, v) = (*row, y + (j - UP) * k);
            if v + k <= 0 || v >= self.h || self.bits[(v.max(0) as usize) * self.wide..((v + k).clamp(0, self.h) as usize) * self.wide].iter().all(|b| *b == 0) {
                return true;
            }
            while row != 0 {
                let i = row.trailing_zeros() as i32;
                row &= row - 1;
                let u = x + (i - LEFT) * k;
                if (0..k).any(|b| (0..k).any(|a| on(u + a, v + b))) {
                    return false;
                }
            }
            true
        })
    }

    /// For every column which of [`POSES`] a cat can take there with its feet on a row, a bit each; it is seen whole.
    pub fn along(&self, foot: i32, k: i32) -> Vec<u8> {
        let whole = 21 * k..self.w - 14 * k;
        let fits = |x: i32| (0..).zip(&POSES).filter(|(_, (_, pose))| self.free(pose, (x, foot), k)).fold(0, |all, (i, _)| all | 1 << i);
        (0..self.w).map(|x| if foot >= 18 * k && whole.contains(&x) { fits(x) } else { 0 }).collect()
    }
}
