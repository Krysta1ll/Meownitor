//! The figures of a picture: a small grid of dots, each with its colour and the plane it lies in. Nothing is ever half covered;
//! tones between two colours are laid in a 4×4 screen.

/// A colour as `0x00BBGGRR`, so that in memory a dot reads R, G, B and then its plane.
pub type Ink = u32;

/// From the usual `0xRRGGBB`.
#[must_use]
pub const fn ink(h: u32) -> Ink {
    (h >> 16 & 0xff) | (h & 0xff00) | (h & 0xff) << 16
}

/// What lies before what, from the farthest. A body of land hides what is behind it; what stands on a body lies one step before it.
pub mod plane {
    pub const SKY: u8 = 0;
    pub const DISC: u8 = 1;
    pub const CLOUD: u8 = 2;
    pub const FAR: u8 = 4;
    pub const MID: u8 = 6;
    pub const NEAR: u8 = 8;
    pub const GROUND: u8 = 10;
    /// A rock in the corner, what falls through the picture.
    pub const FRONT: u8 = 12;
    /// Added for what stands on a body.
    pub const THING: u8 = 1;
    pub const KEY: u8 = 14;
    pub const CAT: u8 = 15;
    pub const TYPE: u8 = 16;
    /// Before everything, the letters of the keys too.
    pub const OVER: u8 = 17;
}

#[must_use]
pub fn mix(a: Ink, b: Ink, k: f32) -> Ink {
    let k = (k.clamp(0.0, 1.0) * 256.0) as u32;
    let f = |s: u32| (((a >> s & 0xff) * (256 - k) + (b >> s & 0xff) * k + 128) >> 8) << s;
    f(0) | f(8) | f(16)
}

/// How light a colour is, 0 to 1.
#[must_use]
pub fn lum(c: Ink) -> f32 {
    ((c & 0xff) as f32 * 0.30 + (c >> 8 & 0xff) as f32 * 0.55 + (c >> 16 & 0xff) as f32 * 0.15) / 255.0
}

/// How much light a colour gives, 0 to 1, as WCAG reckons it.
#[must_use]
pub fn light(c: Ink) -> f32 {
    let part = |s: u32| { let c = (c >> s & 0xff) as f32 / 255.0; if c <= 0.040_45 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } };
    0.2126 * part(0) + 0.7152 * part(8) + 0.0722 * part(16)
}

/// How strongly two of [`light`] stand apart, 1 to 21.
#[must_use]
pub fn apart(a: f32, b: f32) -> f32 {
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// The same of two colours.
#[must_use]
pub fn contrast(a: Ink, b: Ink) -> f32 {
    apart(light(a), light(b))
}

#[must_use]
pub fn hash(x: i32, y: i32, s: i32) -> f32 {
    let h = x.wrapping_mul(374_761_393).wrapping_add(y.wrapping_mul(668_265_263)).wrapping_add(s.wrapping_mul(2_147_483_647)) as u32;
    let h = (h ^ h >> 13).wrapping_mul(1_274_126_177);
    (h ^ h >> 16) as f32 / 4_294_967_296.0
}

#[must_use]
pub fn smooth(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

#[must_use]
pub fn lerp(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}

/// Smooth noise along a line, 0 to 1.
#[must_use]
pub fn noise(x: f32, s: i32) -> f32 {
    let i = x.floor();
    lerp(hash(i as i32, 7, s), hash(i as i32 + 1, 7, s), smooth(x - i))
}

/// Smooth noise over a plane, 0 to 1.
#[must_use]
pub fn noise2(x: f32, y: f32, s: i32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let (a, b, u, v) = (i as i32, j as i32, smooth(x - i), smooth(y - j));
    lerp(lerp(hash(a, b, s), hash(a + 1, b, s), u), lerp(hash(a, b + 1, s), hash(a + 1, b + 1, s), u), v)
}

const BAYER: [f32; 16] = [0.5, 8.5, 2.5, 10.5, 12.5, 4.5, 14.5, 6.5, 3.5, 11.5, 1.5, 9.5, 15.5, 7.5, 13.5, 5.5];

/// The screen: a tone `k` is laid where `bayer(x, y) < k`.
#[must_use]
pub fn bayer(x: i32, y: i32) -> f32 {
    BAYER[((y & 3) * 4 + (x & 3)) as usize] / 16.0
}

/// A picture of `w` by `h` dots.
#[derive(Clone, Debug)]
pub struct Frame {
    pub w: i32,
    pub h: i32,
    /// `plane << 24 | ink`, rows from the top.
    pub px: Vec<u32>,
    /// The plane the next dots are laid in.
    pub plane: u8,
    /// Nothing is laid at or below this row.
    pub floor: i32,
}

impl Frame {
    /// The largest side: a request beyond it is drawn at it.
    pub const MAX: i32 = 2048;

    #[must_use]
    pub fn new(w: i32, h: i32) -> Self {
        let (w, h) = (w.clamp(1, Self::MAX), h.clamp(1, Self::MAX));
        Self { w, h, px: vec![0; (w * h) as usize], plane: 0, floor: h }
    }

    /// How many dots a unit is: a picture is 201 units wide on a phone, and 150 high. On a wider or a lower one the land keeps its
    /// height and goes on to the sides, unless it is only a little too low, when its foot is cut.
    #[must_use]
    pub fn unit(&self) -> f32 {
        let (across, down) = (self.w as f32 / 201.0, self.h as f32 / 150.0);
        if across <= down * 1.15 { across } else { down }
    }

    pub fn dot(&mut self, x: i32, y: i32, c: Ink) {
        if x >= 0 && y >= 0 && x < self.w && y < self.floor {
            self.px[(y * self.w + x) as usize] = c | u32::from(self.plane) << 24;
        }
    }

    /// The colour at a dot, the nearest one of the picture outside it.
    #[must_use]
    pub fn at(&self, x: i32, y: i32) -> Ink {
        self.raw(x, y) & 0xff_ffff
    }

    #[must_use]
    pub fn raw(&self, x: i32, y: i32) -> u32 {
        self.px[(y.clamp(0, self.h - 1) * self.w + x.clamp(0, self.w - 1)) as usize]
    }

    #[must_use]
    pub fn plane_at(&self, x: i32, y: i32) -> u8 {
        (self.raw(x, y) >> 24) as u8
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Ink) {
        let (x0, x1, y0, y1) = (x.max(0), (x + w).min(self.w), y.max(0), (y + h).min(self.floor));
        let v = c | u32::from(self.plane) << 24;
        if x0 < x1 {
            for j in y0..y1 {
                self.px[(j * self.w + x0) as usize..(j * self.w + x1) as usize].fill(v);
            }
        }
    }

    /// A rectangle given in fractions of a dot: at least one dot wide and high.
    pub fn block(&mut self, x: f32, y: f32, w: f32, h: f32, c: Ink) {
        let (a, b) = (x.round() as i32, y.round() as i32);
        self.rect(a, b, ((x + w).round() as i32 - a).max(1), ((y + h).round() as i32 - b).max(1), c);
    }

    /// Asks for the colour of every dot of a box; `None` leaves it.
    pub fn each(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, mut f: impl FnMut(i32, i32) -> Option<Ink>) {
        let p = u32::from(self.plane) << 24;
        for y in y0.max(0)..y1.min(self.floor) {
            for x in x0.max(0)..x1.min(self.w) {
                if let Some(c) = f(x, y) {
                    self.px[(y * self.w + x) as usize] = c | p;
                }
            }
        }
    }

    /// Asks for every dot of an ellipse, with how far out it lies (0 to 1).
    pub fn oval(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, mut f: impl FnMut(i32, i32, f32) -> Option<Ink>) {
        let (rx, ry) = (rx.max(0.6), ry.max(0.6));
        self.each((cx - rx).floor() as i32, (cy - ry).floor() as i32, (cx + rx).ceil() as i32 + 1, (cy + ry).ceil() as i32 + 1, |x, y| {
            let d = ((x as f32 + 0.5 - cx) / rx).hypot((y as f32 + 0.5 - cy) / ry);
            if d <= 1.0 { f(x, y, d) } else { None }
        });
    }

    /// A line one dot thick (or `t`).
    pub fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, t: i32, c: Ink) {
        let n = (x1 - x0).abs().max((y1 - y0).abs()).ceil().clamp(1.0, 4096.0);
        for i in 0..=n as i32 {
            let k = i as f32 / n;
            self.rect(lerp(x0, x1, k).floor() as i32, lerp(y0, y1, k).floor() as i32, t, t, c);
        }
    }

    /// A small drawing in rows of letters: `inks` pairs a letter with its colour, anything else is left. `k` dots a letter.
    pub fn sprite(&mut self, rows: &[&str], x: i32, y: i32, inks: &[(u8, Ink)], k: i32, flip: bool) {
        for (j, r) in rows.iter().enumerate() {
            let n = r.len() as i32;
            for (i, ch) in r.bytes().enumerate() {
                if let Some(&(_, c)) = inks.iter().find(|(q, _)| *q == ch) {
                    let i = if flip { n - 1 - i as i32 } else { i as i32 };
                    self.rect(x + i * k, y + j as i32 * k, k, k, c);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_lies_in_memory_as_red_green_blue() {
        assert_eq!(ink(0x12_34_56).to_le_bytes(), [0x12, 0x34, 0x56, 0]);
        assert_eq!(mix(ink(0), ink(0xff_ff_ff), 1.0), 0xff_ff_ff);
        assert_eq!(mix(ink(0x10_20_30), ink(0xff_ff_ff), 0.0), ink(0x10_20_30));
    }

    #[test]
    fn nothing_is_drawn_outside_the_picture() {
        let mut f = Frame::new(8, 6);
        f.rect(-9, -9, 100, 100, 1);
        f.line(-50.0, 3.0, 50.0, 9.0, 3, 2);
        f.oval(0.0, 0.0, 30.0, 30.0, |_, _, _| Some(3));
        f.dot(i32::MAX, i32::MIN, 4);
        assert_eq!(f.px.len(), 48);
    }
}
