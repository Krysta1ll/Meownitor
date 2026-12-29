//! 字景 for any app. A page is a [`Sheet`] of points; things are drawn in dots two points wide, type in whole dots of 俐方體 11, and
//! scenery by the engine of the keyboard itself ([`meowpuut_vista`]). The host only shows the picture, enlarged without smoothing.

pub mod ffi;
pub mod land;
pub mod stage;
pub mod ui;

use ab_glyph::{Font, FontRef};
use std::collections::HashMap;

/// 0xRRGGBB.
pub type Ink = u32;

#[must_use]
pub fn mix(a: Ink, b: Ink, k: f32) -> Ink {
    [16, 8, 0].iter().fold(0, |c, s| {
        let (x, y) = ((a >> s & 255) as f32, (b >> s & 255) as f32);
        c | ((x + (y - x) * k).round() as u32) << s
    })
}

/// The colours of a page. By night the paper is moonlit blue, not black: both come from the pages of the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    pub night: bool,
    pub paper: Ink,
    pub card: Ink,
    pub ink: Ink,
    pub mute: Ink,
    pub line: Ink,
    pub shade: Ink,
    pub red: Ink,
    pub red_low: Ink,
    pub on_red: Ink,
    /// Small red words: the red itself is too dark by night and a little too light by day.
    pub red_pen: Ink,
    pub blue: Ink,
    pub green: Ink,
    pub gold: Ink,
    pub pink: Ink,
}

pub const DAY: Theme = Theme {
    night: false, paper: 0xECE8DC, card: 0xFBF6E9, ink: 0x1E1C1A, mute: 0x5F5B55, line: 0x43413D, shade: 0xC3BAA4, red: 0xC4402A, red_low: 0x91301F,
    on_red: 0xF4F1E8, red_pen: 0xB03C28, blue: 0x2F6DA8, green: 0x4E8B57, gold: 0xD29A22, pink: 0xDE7C95,
};
pub const NIGHT: Theme = Theme {
    night: true, paper: 0x303A55, card: 0x334778, ink: 0xF0E8D9, mute: 0xADBAE6, line: 0xADBAE6, shade: 0x1E2A4E, red: 0xC4402A, red_low: 0x7E2A1D,
    on_red: 0xF4F1E8, red_pen: 0xFFA08A, blue: 0x6FA9E6, green: 0x7CC08A, gold: 0xF3C64E, pink: 0xF29DB3,
};

/// The picture: one number a point, 0xAABBGGRR, which lies in memory as RGBA.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sheet {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
}

impl Sheet {
    #[must_use]
    pub fn new(w: i32, h: i32, c: Ink) -> Self {
        Self { w, h, px: vec![rgba(c); (w * h) as usize] }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Ink) {
        let (x0, x1) = (x.clamp(0, self.w), (x + w).clamp(0, self.w));
        if x0 < x1 {
            for j in y.max(0)..(y + h).min(self.h) {
                self.px[(j * self.w + x0) as usize..(j * self.w + x1) as usize].fill(rgba(c));
            }
        }
    }

    /// A box with its corners left out, its line two points thick.
    pub fn plate(&mut self, r: Rect, fill: Ink, line: Ink) {
        self.rect(r.x + 2, r.y, r.w - 4, r.h, line);
        self.rect(r.x, r.y + 2, r.w, r.h - 4, line);
        self.rect(r.x + 2, r.y + 2, r.w - 4, r.h - 4, fill);
    }

    /// Dots two points wide with as much between them: what parts rows.
    pub fn rule(&mut self, x: i32, y: i32, w: i32, c: Ink) {
        (0..w / 4).for_each(|i| self.rect(x + i * 4, y, 2, 2, c));
    }

    /// A small drawing in rows of letters, `k` points a letter; any letter that has no ink is left out.
    pub fn sprite(&mut self, rows: &[&str], x: i32, y: i32, k: i32, inks: &[(u8, Ink)]) {
        for (j, row) in (0..).zip(rows) {
            for (i, ch) in (0..).zip(row.bytes()) {
                if let Some((_, c)) = inks.iter().find(|(q, _)| *q == ch) {
                    self.rect(x + i * k, y + j * k, k, k, *c);
                }
            }
        }
    }
}

const fn rgba(c: Ink) -> u32 {
    0xff00_0000 | (c & 0xff) << 16 | c & 0xff00 | c >> 16 & 0xff
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    #[must_use]
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }
}

#[derive(Clone, Copy, Default)]
struct Letter {
    rows: [u16; 16],
    advance: i32,
}

/// The signs of the keyboard and arrows to go back and on, which neither font has: how far on, and their rows from the third dot down.
const SIGNS: [(char, i32, &[u16]); 5] = [
    ('‹', 7, &[0b0000_1000_0000_0000, 0b0001_1000_0000_0000, 0b0011_1000_0000_0000, 0b0111_1000_0000_0000, 0b1111_1000_0000_0000, 0b0111_1000_0000_0000, 0b0011_1000_0000_0000, 0b0001_1000_0000_0000, 0b0000_1000_0000_0000]),
    ('›', 7, &[0b1000_0000_0000_0000, 0b1100_0000_0000_0000, 0b1110_0000_0000_0000, 0b1111_0000_0000_0000, 0b1111_1000_0000_0000, 0b1111_0000_0000_0000, 0b1110_0000_0000_0000, 0b1100_0000_0000_0000, 0b1000_0000_0000_0000]),
    ('⌘', 12, &[0b0110_0000_1100_0000, 0b1001_0001_0010_0000, 0b1001_0001_0010_0000, 0b0111_1111_1100_0000, 0b0001_0001_0000_0000, 0b0111_1111_1100_0000, 0b1001_0001_0010_0000, 0b1001_0001_0010_0000, 0b0110_0000_1100_0000]),
    ('⌥', 12, &[0b1111_0001_1110_0000, 0b0000_1000_0000_0000, 0b0000_1000_0000_0000, 0b0000_0100_0000_0000, 0b0000_0100_0000_0000, 0b0000_0010_0000_0000, 0b0000_0010_0000_0000, 0b0000_0001_1110_0000]),
    ('↵', 11, &[0b0000_0000_0100_0000, 0b0000_0000_0100_0000, 0b0010_0000_0100_0000, 0b0110_0000_0100_0000, 0b1111_1111_1100_0000, 0b0110_0000_0000_0000, 0b0010_0000_0000_0000]),
];

/// 俐方體 11, cut to dots at its own twelve pixels, and Fusion Pixel for what it lacks. A letter is cut once and kept.
pub struct Type {
    faces: [FontRef<'static>; 2],
    kept: HashMap<char, Letter>,
}

impl Default for Type {
    fn default() -> Self {
        let face = |b: &'static [u8]| FontRef::try_from_slice(b).expect("the kit's own font");
        Self { faces: [face(include_bytes!("../fonts/pixel_a.ttf")), face(include_bytes!("../fonts/pixel_b.otf"))], kept: HashMap::new() }
    }
}

impl Type {
    fn letter(&mut self, ch: char) -> Letter {
        let faces = &self.faces;
        *self.kept.entry(ch).or_insert_with(|| {
            if let Some((_, advance, cut)) = SIGNS.iter().find(|(c, ..)| *c == ch) {
                let mut l = Letter { advance: *advance, ..Letter::default() };
                l.rows[3..3 + cut.len()].copy_from_slice(cut);
                return l;
            }
            let face = faces.iter().find(|f| f.glyph_id(ch).0 != 0).unwrap_or(&faces[0]);
            let em = face.units_per_em().expect("a font has an em");
            let id = face.glyph_id(ch);
            let mut l = Letter { advance: (face.h_advance_unscaled(id) * 12.0 / em).round() as i32, ..Letter::default() };
            // ab_glyph's scale is the height of the face, not its em
            let scale = 12.0 * face.height_unscaled() / em;
            if let Some(o) = face.outline_glyph(id.with_scale_and_position(scale, ab_glyph::point(0.0, 12.0))) {
                let b = o.px_bounds();
                o.draw(|x, y, k| {
                    let (x, y) = (x as i32 + b.min.x as i32, y as i32 + b.min.y as i32);
                    if k > 0.5 && (0..16).contains(&x) && (0..16).contains(&y) {
                        l.rows[y as usize] |= 0x8000 >> x;
                    }
                });
            }
            l
        })
    }

    /// Points a word is wide, `k` points to a dot.
    pub fn width(&mut self, s: &str, k: i32) -> i32 {
        s.chars().map(|c| self.letter(c).advance).sum::<i32>() * k
    }

    /// Writes a word with the top of its line at `y`; gives back where it ends.
    pub fn write(&mut self, p: &mut Sheet, s: &str, x: i32, y: i32, c: Ink, k: i32) -> i32 {
        let mut x = x;
        for ch in s.chars() {
            let l = self.letter(ch);
            for (j, row) in (0..).zip(l.rows).filter(|(_, r)| *r != 0) {
                (0..16).filter(|i| row >> (15 - i) & 1 == 1).for_each(|i| p.rect(x + i * k, y + j * k, k, k, c));
            }
            x += l.advance * k;
        }
        x
    }

    /// The same, ending at `right`.
    pub fn write_to(&mut self, p: &mut Sheet, s: &str, right: i32, y: i32, c: Ink, k: i32) -> i32 {
        let x = right - self.width(s, k);
        self.write(p, s, x, y, c, k);
        x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn light(c: Ink) -> f32 {
        let part = |s: u32| { let v = (c >> s & 255) as f32 / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } };
        0.2126 * part(16) + 0.7152 * part(8) + 0.0722 * part(0)
    }

    #[test]
    fn words_can_be_read_by_day_and_by_night() {
        for c in [DAY, NIGHT] {
            for (word, ground) in [(c.ink, c.paper), (c.ink, c.card), (c.mute, c.paper), (c.mute, c.card), (c.red_pen, c.paper), (c.red_pen, c.card), (c.on_red, c.red)] {
                let (a, b) = (light(word), light(ground));
                let k = (a.max(b) + 0.05) / (a.min(b) + 0.05);
                assert!(k >= 4.5, "{word:06X} on {ground:06X}: {k:.2}, night {}", c.night);
            }
        }
    }

    #[test]
    fn a_dense_character_keeps_its_dots() {
        let mut t = Type::default();
        let l = t.letter('字');
        assert_eq!(l.rows.iter().filter(|r| **r != 0).count(), 11);
        assert_eq!(t.width("字景", 1), 26);
    }

    #[test]
    fn a_ridge_that_does_not_fit_is_refused() {
        let mut out = vec![7_u32; 10];
        assert!(!unsafe { ffi::zijing_ridge([0.5].as_ptr(), 1, 64, 64, 1, 0.0, false, false, out.as_mut_ptr(), out.len()) });
        assert!(out.iter().all(|p| *p == 7));
    }
}
