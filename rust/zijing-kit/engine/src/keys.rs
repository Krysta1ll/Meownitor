//! The keys as the host lays them out, and how caps and letters are drawn.

use crate::seats::Written;
use crate::dots::{contrast, ink, lum, plane, smooth, Frame, Ink};
use crate::set::{Set, EM, TYPED};

/// A letter or a word as whole dots, at most 64 across and 24 down.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct Mark {
    /// Rows from the top; the highest of the `w` lowest bits is the leftmost dot.
    pub rows: [u64; 24],
    pub w: u8,
    pub h: u8,
}

impl Mark {
    #[must_use]
    pub fn on(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < i32::from(self.w) && y < i32::from(self.h).min(24) && self.rows[y as usize] >> (i32::from(self.w) - 1 - x) & 1 == 1
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    #[default]
    Letter,
    /// Delete, symbols, the change of layout.
    Side,
    Space,
    Enter,
    /// A candidate, and the one that the space bar takes.
    Word,
    Chosen,
    /// Not a key: where the candidates lie.
    Bar,
}

/// Where a key's note stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Beside {
    #[default]
    Below,
    Above,
    /// At the letter's upper right.
    Corner,
    /// In the letter's place, for a word that has no room in dots: as large as the key lets it be, but small on the space bar.
    Middle,
}

/// One key: its place on the board in dots, touching its neighbours.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Key {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub kind: Kind,
    pub mark: Mark,
    /// Smaller type beside the letter, in pixels of the screen enlarged until they can be read ([`grain`]): a reading, a digit.
    pub note: Mark,
    pub beside: Beside,
    /// How far down it is, 0 to 1; a little below 0 when it springs back.
    pub down: f32,
}

/// Paints a rounded cap: `f(across, down, from the edge, what lies under it)`.
pub(crate) fn cap(f: &mut Frame, [x, y, w, h]: [i32; 4], r: i32, mut paint: impl FnMut(i32, i32, i32, Ink) -> Option<Ink>) {
    f.plane = plane::KEY;
    for j in 0..h {
        for i in 0..w {
            let (a, b) = (i.min(w - 1 - i), j.min(h - 1 - j));
            let mut d = a.min(b);
            if a < r && b < r {
                let q = (r as f32 - a as f32 - 0.5).hypot(r as f32 - b as f32 - 0.5);
                if q > r as f32 {
                    continue;
                }
                d = d.min((r as f32 - q) as i32);
            }
            if let Some(c) = paint(i, j, d, f.at(x + i, y + j)) {
                f.dot(x + i, y + j, c);
            }
        }
    }
}

/// Pixels of the screen to a pixel of a note: whole ones, and its twelve stand at least eight points high.
#[must_use]
pub const fn grain(fine: i32) -> i32 {
    (fine * 4 + EM - 1) / EM
}

/// The same for the note of one key: a word in the letter's place is up to two thirds of a letter in dots.
fn grain_of(k: &Key, fine: i32) -> i32 {
    let least = grain(fine);
    if k.beside != Beside::Middle || k.kind == Kind::Space {
        return least;
    }
    (fine * 2 / 3).min((k.w * fine - fine) / i32::from(k.note.w).max(1)).max(least)
}

/// How high a letter of the pixel type is.
const LETTER: i32 = 11;

/// The letters of a board on their way to the picture.
#[derive(Debug)]
pub struct Letters {
    list: Vec<Letter>,
    /// The key they are being laid for.
    pub(crate) key: u16,
    fine: i32,
}

/// By the number of its key; its place, and a pixel of it, in pixels of the screen.
#[derive(Clone, Copy, Debug)]
struct Note {
    key: u16,
    mark: Mark,
    at: (i32, i32),
    grain: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct Letter {
    mark: Mark,
    at: (i32, i32),
    ink: Ink,
    rim: Option<Ink>,
    note: Option<Note>,
}

impl Letters {
    pub(crate) fn new(fine: i32) -> Self {
        Self { list: Vec::new(), key: 0, fine }
    }

    pub(crate) fn clear(&mut self) {
        self.list.clear();
    }

    #[cfg(test)]
    pub(crate) fn laid(&self) -> impl Iterator<Item = (&Mark, (i32, i32))> {
        self.list.iter().filter(|l| l.mark.w > 0).map(|l| (&l.mark, l.at))
    }

    /// Where a key's letter lies in a box, in dots, and its note, in pixels: the two of them together stand in the middle.
    fn places(&self, k: &Key, [x, y, w, h]: [i32; 4]) -> ((i32, i32), (i32, i32)) {
        let (q, g) = (self.fine, grain_of(k, self.fine));
        let (nw, nh) = (i32::from(k.note.w) * g, i32::from(k.note.h) * g);
        let room = if k.note.w > 0 && matches!(k.beside, Beside::Below | Beside::Above) { (nh + q - 1) / q + 1 } else { 0 };
        // a mark that is only a stroke has the room of a letter all the same, so that the notes of a row stand in one line
        let tall = if k.note.w > 0 { i32::from(k.mark.h).max(LETTER) } else { i32::from(k.mark.h) };
        let slack = (tall - i32::from(k.mark.h)) / 2;
        let at = |y: i32, h: i32| (x + (w - i32::from(k.mark.w) + 1) / 2, y + (h - tall + 1) / 2 + slack);
        let mid = (x * 2 + w) * q / 2 - nw / 2;
        match k.beside {
            Beside::Below => { let m = at(y, h - room); (m, (mid, (m.1 - slack + tall + 1) * q)) }
            Beside::Above => { let m = at(y + room, h - room); (m, (mid, (m.1 - slack - 1) * q - nh)) }
            // off the letter's own corner, not the key's
            Beside::Corner => { let m = at(y, h); (m, (((m.0 + i32::from(k.mark.w) + 1) * q).min((x + w) * q - nw), ((m.1 - 1) * q - nh / 2).max(y * q))) }
            Beside::Middle => (at(y, h), (mid, (y * 2 + h) * q / 2 - nh / 2)),
        }
    }

    pub(crate) fn lay(&mut self, k: &Key, b: [i32; 4], ink: Ink, rim: Option<Ink>) {
        let (at, note) = self.places(k, b);
        let note = Note { key: self.key, mark: k.note, at: note, grain: grain_of(k, self.fine) };
        self.list.push(Letter { mark: k.mark, at, ink, rim, note: (k.note.w > 0).then_some(note) });
    }

    /// The first row a key's writing takes: what walks in the row above it ends there.
    pub(crate) fn top(&self, k: &Key) -> i32 {
        let (mark, note) = self.places(k, [k.x, k.y, k.w, k.h]);
        let note = note.1.div_euclid(self.fine);
        match (k.mark.w > 0, k.note.w > 0) {
            (true, true) => mark.1.min(note),
            (true, false) => mark.1,
            (false, true) => note,
            (false, false) => k.y,
        }
    }

    /// How quiet the land has to be round a letter, 0 to 255 for every dot of a picture `w` wide. The fewer dots a letter has, the wider
    /// and the paler are its surroundings: ˙ and ˊ are lost among twigs that ㄅ does not even notice.
    pub(crate) fn calm(&self, k: &Key, w: i32, over: &mut [u8]) {
        let (x, y) = self.places(k, [k.x, k.y, k.w, k.h]).0;
        let (wide, high) = (i32::from(k.mark.w), i32::from(k.mark.h).min(24));
        let strokes: Vec<(i32, i32)> = (0..high).flat_map(|j| (0..wide).map(move |i| (i, j))).filter(|&(i, j)| k.mark.on(i, j)).collect();
        if strokes.is_empty() || strokes.len() >= 30 {
            return;
        }
        let few = 1.0 - smooth((strokes.len() as f32 - 8.0) / 22.0);
        let (reach, most) = (3.0 + 5.0 * few, 0.75 * few);
        let r = reach as i32;
        for (i, j) in (-r..high + r).flat_map(|j| (-r..wide + r).map(move |i| (i, j))) {
            let (u, v) = (x + i, y + j);
            let Some(dot) = (0..w).contains(&u).then(|| over.get_mut((v.max(0) * w + u) as usize)).flatten().filter(|_| v >= 0) else { continue };
            let far = strokes.iter().map(|(a, b)| (a - i).pow(2) + (b - j).pow(2)).min().unwrap_or(0) as f32;
            *dot = (*dot).max((most * smooth(1.6 * (1.0 - far.sqrt() / (reach + 1.0))) * 255.0) as u8);
        }
    }

    /// The strokes of a key and the room of its note.
    pub(crate) fn write(&self, k: &Key, to: &mut Written) {
        let (mark, note) = self.places(k, [k.x, k.y, k.w, k.h]);
        to.mark(&k.mark, mark);
        if k.note.w > 0 {
            let (q, g) = (self.fine, grain_of(k, self.fine));
            let dots = |from: i32, n: u8| (from + i32::from(n) * g).div_euclid(q) + 1 - from.div_euclid(q);
            to.rect([note.0.div_euclid(q), note.1.div_euclid(q), dots(note.0, k.note.w), dots(note.1, k.note.h)]);
        }
    }

    /// `first`: which of the marks the first key's note is.
    pub(crate) fn paint(&self, f: &mut Frame, type_: &mut Vec<Set>, first: u16) {
        for l in &self.list {
            l.paint(f);
            if let Some(note) = &l.note {
                l.write(f, type_, note, first + note.key, self.fine);
            }
        }
    }
}

/// The ink for a dot of a stroke that runs over a cat: what is seen round it counts, for the dot under it is hidden. Its own, the
/// ground's, black or white, whichever is first read beside at least half of that; every colour is read beside one of the last two.
fn upon(f: &Frame, m: &Mark, (x, y): (i32, i32), (i, j): (i32, i32), own: Ink, ground: Ink) -> Ink {
    let round = || (-1..=1).flat_map(|b| (-1..=1).map(move |a| (i + a, j + b))).filter(|&(a, b)| !m.on(a, b)).map(|(a, b)| f.at(x + a, y + b));
    let read = |c: &Ink| round().filter(|r| contrast(*c, *r) >= READ).count() * 2 >= round().count();
    [own, ground, 0].into_iter().find(read).unwrap_or(ink(0xffffff))
}

/// How strongly small type has to stand apart from what is right behind it.
pub(crate) const READ: f32 = 4.5;

/// How wide the ring round a mark is: a tone mark is lost in one that is enough for a letter.
fn ring_of(m: &Mark) -> i32 {
    if i32::from(m.h) * 2 < LETTER { 3 } else { 2 }
}

/// Whether a dot is not of a mark but within the ring of `r` dots round it.
fn ringed(m: &Mark, r: i32, i: i32, j: i32) -> bool {
    !m.on(i, j) && (-r..=r).any(|b| (-r..=r).any(|a| a.abs() + b.abs() < r + 2 && m.on(i + a, j + b)))
}

impl Letter {
    pub(crate) fn lone(mark: &Mark, at: (i32, i32), ink: Ink, rim: Ink) -> Self {
        Self { mark: *mark, at, ink, rim: Some(rim), note: None }
    }

    fn ground(&self) -> Ink {
        self.rim.unwrap_or(ink(if lum(self.ink) < 0.5 { 0xfffaf0 } else { 0x1a1626 }))
    }

    /// The note: its type, and under it dots of the rim, half a dot round every stroke. Over a cat it is in the one ink that is read on
    /// most of it, and has a dot of its ground only where it would not be read.
    fn write(&self, f: &mut Frame, type_: &mut Vec<Set>, &Note { mark: ref m, at: (x, y), grain: g, .. }: &Note, which: u16, q: i32) {
        f.plane = plane::TYPE;
        let strokes = || (0..i32::from(m.h)).flat_map(|j| (0..i32::from(m.w)).map(move |i| (i, j))).filter(|&(i, j)| m.on(i, j));
        let dot = |i: i32, j: i32| ((x + i * g + g / 2).div_euclid(q), (y + j * g + g / 2).div_euclid(q));
        let (mut dark, mut cat) = (0, 0);
        for (i, j) in strokes() {
            let (dx, dy) = dot(i, j);
            if f.plane_at(dx, dy) == plane::CAT {
                cat += 1;
                dark += i32::from(lum(f.at(dx, dy)) < 0.45);
            }
        }
        let ground = self.ground();
        // most of it lies on a cat that is as dark or as light as its ink
        let (own, ground) = if cat * 2 > m.rows.iter().map(|r| r.count_ones() as i32).sum::<i32>() && (dark * 2 > cat) == (lum(self.ink) < 0.45) { (ground, self.ink) } else { (self.ink, ground) };
        for (i, j) in strokes() {
            for (a, b) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
                let half = |v: i32, d: i32| if d < 0 { v * g - q / 2 } else { v * g + g - 1 + q / 2 };
                let (dx, dy) = ((x + half(i, a)).div_euclid(q), (y + half(j, b)).div_euclid(q));
                let at = f.plane_at(dx, dy);
                if at == plane::CAT && contrast(own, f.at(dx, dy)) < READ || at != plane::CAT && at != plane::TYPE && (self.rim.is_some() || own != self.ink) {
                    f.dot(dx, dy, ground);
                }
            }
        }
        type_.push(Set { x, y, ink: own | (g as u32 - 1) << 24, glyph: TYPED + which, plane: plane::TYPE, bold: false });
    }

    /// With a rim it reads on any land: two whole dots of it all round or three, as if letter and rim were cut out of paper together.
    /// A cat goes by behind it and stays whole: there each dot of the letter has the ink that stands out from the cat's.
    pub(crate) fn paint(&self, f: &mut Frame) {
        let (m, (x, y)) = (&self.mark, self.at);
        let (w, h, r) = (i32::from(m.w), i32::from(m.h), ring_of(m));
        f.plane = plane::TYPE;
        if let Some(rim) = self.rim {
            for j in -r..h + r {
                for i in -r..w + r {
                    if ringed(m, r, i, j) && f.plane_at(x + i, y + j) != plane::CAT {
                        f.dot(x + i, y + j, rim);
                    }
                }
            }
        }
        for j in 0..h {
            for i in 0..w {
                if m.on(i, j) {
                    let (a, b) = (x + i, y + j);
                    let c = if f.plane_at(a, b) == plane::CAT { upon(f, m, self.at, (i, j), self.ink, self.ground()) } else { self.ink };
                    f.dot(a, b, c);
                }
            }
        }
    }
}
