//! How a place is printed and what keys lie on it. The original is [`Look::Simple`]: letters straight on the land. A festival brings a
//! look of its own, with inks, caps, clothes for the cats and one movement; its place wears it ([`crate::place::Place::look`]).

use crate::cats::{Clothes, Hat, Wear, Who};
use crate::dots::{hash, ink, mix, noise, plane, Frame, Ink};
use crate::keys::{cap, Key, Kind, Letters};
use crate::press::{Inks, View};
use crate::set::{Pool, Set, EM};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// The first drawing: paper, ink, one red sun; every letter in its ring of paper.
    Simple,
    /// 聖誕: snow on whatever it can lie on, the caps too, and falling.
    Christmas,
}

impl Look {
    /// What the two cats wear in it.
    #[must_use]
    pub fn wear(self, who: Who) -> Wear {
        let w = Wear::default();
        match (self, who) {
            (Self::Simple, _) => w,
            (Self::Christmas, Who::Mimi) => Wear { hat: Some(Hat::Santa), clothes: Some(Clothes::Nordic), ..w },
            (Self::Christmas, Who::Momo) => Wear { hat: Some(Hat::Santa), clothes: Some(Clothes::Sweater), ..w },
        }
    }

    /// Its paper and inks.
    #[must_use]
    pub fn inks(self, night: bool) -> Inks {
        let set = |c: [u32; 11]| {
            let [paper, black, red, blue, green, pink, gold, orange, disc, air, pale] = c.map(ink);
            Inks { paper, ink: black, red, blue, green, pink, gold, orange, disc, air, pale }
        };
        match (self, night) {
            (Self::Simple, n) => Inks::of(n),
            (Self::Christmas, false) => set([0xf3f8fd, 0x24466e, 0xd23a30, 0x6f9ccc, 0x3a7f58, 0xe08a8a, 0xd9a02c, 0xe07a3a, 0xd23a30, 0xcfe0f2, 0x9fc0e0]),
            (Self::Christmas, true) => set([0x101c42, 0xeef4ff, 0xec5448, 0x7fa8ec, 0x6fc48c, 0xf0a0a8, 0xf8cc58, 0xf59a54, 0xf6f8ff, 0x20357a, 0x4a68b8]),
        }
    }

    /// What the land is printed in where the letters stand right on it: their own ink is theirs alone.
    pub(crate) fn land(self, night: bool) -> Inks {
        match self {
            Self::Simple => Inks::land(night),
            Self::Christmas => self.inks(night),
        }
    }

    /// What a host writes words of its own in: a word and the edge round it, and the word that is chosen on its plate, and the
    /// plate's colour on the whole.
    #[must_use]
    pub fn words(self, night: bool) -> [Ink; 4] {
        match (self, night) {
            (Self::Simple, _) => {
                let c = self.inks(night);
                [c.ink, c.paper, c.paper, c.ink]
            }
            (Self::Christmas, false) => [0x24507a, 0xffffff, 0xffffff, 0xd23a30].map(ink),
            (Self::Christmas, true) => [0xffffff, 0x12204c, 0xffffff, 0xd23a30].map(ink),
        }
    }

    /// What it does with the dots of a land that is printed.
    pub(crate) fn treat(self, f: &mut Frame, was: &mut Vec<u32>, v: View) {
        match self {
            Self::Simple => {}
            Self::Christmas => snow(f, was, v),
        }
    }

    /// The plate of a word the host writes: from the word's own height, with what each look needs over and under it, so that no part
    /// of the word is ever beside its plate.
    pub(crate) fn plate(self, k: &Key) -> Key {
        let (over, under) = match self {
            Self::Simple => (3, 3),
            // snow lies on its upper edge
            Self::Christmas => (6, 4),
        };
        if k.kind == Kind::Chosen && k.mark.w == 0 { Key { y: k.y - over, h: k.h + over + under, ..*k } } else { *k }
    }

    /// Paints a key and says where its letter goes: letters are laid last, over whoever walks along the keys.
    pub(crate) fn key(self, f: &mut Frame, k: &Key, v: View, ls: &mut Letters) {
        let c = self.inks(v.night);
        let k = &self.plate(k);
        match (k.kind, self) {
            _ if v.plain => plain(f, k, c, ls),
            (Kind::Bar, _) => {}
            // the host's own, with a ring of its own
            (Kind::Word, _) if k.mark.w == 0 => {}
            (Kind::Word, _) => {
                let [word, rim, ..] = self.words(v.night);
                ls.lay(k, boxed(k, 0, 0), word, Some(rim));
            }
            (_, Self::Simple) => open(f, k, c, ls),
            (_, Self::Christmas) => snowy(f, k, v, ls),
        }
    }

    /// What falls in front of everything: letters, wherever `there` says so of a dot's column.
    pub(crate) fn front(self, f: &Frame, type_: &mut Vec<Set>, v: View, there: impl Fn(i32) -> bool) {
        if v.plain || self == Self::Simple {
            return;
        }
        let c = self.inks(v.night);
        let inks = [if v.night { c.ink } else { c.pale }, c.blue];
        let u = f.unit();
        let (w, h, q) = (f.w as f32 / u, f.h as f32 / u, u * v.fine as f32);
        for i in 0..(40.0 * w / 201.0) as i32 {
            let (a, b, k) = (hash(i, 1, 131), hash(i, 2, 131), hash(i, 3, 131));
            let y = (b * (h + 12.0) + v.t * 11.0 * (0.7 + 0.6 * k)).rem_euclid(h + 12.0) - 6.0;
            let x = (a * (w + 24.0) - v.t * 4.0 * (0.5 + k) - v.walk * 0.6 + (v.t * (0.8 + k) + i as f32).sin() * 3.0).rem_euclid(w + 24.0) - 12.0;
            if there((x * u) as i32) {
                type_.push(Set { x: (x * q) as i32 - EM / 2, y: (y * q) as i32 - EM / 2, glyph: Pool::Snow.pick(hash(i, (v.t * (0.8 + k)) as i32, 132)), ink: inks[i as usize & 1], plane: plane::OVER, bold: k > 0.4 });
            }
        }
    }
}

fn boxed(k: &Key, dx: i32, dy: i32) -> [i32; 4] {
    [k.x + dx, k.y + dy, k.w - dx * 2, k.h - dy * 2]
}

/// For whoever has asked the system for more contrast or less that shows through: sheets of paper with an edge of ink, and nothing
/// of the land under a letter.
fn plain(f: &mut Frame, k: &Key, c: Inks, ls: &mut Letters) {
    if k.kind == Kind::Word {
        return ls.lay(k, boxed(k, 0, 0), c.ink, Some(c.paper));
    }
    let b = if k.kind == Kind::Bar { [k.x, k.y, k.w, k.h] } else { boxed(k, 1, 1) };
    let full = matches!(k.kind, Kind::Enter | Kind::Chosen);
    let (body, text) = if full != (k.down > 0.4) { (c.ink, c.paper) } else { (c.paper, c.ink) };
    cap(f, b, 2, |_, _, d, _| Some(if d == 0 { c.ink } else { body }));
    ls.lay(k, b, text, None);
}

// ---- the original ----

const CREAM: Ink = ink(0xfdf3e0);

fn open(f: &mut Frame, k: &Key, c: Inks, ls: &mut Letters) {
    let (black, rim, red) = (c.ink, c.paper, c.red);
    let up = (k.down * 2.0).round() as i32;
    match k.kind {
        Kind::Enter => {
            let b = boxed(k, 1, 3);
            cap(f, [b[0] + 1, b[1] + 2, b[2], b[3]], 2, |_, _, _, u| Some(mix(u, black, 0.5)));
            cap(f, [b[0], b[1] + up, b[2], b[3]], 2, |_, j, d, _| Some(if j == 0 { mix(red, ink(0xffffff), 0.35) } else if d == 0 { mix(red, ink(0x2a1010), 0.35) } else { red }));
            ls.lay(k, [b[0], b[1] + up, b[2], b[3]], CREAM, None);
        }
        Kind::Space => {
            let [x, y, w, h] = boxed(k, 5, 6);
            let y = y + up;
            f.plane = plane::TYPE;
            f.rect(x - 1, y + h - 4, w + 2, 4, rim);
            f.rect(x - 1, y + h - 9, 4, 8, rim);
            f.rect(x + w - 3, y + h - 9, 4, 8, rim);
            f.rect(x, y + h - 3, w, 2, black);
            f.rect(x, y + h - 8, 2, 6, black);
            f.rect(x + w - 2, y + h - 8, 2, 6, black);
            ls.lay(k, [x, y - 4, w, h - 4], black, Some(rim));
        }
        Kind::Chosen => {
            // an edge of paper, for the moon may stand behind it
            let b = boxed(k, 0, 1);
            cap(f, [b[0] - 1, b[1] - 1, b[2] + 2, b[3] + 2], 2, |_, _, _, _| Some(rim));
            cap(f, b, 2, |_, _, _, _| Some(black));
            ls.lay(k, b, rim, None);
        }
        _ => ls.lay(k, [k.x, k.y - up, k.w, k.h], if k.down > 0.4 { red } else { black }, Some(rim)),
    }
}

// ---- 聖誕 ----

/// Snow lies on every figure's upper edge.
fn snow(f: &mut Frame, was: &mut Vec<u32>, v: View) {
    was.clone_from(&f.px);
    let (w, u) = (f.w, f.unit());
    let plane_at = |x: i32, y: i32| (was[(y.max(0) * w + x) as usize] >> 24) as u8;
    let (white, blue) = if v.night { (ink(0xffffff), ink(0x9fb2ea)) } else { (ink(0xffffff), ink(0xa9c6e4)) };
    for y in 1..f.h {
        for x in 0..f.w {
            let own = plane_at(x, y);
            // a figure, not a body of land or the disc
            if own & 1 == 0 || own <= plane::DISC || own > plane::GROUND + plane::THING {
                continue;
            }
            let deep = ((0.8 + 1.8 * noise(x as f32 / u * 0.33, 23)) * u).round() as i32;
            if let Some(j) = (1..=deep.max(1)).find(|&j| plane_at(x, y - j) < own) {
                f.px[(y * f.w + x) as usize] = if j == deep.max(1) && deep > 1 { blue } else { white } | u32::from(own) << 24;
            }
        }
    }
}

fn snowy(f: &mut Frame, k: &Key, v: View, ls: &mut Letters) {
    let n = v.night;
    let full = matches!(k.kind, Kind::Enter | Kind::Chosen);
    let (body, text) = if full { (ink(0xd23a30), ink(0xffffff)) } else if n { (ink(0x2a4488), ink(0xffffff)) } else { (ink(0xfaf3ec), ink(0x24507a)) };
    let down = (k.down * 2.0).round() as i32;
    let [x, y, w, h] = boxed(k, 1, 2);
    let shade = ink(if n { 0x0a1230 } else { 0x6f8fb4 });
    cap(f, [x, y + 2, w, h], 3, |_, _, _, u| Some(mix(u, shade, 0.55)));
    let y = y + down;
    cap(f, [x, y, w, h], 3, |_, j, d, _| Some(if d == 0 && j > 2 { mix(body, shade, 0.30) } else if j == h - 2 { mix(body, shade, 0.14) } else { body }));
    let (white, blue) = if n { (ink(0xeaf0ff), ink(0x9fb2ea)) } else { (ink(0xffffff), ink(0xb9d2ea)) };
    // the snow on top slides off when the key goes down
    let left = (1.0 - k.down * 1.4).clamp(0.0, 1.0);
    f.plane = plane::KEY;
    for i in 0..w {
        let thick = ((1.4 + 2.8 * noise((k.x + i) as f32 * 0.26, k.y + 25)) * left).round() as i32;
        let inset = if i == 0 || i == w - 1 { 2 } else { i32::from(i == 1 || i == w - 2) };
        for j in 0..thick {
            f.dot(x + i, y - 1 + inset + j, if j == thick - 1 { blue } else { white });
        }
    }
    if k.down > 0.15 {
        for i in 0..7 {
            let q = hash(k.x, i, 26);
            f.rect(x + (q * w as f32) as i32, y + (k.down * (6.0 + 12.0 * hash(k.x, i, 27))) as i32, 1 + (i & 1), 1, white);
        }
    }
    ls.lay(k, [x, y + 1, w, h], text, None);
}
