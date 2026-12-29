//! What every place is printed with: paper, ink, a screen of blue dots, one red. Things that stand in the land are dots; the land
//! itself is type ([`crate::set`]). Lengths are in units ([`Frame::unit`]), a phone's picture
//! being 201 of them wide and 150 high.

use crate::dots::{bayer, hash, ink, lerp, mix, noise, noise2, plane, smooth, Frame, Ink};
use crate::set::{middle, Pool, Set, EM};

/// Where the first row of letters begins, in units: from here down the ink of the letters is theirs alone.
pub const KEYS: f32 = 42.0;

/// The inks of a print.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Inks {
    pub paper: Ink,
    pub ink: Ink,
    pub red: Ink,
    pub blue: Ink,
    pub green: Ink,
    pub pink: Ink,
    pub gold: Ink,
    pub orange: Ink,
    /// The disc: the sun by day, the moon by night.
    pub disc: Ink,
    /// The dots of the air at night, darker and paler.
    pub air: Ink,
    pub pale: Ink,
}

impl Inks {
    #[must_use]
    pub fn of(night: bool) -> Self {
        if night {
            Self { paper: ink(0x151413), ink: ink(0xe9e4d6), red: ink(0xe2573a), blue: ink(0x6fa9e6), green: ink(0x7cc08a), pink: ink(0xf29db3), gold: ink(0xf3c64e), orange: ink(0xf39a4a), disc: ink(0xe9e4d6), air: ink(0x2b3554), pale: ink(0x4a5c8c) }
        } else {
            Self { paper: ink(0xece8dc), ink: ink(0x1e1c1a), red: ink(0xc4402a), blue: ink(0x2f6da8), green: ink(0x4e8b57), pink: ink(0xde7c95), gold: ink(0xd29a22), orange: ink(0xdd7a2b), disc: ink(0xc4402a), air: ink(0x9db9d0), pale: ink(0x6f98bc) }
        }
    }

    /// The same for the land behind letters that stand on it without caps: every one of them at least three times as light as the
    /// letters by day, and as dark by night.
    #[must_use]
    pub fn land(night: bool) -> Self {
        let c = Self::of(night);
        if night {
            Self { ink: ink(0x74819f), red: ink(0xd64a30), blue: ink(0x4a80bd), green: ink(0x4c8d60), pink: ink(0xc05f7c), gold: ink(0xa37b29), orange: ink(0xbe672a), disc: ink(0x74819f), ..c }
        } else {
            Self { ink: ink(0x5b6a7c), ..c }
        }
    }
}

/// From where and when a place is seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub night: bool,
    /// Seconds. What moves by itself moves by this.
    pub t: f32,
    /// How far the cats have walked, in units.
    pub walk: f32,
    /// Pixels of the screen to a dot.
    pub fine: i32,
    /// Keys and words stand on sheets of paper: more contrast was asked for.
    pub plain: bool,
    /// How many dots in from the left, top, right and bottom the land thins out ([`crate::set::gone`]).
    pub seam: [f32; 4],
}

impl Default for View {
    fn default() -> Self {
        Self { night: false, t: 0.0, walk: 0.0, fine: 6, plain: false, seam: [0.0; 4] }
    }
}

pub struct Press<'a> {
    pub f: &'a mut Frame,
    pub type_: &'a mut Vec<Set>,
    pub v: View,
    /// What the land is printed in, and what stands higher than [`KEYS`].
    pub c: Inks,
    pub high: Inks,
    pub u: f32,
    /// The picture in units: how wide it is, and where its foot is, 150 or lower.
    pub wide: f32,
    pub foot: f32,
    /// Where the sheet is darkest at night, in dots.
    pub horizon: f32,
}

/// A cell of a page of type: which it is in the land, where its middle lies in dots, how near it is, and numbers of its own.
#[derive(Clone, Copy, Debug)]
pub struct Cell {
    pub i: i32,
    pub r: i32,
    pub x: f32,
    pub y: f32,
    /// Across the land, in units.
    pub wx: f32,
    /// From the top of the page (0) to its foot (1).
    pub k: f32,
    pub h: f32,
    /// High inside a word, low between two.
    pub word: f32,
}

/// What stands in a cell: from which pool, how dark, in which ink, and by how many pixels it is lifted.
#[derive(Clone, Copy, Debug)]
pub struct Stand {
    pub pool: Pool,
    pub rank: f32,
    pub ink: Ink,
    pub lift: i32,
}

/// A body of land: how it is set and shaded. Heights are in units from the top.
#[derive(Clone, Copy, Debug)]
pub struct Land {
    pub seed: i32,
    /// Where it ends, and the height its lines lie down to.
    pub foot: f32,
    pub level: f32,
    pub plane: u8,
    pub pace: f32,
    pub pool: Pool,
    /// How much of it is type, and how much of that in the tint.
    pub tone: f32,
    pub tint: Ink,
    pub tinted: f32,
    pub lead: i32,
    /// How dark the screen on its far side is, and where the sun stands, in units across.
    pub shade: f32,
    pub sun: f32,
    pub edge: bool,
}

/// Low hills: a height along them, 0 to 1.
#[must_use]
pub fn downs(x: f32, wide: f32, seed: i32) -> f32 {
    let a = x / wide;
    noise(a, seed) * 0.66 + noise(a * 2.4 + 5.0, seed + 1) * 0.26 + noise(a * 6.0, seed + 2) * 0.08
}

/// Peaks: straight flanks that meet in points.
#[must_use]
pub fn peaks(x: f32, wide: f32, seed: i32) -> f32 {
    let mut best = 0.0_f32;
    for (k, share) in [(1.0_f32, 1.0_f32), (2.3, 0.62)] {
        let a = x * k / wide;
        let i = a.floor() as i32;
        for j in i - 1..=i + 1 {
            let at = j as f32 + 0.5 + 0.55 * (hash(j, 1, seed + k as i32) - 0.5);
            let high = share * (0.55 + 0.45 * hash(j, 2, seed + k as i32));
            best = best.max(high - (a - at).abs() * (0.95 + 0.4 * hash(j, i32::from(a > at), seed + 3)));
        }
    }
    (best + 0.035 * noise(x * 0.5, seed + 4)).max(0.0)
}

/// Whether a dot belongs to something that stands on the land.
#[must_use]
pub fn figure(raw: u32) -> bool {
    (raw >> 24) & 1 == 1 && (raw >> 24) as u8 > plane::DISC
}

/// A dot of the bare sheet.
#[must_use]
pub fn blank(x: i32, y: i32, horizon: f32, night: bool, c: &Inks) -> Ink {
    let k = (y as f32 / horizon).min(1.0);
    if night && bayer(x, y) < 0.08 + 0.55 * k.powf(1.7) { c.air } else { c.paper }
}

impl<'a> Press<'a> {
    #[must_use]
    pub fn new(f: &'a mut Frame, type_: &'a mut Vec<Set>, v: View, c: Inks, high: Inks) -> Self {
        let u = f.unit();
        let (wide, foot) = (f.w as f32 / u, (f.h as f32 / u).max(150.0));
        Self { f, type_, v, c, high, u, wide, foot, horizon: 0.0 }
    }

    /// Where something stands of which there is one, given for a picture 201 units wide.
    #[must_use]
    pub fn one(&self, x: f32) -> f32 {
        x * self.wide / 201.0
    }

    /// How many there are of what is scattered over the picture, given for one 201 units wide.
    #[must_use]
    pub fn many(&self, n: i32) -> i32 {
        (n as f32 * self.wide / 201.0).round() as i32
    }

    #[must_use]
    pub fn s(&self, v: f32) -> f32 {
        v * self.u
    }

    /// The inks of what stands on a height, all of it, in units: only what stands clear above the letters has their ink.
    #[must_use]
    pub fn at(&self, foot: f32) -> &Inks {
        if foot <= KEYS { &self.high } else { &self.c }
    }

    /// How many whole dots something has passed by that moves at `pace` of the cats.
    #[must_use]
    pub fn gone(&self, pace: f32) -> i32 {
        (self.v.walk * pace * self.u).floor() as i32
    }

    /// The places of things that stand every `each` units and pass by at `pace`: (which, where in dots).
    pub fn stand(&self, each: f32, pace: f32, reach: f32) -> impl Iterator<Item = (i32, f32)> + use<> {
        let (e, g, r) = (self.s(each), self.gone(pace) as f32, self.s(reach));
        let (a, b) = (((g - r) / e).floor() as i32, ((g + self.f.w as f32 + r) / e).ceil() as i32);
        (a..=b).map(move |i| (i, (i as f32 * e - g).floor()))
    }

    /// An ink as it is seen from `far` away, 0 to 1.
    #[must_use]
    pub fn far(&self, c: Ink, far: f32) -> Ink {
        mix(c, if self.v.night { self.c.pale } else { self.c.paper }, far)
    }

    /// A sheet of paper; at night the air over the land glows a little, more towards `horizon`.
    pub fn sheet(&mut self, horizon: f32) {
        self.f.plane = plane::SKY;
        self.horizon = self.s(horizon);
        let (w, h, hz, night, c) = (self.f.w, self.f.h, self.horizon, self.v.night, self.c);
        self.f.each(0, 0, w, h, |x, y| Some(blank(x, y, hz, night, &c)));
    }

    pub fn stars(&mut self, n: i32, down: f32, seed: i32) {
        if !self.v.night {
            return;
        }
        for i in 0..self.many(n) {
            let (a, b, k) = (hash(i, 1, seed), hash(i, 2, seed), hash(i, 3, seed));
            let (x, y) = (a * self.f.w as f32, b * self.s(down));
            let wink = (self.v.t * (0.6 + k) + i as f32).sin();
            if wink > -0.7 {
                self.letter(x, y, Pool::Star, k * 0.7 + 0.3 * wink.max(0.0), if i % 6 == 0 { self.high.gold } else { mix(self.c.pale, self.at(y / self.u).ink, 0.3 + 0.7 * k) }, plane::SKY, k > 0.9);
            }
        }
    }

    /// The sun or the moon. Round it lie dots of its own ink, fewer and fewer.
    pub fn disc(&mut self, x: f32, y: f32, r: f32, floor: f32) {
        let (cx, cy, rr, c) = (self.s(x), self.s(y), self.s(r), self.high.disc);
        let reach = rr * 0.75;
        let old = self.f.floor;
        self.f.floor = old.min(self.s(floor) as i32);
        self.f.plane = plane::SKY;
        self.f.oval(cx, cy, rr + reach, rr + reach, |i, j, d| {
            let q = (d * (rr + reach) - rr) / reach;
            (q > 0.0 && (i + j) & 1 == 0 && hash(i, j, 5) < (1.0 - q).powi(3) * 0.8).then_some(c)
        });
        self.f.plane = plane::DISC;
        self.f.oval(cx, cy, rr, rr, |_, _, _| Some(c));
        if self.v.night {
            let mark = mix(c, self.c.pale, 0.30);
            for (a, b, q) in [(-0.38, -0.30, 0.24), (0.30, -0.42, 0.14), (0.14, 0.12, 0.28), (-0.30, 0.42, 0.16), (0.52, 0.34, 0.11)] {
                self.f.oval(cx + a * rr, cy + b * rr, q * rr * 1.15, q * rr, |i, j, d| (bayer(i, j) < 0.9 - d * 0.55).then_some(mark));
            }
        }
        self.f.floor = old;
    }

    /// One letter with its middle at a dot. Among the letters of the keys it is hair thin, unless those have caps of their own.
    #[allow(clippy::too_many_arguments)]
    pub fn letter(&mut self, x: f32, y: f32, pool: Pool, rank: f32, ink: Ink, plane: u8, bold: bool) {
        let q = self.v.fine as f32;
        self.type_.push(Set { x: (x * q) as i32 - EM / 2, y: (y * q) as i32 - EM / 2, glyph: pool.pick(rank), ink, plane, bold: bold && (y <= self.s(KEYS) || self.c == self.high) });
    }

    /// Sets a page of type between two heights. The rows near the foot pass faster, by whole dots.
    pub fn page(&mut self, y0: f32, y1: f32, lead: i32, pace: (f32, f32), plane: u8, mut f: impl FnMut(&Self, Cell) -> Option<Stand>) {
        let q = self.v.fine;
        let (top, foot) = ((self.s(y0) * q as f32) as i32, ((self.s(y1) * q as f32) as i32).min(self.f.floor * q));
        let rows = (foot - top) / lead;
        for r in 0..=rows {
            let y = top + r * lead;
            let k = r as f32 / rows.max(1) as f32;
            let gone = self.gone(lerp(pace.0, pace.1, k)) * q;
            let (a, b) = (gone.div_euclid(EM), (gone + self.f.w * q).div_euclid(EM));
            for i in a..=b {
                let x = i * EM - gone;
                let word = noise(i as f32 * 0.42 + r as f32 * 17.3, 31) * 0.72 + hash(i, r, 32) * 0.28;
                let mid = |v: i32| (v + EM / 2) as f32 / q as f32;
                let cell = Cell { i, r, x: mid(x), y: mid(y), wx: i as f32 * EM as f32 / q as f32 / self.u, k, h: hash(i, r, 33), word };
                if let Some(s) = f(self, cell) {
                    self.type_.push(Set { x, y: y - s.lift, glyph: s.pool.pick(s.rank), ink: s.ink, plane, bold: false });
                }
            }
        }
    }

    /// A hair line from one place to another, in units: flat pieces of type three pixels long, or points where it is steep, set so
    /// close that they are one line.
    pub fn hair(&mut self, a: (f32, f32), b: (f32, f32), plane: u8, ink: Ink) {
        let q = self.v.fine as f32 * self.u;
        let (dx, dy) = ((b.0 - a.0) * q, (b.1 - a.1) * q);
        let glyph = if dy.abs() > dx.abs() { Pool::Star.pick(0.0) } else { Pool::Flat.pick(0.0) };
        let ((mx, my), count) = (middle(glyph), (dx.abs().max(dy.abs()) / 2.0).ceil().max(1.0));
        for k in 0..count as i32 {
            let k = (k as f32 + 0.5) / count;
            self.type_.push(Set { x: (a.0 * q + dx * k) as i32 - mx, y: (a.1 * q + dy * k) as i32 - my, glyph, ink, plane, bold: false });
        }
    }

    /// Writes the line along which `f` is 0, between two heights, in the smallest pieces of type. `f` and `ink` are asked in
    /// units of the picture.
    pub fn trace(&mut self, y0: f32, y1: f32, plane: u8, f: impl Fn(f32, f32) -> f32, ink: impl Fn(f32, f32) -> Option<Ink>) {
        let q = self.v.fine as f32 * self.u;
        let step = EM as f32 / q;
        let across = ((self.wide / step) as usize + 2).min(Frame::MAX as usize * 2);
        let mut above = [0.0_f32; Frame::MAX as usize * 2 + 1];
        (0..=across).for_each(|i| above[i] = f(i as f32 * step, y0));
        for r in 1..=((y1.min(self.f.floor as f32 / self.u) - y0) / step) as i32 {
            let y = y0 + r as f32 * step;
            let mut left = f(0.0, y);
            for i in 0..across {
                let (a, b, c, d) = (above[i], above[i + 1], left, f((i + 1) as f32 * step, y));
                (above[i], left) = (c, d);
                if (a > 0.0) == (b > 0.0) && (a > 0.0) == (c > 0.0) && (a > 0.0) == (d > 0.0) {
                    continue;
                }
                // where it comes into the cell and where it leaves it, 0 to 1 across and down
                let cut = |a: f32, b: f32| ((a > 0.0) != (b > 0.0)).then(|| a / (a - b));
                let sides = [cut(a, b).map(|k| (k, 0.0)), cut(c, d).map(|k| (k, 1.0)), cut(a, c).map(|k| (0.0, k)), cut(b, d).map(|k| (1.0, k))];
                let mut ends = sides.into_iter().flatten();
                let (Some(m), Some(n)) = (ends.next(), ends.next()) else { continue };
                let (x, y) = (i as f32 * step, y - step);
                let Some(ink) = ink(x + (m.0 + n.0) / 2.0 * step, y + (m.1 + n.1) / 2.0 * step) else { continue };
                self.hair((x + m.0 * step, y + m.1 * step), (x + n.0 * step, y + n.1 * step), plane, ink);
            }
            above[across] = left;
        }
    }

    /// A figure cut in ink: `#` ink, `o` paper, any other letter from `more`.
    pub fn figure(&mut self, rows: &[&str], x: f32, y: f32, plane: u8, flip: bool, more: &[(u8, Ink)]) {
        self.f.plane = plane;
        let mut inks = [(b'#', self.at((y - 1.0) / self.u).ink); 8];
        inks[1] = (b'o', self.c.paper);
        inks[2..2 + more.len()].copy_from_slice(more);
        let w = rows.iter().map(|r| r.len()).max().unwrap_or(0) as f32;
        self.f.sprite(rows, (x - w / 2.0).round() as i32, y.round() as i32 - rows.len() as i32, &inks, 1, flip);
    }

    /// Clouds set in letters: round tops, a few words on the flat base, and a thin screen under them.
    pub fn clouds(&mut self, seed: i32, n: i32, y0: f32, y1: f32) {
        let q = self.v.fine as f32;
        let n = self.many(n);
        for i in 0..n {
            let (a, b, s) = (hash(i, 1, seed), hash(i, 2, seed), 0.7 + 0.7 * hash(i, 3, seed));
            let wide = 30.0 * s;
            let span = self.wide + wide * 2.0;
            // it drifts by whole letters
            let step = EM as f32 / q / self.u;
            let x = (((a * span + self.v.t * (0.7 + 0.6 * b) - self.v.walk * 0.05) / step).floor() * step).rem_euclid(span) - wide;
            let y = lerp(y0, y1, (i as f32 + b) / n as f32);
            let line = self.far(self.high.ink, 0.45);
            let (paper, blue) = (self.c.paper, self.c.air);
            let top = |k: f32| (1.0 - k * k).max(0.0).sqrt() * wide * 0.20 * (0.62 + 0.38 * (k * 5.0 + seed as f32 + i as f32).sin()) + 0.6;
            let (cx, cy, w) = (self.s(x), self.s(y), self.s(wide / 2.0));
            let u = self.u;
            self.f.plane = plane::CLOUD;
            for j in (cy - wide * 0.3 * u) as i32..=cy as i32 {
                for i in (cx - w) as i32..(cx + w) as i32 {
                    let k = (i as f32 + 0.5 - cx) / w;
                    let up = (cy - j as f32) / u;
                    // it is written across the sun and does not bite a piece out of it
                    if k.abs() < 1.0 && up < top(k) && j >= 0 && self.f.plane_at(i, j) != plane::DISC {
                        self.f.dot(i, j, if up < top(k) * 0.42 && i & 1 == 0 && j & 1 == 0 { blue } else { paper });
                    }
                }
            }
            let m = (w * 2.0 * q / EM as f32) as i32;
            for c in 0..=m {
                let k = c as f32 / m as f32 * 2.0 - 1.0;
                let up = top(k);
                let slope = top(k - 0.08) - top(k + 0.08);
                let pool = if slope < -0.35 { Pool::Rise } else if slope > 0.35 { Pool::Fall } else { Pool::Crest };
                self.letter(cx + k * w, cy - up * u, pool, hash(c, i, seed + 4), line, plane::CLOUD, false);
                if hash(c, i, seed + 5) < 0.7 && k.abs() < 0.9 {
                    self.letter(cx + k * w, cy, Pool::Flat, hash(c, i, seed + 6), line, plane::CLOUD, false);
                }
            }
        }
    }

    /// Birds: a letter that beats its wings, or glides.
    pub fn birds(&mut self, n: i32, y: f32, seed: i32) {
        let c = self.far(self.high.ink, 0.15);
        for i in 0..n {
            let h = hash(i, 4, seed);
            let span = self.wide + 59.0;
            let x = self.wide + 29.0 - (self.v.t * (4.0 + h * 2.0) + h * span + i as f32 * 9.0).rem_euclid(span);
            let up = (self.v.t * (4.5 + h) + i as f32 * 1.7).sin();
            let y = y + i as f32 * 2.6 + (self.v.t * 0.7 + i as f32).sin() * 1.4;
            self.letter(self.s(x), self.s(y), Pool::Bird, if up > 0.25 { 0.05 } else if up > -0.4 { 0.9 } else { 0.5 }, c, plane::CLOUD, true);
        }
    }

    /// What stands on a shore, lying in the water under it: `of` says in which ink a dot of it is seen there, if it is. By day in short
    /// dashes, by night in a few long strokes. `scale`: how far up one looks for each step down.
    pub fn mirror(&mut self, shore: f32, deep: f32, scale: f32, share: f32, of: impl Fn(u32) -> Option<Ink>) {
        let (y0, w, u) = (self.s(shore) as i32, self.f.w, self.u);
        let (every, short, more) = if self.v.night { (3, 5.0, 9.0) } else { (1, 1.0, 3.0) };
        self.f.plane = plane::GROUND + plane::THING;
        for y in (y0 + 1..(y0 + self.s(deep) as i32).min(self.f.floor)).step_by(every) {
            let d = (y - y0) as f32 / u;
            let mut x = -((hash(y, 1, 195) * 9.0) as i32);
            while x < w {
                let len = (short + hash(x, y, 195) * more) as i32;
                let h = self.swell(x as f32 / u, d);
                let seen = self.f.raw(x + len / 2 + (h * 3.0) as i32, (y0 as f32 - 2.0 - d * scale * u) as i32);
                if let Some(c) = of(seen).filter(|_| hash(x, y, 196) < share * (1.0 - d / deep) + 0.25 * h) {
                    self.f.rect(x, y, len, 1, c);
                }
                x += len + i32::from(every > 1) * 2;
            }
        }
    }

    /// Its figures in the ink of water.
    pub fn shade(&mut self, shore: f32, deep: f32) {
        let c = self.c.blue;
        self.mirror(shore, deep, 1.1, 0.5, |seen| figure(seen).then_some(c));
    }

    /// How high the sea stands at a dot, -1 to 1: long swell coming in, shorter waves across it.
    #[must_use]
    pub fn swell(&self, wx: f32, down: f32) -> f32 {
        let t = self.v.t;
        let z = 13.0 * (1.0 + down * 0.11).ln();
        let p = wx / (7.0 + 0.16 * down);
        0.52 * (z * 1.55 - t * 1.25 + 1.3 * (p * 0.42 + 0.3 * z).sin()).sin() + 0.27 * (p * 1.15 + z * 0.55 - t * 0.85).sin() + 0.62 * (noise2(p * 0.55 + t * 0.06, z * 0.5 - t * 0.22, 27) - 0.5)
    }

    /// The sea from its shore to `foot`: rows of letters that rise and fall. A crest stands black, the back of a wave blue, a
    /// trough is left white. Under `sun` its light lies broken on whatever tilts towards it.
    pub fn sea(&mut self, shore: f32, foot: f32, sun: Option<(f32, f32)>) {
        let night = self.v.night;
        if night {
            let (air, w, y0) = (self.c.air, self.f.w, self.s(shore) as i32);
            let deep = self.s(foot - shore);
            self.f.plane = plane::GROUND;
            self.f.each(0, y0, w, self.f.floor, |x, y| (bayer(x, y) < 0.34 - 0.24 * (y - y0) as f32 / deep).then_some(air));
        }
        let (black, blue) = (self.c.ink, self.c.blue);
        self.page(shore, foot, EM + 1, (0.10, 1.0), plane::GROUND, |p, c| {
            let h = p.swell(c.wx, (c.y / p.u - shore).max(0.0)) + (c.h - 0.5) * 0.16;
            let near = c.k;
            let dim = 0.55 * (1.0 - near);
            let lift = (h * (1.0 + 4.5 * near)).round() as i32;
            let (pool, rank, ink, share) = if h > 0.44 {
                (Pool::Crest, c.h * 0.78, p.far(black, dim), 1.0)
            } else if h > 0.10 {
                (Pool::Swell, c.h, p.far(black, dim + 0.10), 0.96)
            } else if h > -0.30 {
                (if c.h < 0.8 { Pool::Swell } else { Pool::Trough }, c.h, p.far(blue, dim * 0.8), 0.80)
            } else {
                (Pool::Trough, c.h, p.far(blue, dim + 0.15), 0.36)
            };
            (c.word < 0.12 + share * 0.80).then_some(Stand { pool, rank, ink, lift })
        });
        if let Some((x, r)) = sun {
            self.glitter(shore, foot, x, r);
        }
    }

    /// The road that the sun or the moon, `r` wide at `x`, lays over water.
    pub fn glitter(&mut self, shore: f32, foot: f32, x: f32, r: f32) {
        let night = self.v.night;
        // broken light: a dash wherever the water leans the right way; by night fewer and longer ones
        let (cx, y0, u) = (self.s(x), self.s(shore) as i32, self.u);
        let (light, other) = (self.c.disc, self.c.blue);
        self.f.plane = plane::GROUND + plane::THING;
        let (every, least, most) = if night { (3, 4.0, 6.0) } else { (1, 1.0, 2.0) };
        for y in (y0 + 1..(self.s(foot) as i32).min(self.f.floor)).step_by(every) {
            let down = (y - y0) as f32 / u;
            let k = down / (foot - shore);
            let wide = (r * 0.42 + down * 0.36) * u;
            let mut i = (cx - wide * 1.2) as i32;
            while i < (cx + wide * 1.2) as i32 {
                let len = (least + hash(i, y, 43) * (most + 3.0 * k)) as i32;
                let off = (i as f32 - cx).abs() / wide;
                let h = self.swell(i as f32 / u, down) * 0.75 + (hash(i / 2, y, 44) - 0.5) * 0.95;
                if h > -0.16 + off * off * 0.72 + 0.22 * k {
                    let c = if hash(i, y, 45) < 0.09 { other } else { light };
                    self.f.rect(i, y, len, 1, c);
                }
                i += len + 1 + (hash(i, y, 46) * 2.0) as i32;
            }
        }
    }

    /// The line where land ends: ink with blades of grass over it, all leaning in the same wind.
    pub fn verge(&mut self, y: f32, pace: f32, plane_: u8, seed: i32, green: bool) {
        let (yy, g) = (self.s(y) as i32, self.gone(pace));
        let c = *self.at(y);
        for x in 0..self.f.w {
            let q = x + g;
            self.f.plane = plane_ + plane::THING;
            let bump = noise(q as f32 * 0.09, seed) > 0.62;
            self.f.dot(x, yy, c.ink);
            if bump {
                self.f.dot(x, yy - 1, c.ink);
            }
            let tall = hash(q, 1, seed);
            if tall > 0.74 {
                let gust = noise(q as f32 * 0.03 - self.v.t * 0.55, seed + 2);
                let n = 1 + ((tall - 0.74) * 14.0) as i32;
                let blade = if green && hash(q, 2, seed) < 0.6 { c.green } else { c.ink };
                for j in 1..=n {
                    let lean = if j > 1 { (gust * 1.7 * (j - 1) as f32 * 0.5).round() as i32 } else { 0 };
                    self.f.dot(x - lean, yy - j - i32::from(bump), blade);
                }
            }
        }
    }

    /// A rock in the near corner, its top catching the light.
    pub fn rock(&mut self, wide: f32, high: f32, seed: i32) {
        let (w, h, u) = (self.s(wide) as i32, self.f.h, self.u);
        let c = self.c;
        let body = if self.v.night { mix(c.paper, 0, 0.35) } else { c.ink };
        let edge = if self.v.night { c.pale } else { mix(c.ink, c.paper, 0.45) };
        self.f.plane = plane::FRONT;
        for x in 0..w {
            let k = x as f32 / w as f32;
            let top = (h as f32 - high * u * (1.0 - k.powf(1.5)) * (0.80 + 0.35 * noise(x as f32 * 0.16, seed)) - noise(x as f32 * 0.5, seed + 1) * 2.0) as i32;
            for y in top..h {
                let d = y - top;
                let crack = (noise(x as f32 * 0.22 + d as f32 * 0.30, seed + 3) - 0.5).abs() < 0.035 && d > 2;
                let lit = d == 0 && hash(x, 3, seed) < 0.75 || d == 1 && hash(x, 4, seed) < 0.25;
                self.f.dot(x, y, if lit || crack { edge } else { body });
            }
        }
    }

    /// A body of land from its crest down to `foot`. It hides what is behind; mist gathers over its crest; the side away from the
    /// sun is screened; and it is set in words whose lines run along the slope and lie down towards the foot.
    pub fn land(&mut self, l: &Land, top: impl Fn(f32) -> f32) {
        let (u, w, q, night, c) = (self.u, self.f.w, self.v.fine as f32, self.v.night, self.c);
        let g = self.gone(l.pace);
        let mut tops = [0.0_f32; Frame::MAX as usize + 9];
        (-4..w + 5).zip(&mut tops).for_each(|(x, t)| *t = top((x + g) as f32 / u));
        let at = |x: i32| tops[(x + 4).clamp(0, w + 8) as usize];
        let foot = (self.s(l.foot) as i32).min(self.f.floor);
        let far = (f32::from(plane::NEAR) - f32::from(l.plane)) / 4.0;
        let (mist, glow) = if night { (c.air, 0.14 + 0.36 * far) } else { (c.paper, 0.0) };
        for x in 0..w {
            let (t, slope) = (at(x), (at(x + 4) - at(x - 4)) / 8.0 * u);
            let y0 = (t * u) as i32;
            for y in (y0 - self.s(13.0) as i32).max(0)..y0.min(foot) {
                let k = 1.0 - (y0 - y) as f32 / self.s(13.0);
                let v = self.f.raw(x, y);
                let roll = 0.7 + 0.6 * noise((x + g) as f32 / u * 0.04 + self.v.t * 0.05, l.seed + 9);
                if (v >> 24) as u8 != plane::DISC && hash(x, y, 47) < k * k * 0.8 * roll {
                    self.f.plane = (v >> 24) as u8;
                    self.f.dot(x, y, mist);
                }
            }
            let away = if x as f32 / u < l.sun { slope } else { -slope };
            for y in y0.max(0)..foot {
                let d = (y - y0) as f32 / u;
                let shade = l.shade * smooth(0.5 - away * 1.7 - 0.25) * (1.0 - d / (l.foot - t).max(4.0)).max(0.0);
                self.f.plane = l.plane;
                let screen = x & 1 == 0 && y & 1 == 0 && hash(x / 2, y / 2, 48) < shade * 1.5;
                self.f.dot(x, y, if screen { if night { c.pale } else { self.far(l.tint, 0.25 + 0.35 * far) } } else if night && bayer(x, y) < glow * (1.0 - 0.5 * d / 40.0) { c.air } else { c.paper });
            }
            if l.edge && (l.plane == plane::NEAR || hash(x + g, 3, l.seed) < 0.86 - 0.3 * far) {
                self.f.plane = l.plane + plane::THING;
                let next = (at(x + 1) * u) as i32;
                for y in y0.min(next)..=y0.max(next).min(y0.min(next) + self.s(5.0) as i32) {
                    if y < foot {
                        self.f.dot(x, y, self.far(c.ink, 0.12 + 0.30 * far));
                    }
                }
            }
        }
        // the words
        let (first, dim) = ((g * self.v.fine).div_euclid(EM), 0.10 + 0.34 * far);
        let last = ((g + w) * self.v.fine).div_euclid(EM);
        for i in first..=last {
            let x = (i * EM - g * self.v.fine) as f32 / q;
            let mid = x + EM as f32 / q / 2.0;
            let (t, slope) = (at(mid as i32), (at(mid as i32 + 3) - at(mid as i32 - 3)) / 6.0 * u);
            let mut r = 0;
            loop {
                let d = 1.4 + r as f32 * l.lead as f32 / q / u;
                let lie = smooth(d / (l.foot - l.level).max(6.0));
                let y = lerp(t, l.level, lie) + d;
                if y > l.foot || r > 200 {
                    break;
                }
                r += 1;
                if y < t + 0.8 {
                    continue;
                }
                let h = hash(i, r, l.seed + 11);
                let word = noise(i as f32 * 0.42 + r as f32 * 17.3, l.seed + 12) * 0.72 + hash(i, r, l.seed + 13) * 0.28;
                let k = d / (l.foot - t).max(1.0);
                let tone = l.tone * (1.0 - 0.45 * k) + 0.16 * (noise2(i as f32 * 0.07, r as f32 * 0.3, l.seed + 14) - 0.5);
                if word > tone + 0.10 {
                    continue;
                }
                let steep = slope.abs() * (1.0 - lie);
                let (pool, rank) = if steep > 0.42 && h < 0.75 { (if slope < 0.0 { Pool::Rise } else { Pool::Fall }, h * 1.3) } else { (l.pool, h * (0.55 + 0.45 * l.tone)) };
                let ink = self.far(if h < l.tinted { l.tint } else { c.ink }, dim);
                self.type_.push(Set { x: (x * q) as i32, y: (y * u * q) as i32 - EM / 2, glyph: pool.pick(rank), ink, plane: l.plane, bold: false });
            }
        }
    }

    /// A page of ground towards us. `f` is asked how dark it is at a place, 0 to 1, and from which pool it is set.
    pub fn ground(&mut self, top: f32, glow: f32, mut f: impl FnMut(&Self, &Cell) -> Option<Stand>) {
        let (w, y0, deep, air, paper, night) = (self.f.w, self.s(top) as i32, self.s(self.foot - top), self.c.air, self.c.paper, self.v.night);
        self.f.plane = plane::GROUND;
        self.f.each(0, y0, w, self.f.floor, |x, y| Some(if night && bayer(x, y) < glow * (1.0 - 0.55 * (y - y0) as f32 / deep) { air } else { paper }));
        self.page(top + 1.0, self.foot + 1.0, EM + 1, (0.30, 1.0), plane::GROUND, |p, c| f(p, &c));
    }

    /// Mist that lies between two heights over whatever is there.
    pub fn mist(&mut self, y0: f32, y1: f32, k: f32) {
        let (a, b, c) = (self.s(y0) as i32, self.s(y1) as i32, if self.v.night { self.c.air } else { self.c.paper });
        let (g, u, t) = (self.gone(0.10), self.u, self.v.t);
        for y in a..b {
            let q = 1.0 - ((y - a) as f32 / (b - a) as f32 * 2.0 - 1.0).abs();
            for x in 0..self.f.w {
                let v = self.f.raw(x, y);
                let roll = 0.6 + 0.8 * noise2((x + g) as f32 / u * 0.03 + t * 0.03, y as f32 / u * 0.1, 49);
                if (v >> 24) as u8 != plane::DISC && hash(x, y, 50) < q * k * roll {
                    self.f.plane = (v >> 24) as u8;
                    self.f.dot(x, y, c);
                }
            }
        }
    }

    /// A tree with a crown of leaves in clusters: thick in its heart, open at its edge, some of it only the ink's outline.
    #[allow(clippy::too_many_arguments)]
    pub fn tree(&mut self, x: f32, y: f32, r: f32, seed: i32, leaf: Ink, heart: Ink, plane_: u8) {
        let u = self.u;
        let sway = (self.v.t * 0.8 + x * 0.05).sin() * 0.5;
        self.f.plane = plane_ + plane::THING;
        let ink = self.at(y / u - 1.0).ink;
        let (tall, thick) = (r * 1.25 * u, (r * 0.16 * u).max(1.0));
        self.f.block(x - thick / 2.0, y - tall, thick, tall, ink);
        for (a, k) in [(-0.62_f32, 0.45), (0.55, 0.30), (-0.25, 0.05)] {
            self.f.line(x, y - tall * (1.0 - k * 0.8), x + a * r * u, y - tall * (1.35 - k * 0.7), 1, ink);
        }
        let (cx, cy) = (x + sway, y - tall * 1.25);
        let (rx, ry) = (r * 1.05 * u, r * 0.82 * u);
        self.f.each((cx - rx) as i32 - 1, (cy - ry) as i32 - 1, (cx + rx) as i32 + 2, (cy + ry) as i32 + 2, |i, j| {
            let (a, b) = ((i as f32 + 0.5 - cx) / rx, (j as f32 + 0.5 - cy) / ry);
            let d = a.hypot(b) + (noise(b.atan2(a) * 2.6 + 9.0, seed) - 0.5) * 0.5;
            let clump = noise2((i as f32 - cx) * 0.42 + 50.0, (j as f32 - cy) * 0.42 + 50.0, seed + 1);
            if d > 1.0 || clump < 0.16 + 0.42 * d * d {
                return None;
            }
            let l = -a * 0.5 - b * 0.8 + (clump - 0.5) * 1.3;
            Some(if l < -0.30 { heart } else { leaf })
        });
    }

    /// A fir: tiers of branches, snow on them if there is any.
    pub fn fir(&mut self, x: f32, y: f32, tall: f32, leaf: Ink, plane_: u8, snow: bool) {
        let h = (tall * self.u) as i32;
        let (ink, paper) = (self.at(y / self.u - 1.0).ink, self.c.paper);
        self.f.plane = plane_ + plane::THING;
        self.f.rect(x as i32, y as i32 - 2, 1, 2, ink);
        let tier = (h / 4).max(3);
        for j in 0..h - 1 {
            let half = (j % tier) as f32 * 0.55 + j as f32 * 0.17;
            for i in -(half as i32)..=half as i32 {
                let edge = i.abs() == half as i32;
                let c = if snow && j % tier < 2 && i < 1 { paper } else if i as f32 > half * 0.25 || j % tier == tier - 1 { ink } else { leaf };
                if !(edge && j % tier == 0 && j > 0) {
                    self.f.dot(x as i32 + i, y as i32 - h + j, c);
                }
            }
        }
    }

    /// Light that falls off from a lamp, in dots of one ink on what is there.
    pub fn glow(&mut self, x: f32, y: f32, r: f32, c: Ink, k: f32) {
        let r = self.s(r);
        let fr = &mut *self.f;
        for j in (y - r).max(0.0) as i32..((y + r) as i32 + 1).min(fr.floor) {
            for i in (x - r).max(0.0) as i32..((x + r) as i32 + 1).min(fr.w) {
                let q = 1.0 - (i as f32 + 0.5 - x).hypot(j as f32 + 0.5 - y) / r;
                if q > 0.0 && bayer(i, j) < smooth(q) * k {
                    let at = (j * fr.w + i) as usize;
                    fr.px[at] = mix(fr.px[at] & 0xff_ffff, c, 0.55) | fr.px[at] & 0xff00_0000;
                }
            }
        }
    }
}
