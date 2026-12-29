//! What every place is painted with: dots two points wide, screens of them, matter (grass, stone, tiles, boards) and light.
//! A scene is painted in the colours of the day. By night [`night`] lays the moon and the lamps over it; what is painted before
//! [`keep`] has its own light and stays, and words are written after it.

use meowpuut_vista::cats::{draw, Act, Look, Wear, Who};
use meowpuut_vista::dots::{self, bayer, hash, noise, noise2, smooth, Frame};
use meowpuut_vista::set::{rows, Pool};
use zijing_kit::{mix, Ink, Rect, Sheet};

const KEPT: u32 = 0xfe00_0000;

pub const fn raw(c: Ink) -> u32 {
    0xff00_0000 | (c & 0xff) << 16 | c & 0xff00 | c >> 16 & 0xff
}

/// Rows of letters, a colour for each letter.
pub type Inks<'a> = &'a [(u8, Ink)];

pub const LINE: Ink = 0x5B_40_38;
pub const OAK: [Ink; 4] = [0xEA_C9_9A, 0xF7_E0_BB, 0xCF_A7_74, 0x86_5E_46];
pub const WALNUT: [Ink; 4] = [0xA8_78_55, 0xC6_97_70, 0x86_5B_40, 0x55_3A_2E];
pub const STONE: [Ink; 4] = [0xB9_B2_A5, 0xD2_CC_C0, 0x9C_94_88, 0x6E_67_60];
pub const TILE: [Ink; 4] = [0xCB_52_3B, 0xE0_73_58, 0xA8_3D_2D, 0x7A_2C_22];
pub const SLATE: [Ink; 4] = [0x5F_82_A0, 0x86_A6_BE, 0x47_67_85, 0x2F_48_62];
pub const LEAF: [Ink; 4] = [0x6F_9E_62, 0x9C_C0_7C, 0x4B_7C_52, 0x35_5E_45];
pub const PINE: [Ink; 4] = [0x4F_86_6A, 0x7C_AC_84, 0x38_69_58, 0x28_4F_48];
pub const MEADOW: [Ink; 4] = [0xA3_C2_86, 0xBC_D3_9C, 0x8F_B2_77, 0x7B_A0_6C];
pub const SOIL: [Ink; 4] = [0xB8_90_6C, 0xCD_A9_84, 0x9C_76_56, 0x7C_5B_42];
pub const WATER: [Ink; 4] = [0x7F_B2_CC, 0xC4_DF_E4, 0x5B_93_B8, 0x3E_74_9E];
pub const CREAM: Ink = 0xFB_F3_DF;
pub const RED: Ink = 0xC4_40_2A;
pub const GOLD: Ink = 0xE9_B4_3C;

pub trait Art {
    fn put(&mut self, x: i32, y: i32, c: Ink);
    fn dots(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, f: impl FnMut(i32, i32) -> Option<Ink>);
    fn oval(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, f: impl FnMut(i32, i32, f32) -> Option<Ink>);
    fn seg(&mut self, a: (i32, i32), b: (i32, i32), t: i32, c: Ink);
    fn screen(&mut self, r: Rect, c: Ink, k: impl Fn(i32, i32) -> f32);
    fn slab(&mut self, r: Rect, c: [Ink; 4]);
    fn at(&self, x: i32, y: i32) -> u32;
}

impl Art for Sheet {
    fn put(&mut self, x: i32, y: i32, c: Ink) {
        self.rect(x & !1, y & !1, 2, 2, c);
    }

    /// Asks for the colour of each dot of a box; `None` leaves it.
    fn dots(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, mut f: impl FnMut(i32, i32) -> Option<Ink>) {
        for y in (y0.max(0) & !1..y1.min(self.h)).step_by(2) {
            for x in (x0.max(0) & !1..x1.min(self.w)).step_by(2) {
                if let Some(c) = f(x, y) {
                    let i = (y * self.w + x) as usize;
                    let c = raw(c);
                    let two = if x + 2 <= self.w { 2 } else { 1 };
                    self.px[i..i + two].fill(c);
                    if y + 1 < self.h {
                        let i = i + self.w as usize;
                        self.px[i..i + two].fill(c);
                    }
                }
            }
        }
    }

    /// Each dot of an ellipse, with how far out it lies, 0 to 1.
    fn oval(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, mut f: impl FnMut(i32, i32, f32) -> Option<Ink>) {
        self.dots(cx - rx, cy - ry, cx + rx, cy + ry, |x, y| {
            let d = ((x + 1 - cx) as f32 / rx as f32).hypot((y + 1 - cy) as f32 / ry as f32);
            if d <= 1.0 { f(x, y, d) } else { None }
        });
    }

    fn seg(&mut self, a: (i32, i32), b: (i32, i32), t: i32, c: Ink) {
        let n = ((b.0 - a.0).abs().max((b.1 - a.1).abs()) / 2).max(1);
        (0..=n).for_each(|i| self.rect((a.0 + (b.0 - a.0) * i / n) & !1, (a.1 + (b.1 - a.1) * i / n) & !1, t, t, c));
    }

    /// A tone laid over what is there, in dots.
    fn screen(&mut self, r: Rect, c: Ink, k: impl Fn(i32, i32) -> f32) {
        self.dots(r.x, r.y, r.x + r.w, r.y + r.h, |x, y| (bayer(x >> 1, y >> 1) < k(x, y)).then_some(c));
    }

    /// Something solid: a line round it, a lit upper and left edge, a shaded foot.
    fn slab(&mut self, r: Rect, [body, lit, shade, line]: [Ink; 4]) {
        self.rect(r.x, r.y, r.w, r.h, line);
        self.rect(r.x + 2, r.y + 2, r.w - 4, r.h - 4, body);
        self.rect(r.x + 2, r.y + 2, r.w - 4, 2, lit);
        if r.h > 10 {
            self.rect(r.x + 2, r.y + r.h - 4, r.w - 4, 2, shade);
        }
    }

    fn at(&self, x: i32, y: i32) -> u32 {
        if x < 0 || y < 0 || x >= self.w || y >= self.h { 0 } else { self.px[(y * self.w + x) as usize] }
    }
}

/// How far from full to nothing, for a screen: `k` of `n`.
#[must_use]
pub fn part(k: i32, n: i32) -> f32 {
    k as f32 / n.max(1) as f32
}

#[must_use]
pub const fn even(x: i32) -> i32 {
    x & !1
}

/// What has been painted has its own light.
pub fn keep(p: &mut Sheet) {
    p.px.iter_mut().for_each(|c| *c = *c & 0xff_ffff | KEPT);
}

/// Light that falls round a place: full near by, then two rims of dots.
#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    pub x: i32,
    pub y: i32,
    pub r: i32,
    /// How much flatter than round it lies, 1 for a wall.
    pub flat: f32,
    pub power: f32,
}

impl Lamp {
    #[must_use]
    pub const fn new(x: i32, y: i32, r: i32) -> Self {
        Self { x, y, r, flat: 1.3, power: 1.0 }
    }
}

/// Night over the sheet: moonlight, and lamps in steps of dots. By day it only clears what [`keep`] has marked.
pub fn night(p: &mut Sheet, on: bool, lamps: &[Lamp]) {
    if !on {
        p.px.iter_mut().for_each(|c| *c |= 0xff00_0000);
        return;
    }
    let w = p.w as usize;
    for y in (0..p.h as usize).step_by(2) {
        let near: Vec<&Lamp> = lamps.iter().filter(|l| ((y as i32 - l.y).abs() as f32) * l.flat < l.r as f32 && l.power > 0.0).collect();
        for x in (0..w).step_by(2) {
            let k = near.iter().fold(0.0_f32, |m, l| {
                let d = ((x as i32 + 1 - l.x) as f32).hypot((y as i32 + 1 - l.y) as f32 * l.flat) / l.r as f32;
                m.max((1.0 - d) * l.power)
            });
            let by = bayer(x as i32 >> 1, y as i32 >> 1);
            // moon, then the rim, the middle and the heart of the lamplight
            let step = u8::from(by < k * 3.0) + u8::from(by < k * 3.0 - 0.8) + u8::from(by < k * 3.6 - 2.0);
            let [r, g, b] = [[98, 122, 178], [156, 134, 126], [212, 170, 116], [250, 208, 142]][step as usize];
            for j in 0..2 {
                for i in 0..2 {
                    let Some(c) = p.px.get_mut((y + j) * w + x + i).filter(|_| x + i < w) else { continue };
                    if *c >> 24 == 0xff {
                        let f = |s: u32, k: u32| ((*c >> s & 255) * k >> 8) << s;
                        *c = 0xff00_0000 | f(0, r) | f(8, g) | f(16, b);
                    } else {
                        *c |= 0xff00_0000;
                    }
                }
            }
        }
    }
}

/// The air of a day or a night.
#[derive(Clone, Copy)]
pub struct Air {
    pub top: Ink,
    pub mid: Ink,
    pub low: Ink,
    pub far: [Ink; 2],
    pub hill: [Ink; 2],
    pub near: [Ink; 2],
    pub cloud: [Ink; 2],
    pub mark: Ink,
}

#[must_use]
pub const fn air(night: bool) -> Air {
    if night {
        Air { top: 0x15_1C_3C, mid: 0x20_2B_58, low: 0x31_40_76, far: [0x2C_3A_6E, 0x40_52_8C], hill: [0x24_30_62, 0x35_46_7E], near: [0x1C_2A_50, 0x2A_3D_68],
              cloud: [0x35_44_7A, 0x5C_70_AC], mark: 0x7E_93_D0 }
    } else {
        Air { top: 0x7F_B4_D8, mid: 0xEC_E8_DC, low: 0xF6_E2_C6, far: [0xA3_BF_D2, 0xCF_DE_E0], hill: [0x5E_93_BE, 0x9F_C2_D8], near: [0x79_A8_86, 0xA9_CB_98],
              cloud: [0xFD_FA_F2, 0xB9_CB_D6], mark: 0x3C_5E_80 }
    }
}

/// The air down to `foot`, in the bands of a woodblock print, stars by night.
pub fn sky(p: &mut Sheet, a: &Air, foot: i32, night: bool) {
    let w = p.w;
    let bands = [a.top, mix(a.top, a.mid, 0.22), mix(a.top, a.mid, 0.46), mix(a.top, a.mid, 0.72), a.mid, mix(a.mid, a.low, 0.5), a.low];
    p.dots(0, 0, w, foot, |x, y| {
        // bands of flat colour, and only between two of them a screen
        let k = part(y, foot) * 5.4;
        let next = usize::from(((k.fract() - 0.42) * 1.72) > bayer(x >> 1, y >> 1));
        Some(bands[(k as usize + next).min(6)])
    });
    if night {
        for i in 0..w * foot / 5200 {
            let (x, y, s) = ((hash(i, 1, 8) * w as f32) as i32, (hash(i, 2, 8) * foot as f32 * 0.8) as i32, hash(i, 3, 8));
            let c = mix(a.mid, if s > 0.8 { 0xF6_DB_A0 } else { 0xE6_EC_FF }, 0.35 + 0.65 * s);
            p.rect(x, y, if s > 0.7 { 2 } else { 1 }, if s > 0.7 { 2 } else { 1 }, c);
            if s > 0.95 {
                p.rect(x - 2, y, 6, 2, c);
                p.rect(x, y - 2, 2, 6, c);
            }
        }
    }
}

/// The sun, or the moon with its craters, and a halo of dots that thins out.
pub fn disc(p: &mut Sheet, x: i32, y: i32, r: i32, night: bool, hot: bool) {
    let c = if night { 0xF4_EC_D8 } else if hot { 0xC4_40_2A } else { 0xD9_5B_3C };
    let halo = r / 2 + 6;
    p.oval(x, y, r + halo, r + halo, |i, j, d| {
        let q = d * (r + halo) as f32 - r as f32;
        if q <= 0.0 { Some(c) } else { (bayer(i >> 1, j >> 1) < 0.62 * (1.0 - q / halo as f32) && hash(i, j, 5) < 0.75).then_some(mix(c, if night { 0x20_2B_58 } else { 0xF3_DC_C0 }, 0.35)) }
    });
    if night {
        for (dx, dy, k) in [(-5, -4, 4), (6, 3, 3), (-2, 7, 2), (4, -8, 2)] {
            p.oval(x + dx * r / 18, y + dy * r / 18, k * r / 14 + 2, k * r / 14 + 2, |_, _, _| Some(0xCF_CB_CE));
        }
    }
}

/// A flat-footed cloud, shaded below in dots.
pub fn cloud(p: &mut Sheet, x: i32, y: i32, long: i32, seed: i32, [c, low]: [Ink; 2]) {
    for i in (0..long).step_by(2) {
        let u = part(i, long) * 2.0 - 1.0;
        let high = ((long as f32 * 0.13 + 6.0) * (1.0 - u * u).max(0.0).sqrt() * (0.55 + 0.45 * noise(i as f32 / 11.0, seed)) * 1.5) as i32;
        p.dots(x + i, y - high, x + i + 2, y, |a, b| {
            let k = part(y - b, high.max(1));
            let by = bayer(a >> 1, b >> 1);
            (by < 1.5 - u.abs() * 0.9).then_some(if k < 0.5 && by < 0.62 - k { low } else { c })
        });
    }
}

/// A letter of the scenery, a point to a dot, half as thick as the things that stand there.
pub fn letter(p: &mut Sheet, pool: Pool, rank: f32, x: i32, y: i32, c: Ink) {
    for (j, row) in (0..).zip(rows(pool.pick(rank))).filter(|(_, r)| *r != 0) {
        (0..12).filter(|i| row >> (11 - i) & 1 == 1).for_each(|i| p.rect(x + i, y + j, 1, 1, c));
    }
}

/// A range of hills whose crest is `top`, lit from `sun`, its slopes written in letters.
pub fn range(p: &mut Sheet, x0: i32, x1: i32, foot: i32, sun: i32, [col, lit]: [Ink; 2], ink: Ink, seed: i32, top: impl Fn(i32) -> i32) {
    let edge = mix(col, ink, 0.55);
    for x in (x0..x1).step_by(2) {
        let from = even(top(x));
        let slope = (top(x + 6) - top(x - 6)) * (x - sun).signum();
        let shaded = if slope > 1 { 0.34 } else if slope < -1 { 0.86 } else { 0.60 };
        p.dots(x, from, x + 2, foot, |x, y| {
            let gully = noise((x as f32).mul_add(0.055, y as f32 * 0.035), seed + 5);
            let dark = shaded + (gully - 0.5) * 0.9 - part(y - from, (foot - from).max(60)) * 0.30;
            Some(if y < from + 2 { edge } else if bayer(x >> 1, y >> 1) < dark { col } else { lit })
        });
    }
    let pen = mix(col, ink, 0.42);
    let mut x = x0 + 2;
    while x < x1 - 8 {
        let y = top(x + 5);
        let fall = top(x + 10) - top(x);
        let pool = if fall < -4 { Pool::Rise } else if fall > 4 { Pool::Fall } else { Pool::Hira };
        for row in 0..((foot - y - 12) / 26).clamp(0, 4) {
            if hash(x, row, seed) < 0.62 - row as f32 * 0.14 {
                letter(p, pool, hash(x, row, seed + 1), x + (hash(x, row, seed + 2) * 6.0) as i32, y + 5 + row * 24 + (hash(row, x, seed) * 8.0) as i32, pen);
            }
        }
        x += 13;
    }
}

/// Grass that comes nearer from `y0` to `y1`, flowers in it.
pub fn meadow(p: &mut Sheet, r: Rect, seed: i32) {
    let deep = 900.0;
    p.dots(r.x, r.y, r.x + r.w, r.y + r.h, |x, y| {
        let d = (y - r.y + 14) as f32;
        let (z, u) = (deep / d, d * 0.05);
        let across = x as f32 / u;
        let g = (u / 3.0).log2().round().exp2();
        let n = hash((across * g) as i32, (z * (deep / (z * z) / 2.4).log2().round().exp2()) as i32, seed);
        let patch = noise(x as f32 * 0.02 + z * 0.4, seed + 1) + noise(y as f32 * 0.05 - x as f32 * 0.008, seed + 2);
        Some(if n < 0.022 { CREAM } else if n < 0.034 && patch > 0.9 { 0xE9_A3_B4 } else if n < 0.044 { 0xEF_C9_4F }
        else if n < 0.20 + patch * 0.16 { MEADOW[3] } else if n < 0.52 { MEADOW[2] } else if n > 0.93 { MEADOW[1] } else { MEADOW[0] })
    });
}

/// Grass seen from above, the same near and far.
pub fn lawn(p: &mut Sheet, r: Rect, seed: i32) {
    p.dots(r.x, r.y, r.x + r.w, r.y + r.h, |x, y| {
        let n = hash(x >> 2, y >> 1, seed);
        let patch = noise2(x as f32 * 0.018, y as f32 * 0.026, seed + 1);
        Some(if n < 0.008 { CREAM } else if n < 0.013 && patch > 0.5 { 0xE9_A3_B4 } else if n < 0.017 { 0xEF_C9_4F }
        else if n < 0.05 + patch * 0.26 { MEADOW[3] } else if n < 0.30 + patch * 0.3 { MEADOW[2] } else if n > 0.95 { MEADOW[1] } else { MEADOW[0] })
    });
}

/// A trodden way through `inside`.
pub fn trodden(p: &mut Sheet, r: Rect, seed: i32, inside: impl Fn(i32, i32) -> f32) {
    p.dots(r.x, r.y, r.x + r.w, r.y + r.h, |x, y| {
        let (n, d) = (hash(x >> 2, y >> 1, seed), inside(x, y));
        (d + (n - 0.5) * 6.0 > 0.0).then(|| if d < 3.0 { MEADOW[3] } else if n < 0.10 { 0xC4_B2_8E } else if n < 0.30 { 0xDC_CC_AA } else if n > 0.96 { 0xF6_EE_DC } else { 0xEC_E0_C6 })
    });
}

/// A fence: posts, and two rails between them.
pub fn fence(p: &mut Sheet, x0: i32, x1: i32, foot: i32, high: i32, c: [Ink; 4]) {
    for y in [foot - high * 3 / 4, foot - high * 3 / 8] {
        p.rect(x0, even(y), x1 - x0, 8, c[3]);
        p.rect(x0, even(y) + 2, x1 - x0, 4, c[0]);
        p.rect(x0, even(y) + 2, x1 - x0, 2, c[1]);
    }
    for x in (x0..=x1 - 8).step_by(74) {
        p.slab(Rect::new(even(x), foot - high, 10, high), c);
        p.rect(even(x) + 2, foot - high - 2, 6, 2, c[3]);
    }
}

/// A bed of leaves: lit where the sun is, in clumps.
pub fn crown(p: &mut Sheet, x: i32, y: i32, rx: i32, ry: i32, seed: i32, [c, lit, low, line]: [Ink; 4]) {
    p.oval(x, y, rx, ry, |i, j, d| {
        let lump = noise((i as f32).mul_add(0.16, seed as f32), seed) * 0.5 + noise((j as f32).mul_add(0.2, i as f32 * 0.05), seed + 3) * 0.5;
        if d > 0.80 + lump * 0.26 {
            return None;
        }
        let k = part(j - y, ry) * 0.55 + part(i - x, rx) * 0.30 + (lump - 0.5) * 1.3 + (hash(i, j, seed) - 0.5) * 0.42;
        Some(if d > 0.78 + lump * 0.16 && k > 0.0 { line } else if k > 0.34 { low } else if k < -0.24 { lit } else { c })
    });
}

pub fn bush(p: &mut Sheet, x: i32, foot: i32, r: i32, c: [Ink; 4]) {
    crown(p, x, foot - r * 2 / 3, r, r * 4 / 5, x, c);
}

/// A tree on `foot`, `tall` high.
pub fn tree(p: &mut Sheet, x: i32, foot: i32, tall: i32, c: [Ink; 4]) {
    let t = (tall / 14).max(4) & !1;
    p.rect(x - t / 2, foot - tall / 2, t, tall / 2, WALNUT[2]);
    p.rect(x - t / 2, foot - tall / 2, 2, tall / 2, WALNUT[0]);
    p.rect(x - t / 2 - 2, foot - 4, t + 4, 4, WALNUT[2]);
    let r = tall * 3 / 10;
    for (dx, dy, k, seed) in [(-r / 2, 0, 9, 1), (r / 2, 2, 9, 2), (0, -r * 2 / 3, 10, 3)] {
        crown(p, x + dx, foot - tall * 5 / 8 + dy, r * k / 10, r * k / 11, seed + x, c);
    }
}

/// A cypress, `high` of dots high; its colour says what it likes.
pub fn cypress(p: &mut Sheet, x: i32, foot: i32, wide: i32, high: i32, [c, lit, low, line]: [Ink; 4]) {
    p.rect(x + wide / 2 - 1, foot - 4, 2, 4, WALNUT[3]);
    p.dots(x, foot - 4 - high, x + wide, foot - 4, |i, j| {
        let k = part(foot - 4 - j, high.max(2));
        let half = (wide as f32 / 2.0) * (1.0 - k).powf(0.6) * (0.35 + 0.65 * ((1.0 - k) * 3.0 + 0.4).min(1.0));
        let d = (i + 1 - x) as f32 - wide as f32 / 2.0;
        if d.abs() > half.max(1.0) { return None; }
        Some(if d > half - 2.0 && half > 2.0 { line } else if d < -half * 0.2 && hash(i, j, 3) < 0.75 { lit } else if hash(i, j, 4) < 0.3 { low } else { c })
    });
}

/// Tufts along a line, so that nothing stands on a bare edge.
pub fn tufts(p: &mut Sheet, x0: i32, x1: i32, y: i32, seed: i32) {
    for x in (x0..x1).step_by(6).filter(|x| hash(*x, seed, 1) < 0.55) {
        let c = MEADOW[2 + usize::from(hash(x, seed, 2) < 0.5)];
        p.rect(even(x), y - 4, 2, 4, c);
        p.rect(even(x) + 2, y - 6, 2, 6, LEAF[0]);
        p.rect(even(x) + 4, y - 2, 2, 2, c);
    }
}

/// A shadow on the ground, in dots.
pub fn shadow(p: &mut Sheet, x: i32, y: i32, rx: i32, ry: i32) {
    let w = p.w;
    let mut at = Vec::new();
    p.oval(x, y, rx, ry, |i, j, d| { if bayer(i >> 1, j >> 1) < 0.95 - d * 0.55 { at.push((i, j)); } None });
    for (i, j) in at {
        for o in 0..4 {
            let q = ((j + o / 2) * w + i + o % 2) as usize;
            if let Some(c) = p.px.get_mut(q) {
                let f = |s: u32, k: u32| ((*c >> s & 255) * k >> 8) << s;
                *c = *c & 0xff00_0000 | f(0, 168) | f(8, 176) | f(16, 186);
            }
        }
    }
}

/// Bricks or shingles in courses, `long` by `high` each, a few of them lighter or darker.
pub fn courses(p: &mut Sheet, r: Rect, long: i32, high: i32, [c, lit, low, line]: [Ink; 4], inside: impl Fn(i32, i32) -> bool) {
    p.dots(r.x, r.y, r.x + r.w, r.y + r.h, |x, y| {
        if !inside(x, y) { return None; }
        let (dy, row) = ((y - r.y) % high, (y - r.y) / high);
        let dx = x - r.x + row % 2 * (long / 2 & !1);
        let n = hash(dx / long, row, r.x);
        Some(if dy >= high - 2 || dx % long < 2 { line } else if dy < 2 && n < 0.7 { lit } else if n < 0.24 { low } else if n > 0.88 { lit } else { c })
    });
}

/// Boards side by side, standing or lying, each `wide`, with grain and nails.
pub fn boards(p: &mut Sheet, r: Rect, wide: i32, standing: bool, [c, lit, low, line]: [Ink; 4]) {
    p.dots(r.x, r.y, r.x + r.w, r.y + r.h, |x, y| {
        let (a, b) = if standing { (x - r.x, y - r.y) } else { (y - r.y, x - r.x) };
        let (n, k) = (a / wide, a % wide);
        let end = !standing && (b + n * 146) % 310 < 2;
        let grain = hash(b / 14 + n * 9, n * 31 + k / 4, 3) < 0.10;
        Some(if k < 2 || end { mix(low, line, 0.55) } else if k < 4 { mix(c, lit, 0.7) } else if grain { mix(c, low, 0.7) } else if hash(n, 5, r.x) < 0.3 { mix(c, low, 0.25) } else { c })
    });
}

/// Rubble: rounded stones in rows.
pub fn stones(p: &mut Sheet, r: Rect, high: i32, [c, lit, low, line]: [Ink; 4]) {
    p.dots(r.x, r.y, r.x + r.w, r.y + r.h, |x, y| {
        let row = (y - r.y) / high;
        let dy = (y - r.y) % high;
        let long = high * 2 - 2;
        let dx = x - r.x + (hash(row, 1, r.x) * long as f32) as i32 / 2 * 2;
        let (n, dx) = (hash(dx / long, row, 11), dx % long);
        let corner = (dx < 4 || dx >= long - 2) && (dy < 2 || dy >= high - 4);
        Some(if dx < 2 || dy >= high - 2 || corner { line } else if dy < 2 { lit } else if n < 0.3 { low } else if n > 0.8 { mix(c, lit, 0.6) } else { c })
    });
}

pub const MIMI: Who = Who::Mimi;
pub const MOMO: Who = Who::Momo;

/// A cat with its feet at (`x`, `y`), clothes and all. Scene matter: paint it before [`night`].
pub fn cat(p: &mut Sheet, who: Who, act: Act, (x, y): (i32, i32), t: f32, left: bool, wear: Wear, dark: bool) {
    let mut f = Frame::new(76, 60);
    let moon = dots::ink(0xE6_F0_FF);
    let mut look = Look { t, flip: left, wear, ..Look::default() };
    if dark {
        (look.rim, look.light.ink) = (Some(moon), moon);
    }
    draw(&mut f, who, &act.pose(t), 38, 50, &look);
    for (i, c) in (0..).zip(&f.px).filter(|(_, c)| **c >> 24 != 0) {
        p.rect(even(x) + (i % 76 - 38) * 2, even(y) + (i / 76 - 50) * 2, 2, 2, dots::ink(c & 0xff_ffff));
    }
}

/// Eases `k`, 0 to 1.
#[must_use]
pub fn ease(k: f32) -> f32 {
    smooth(k)
}
