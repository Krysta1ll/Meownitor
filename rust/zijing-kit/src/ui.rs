//! What is worked with: rows, switches, buttons, segments, bars. Each draws itself into a rectangle and keeps nothing; the host
//! holds the state and asks [`Rect`] what was struck.

use crate::{mix, Rect, Sheet, Theme, Type};

/// The height of a row, a finger's or a pointer's.
pub const ROW: i32 = 44;
pub const DENSE: i32 = 32;

pub struct Ui<'a> {
    pub p: &'a mut Sheet,
    pub t: &'a mut Type,
    pub c: Theme,
}

impl Rect {
    #[must_use]
    pub const fn has(&self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }

    #[must_use]
    pub const fn inset(&self, n: i32) -> Self {
        Self::new(self.x + n, self.y + n, self.w - 2 * n, self.h - 2 * n)
    }

    /// The `i`th of `n` rows.
    #[must_use]
    pub const fn row(&self, i: i32, high: i32) -> Self {
        Self::new(self.x, self.y + i * high, self.w, high)
    }
}

impl Ui<'_> {
    /// A page's name at twice the size, and which page of how many it is.
    pub fn head(&mut self, name: &str, number: &str, y: i32) {
        self.t.write(self.p, name, 24, y, self.c.ink, 2);
        let w = self.t.width(number, 1) + 18;
        let r = Rect::new(self.p.w - 24 - w, y, w, 24);
        self.p.plate(r, self.c.card, mix(self.c.paper, self.c.line, 0.7));
        self.t.write(self.p, number, r.x + 9, y + 5, self.c.mute, 1);
    }

    /// Paper with things on it. One a group; space parts groups, not more boxes.
    pub fn card(&mut self, r: Rect) {
        self.p.rect(r.x + 2, r.y + r.h, r.w, 2, mix(self.c.paper, self.c.shade, 0.8));
        self.p.plate(r, self.c.card, self.c.line);
    }

    /// A line of a card: name, what it stands at, a dotted rule above all but the first.
    pub fn row(&mut self, r: Rect, first: bool, name: &str, value: &str) {
        if !first {
            self.p.rule(r.x + 14, r.y - 1, r.w - 28, self.c.shade);
        }
        let y = r.y + (r.h - 12) / 2 - 1;
        self.t.write(self.p, name, r.x + 14, y, self.c.ink, 1);
        self.t.write_to(self.p, value, r.x + r.w - 14, y, self.c.mute, 1);
    }

    /// 52 by 28 points; `step` 0 to 4 is how far its knob has come, a step every 28 milliseconds.
    pub fn switch(&mut self, x: i32, y: i32, step: i32) {
        let on = step >= 2;
        self.p.plate(Rect::new(x, y, 52, 28), if on { self.c.red } else { self.c.card }, self.c.line);
        self.p.rect(x + 6 + 6 * step, y + 6, 16, 16, if on { self.c.on_red } else { self.c.ink });
    }

    /// A lit upper edge, a thick lower one; pressed it sinks by a dot and loses both. One main button a page.
    pub fn button(&mut self, r: Rect, word: &str, main: bool, pressed: bool) {
        let c = self.c;
        let (fill, low) = if main { (c.red, c.red_low) } else { (c.card, c.shade) };
        let r = if pressed { Rect { y: r.y + 2, ..r } } else { r };
        self.p.plate(r, fill, c.line);
        if !pressed {
            if main {
                self.p.rect(r.x + 2, r.y + 2, r.w - 4, 2, mix(c.red, 0xFF_FF_FF, 0.3));
            }
            self.p.rect(r.x + 2, r.y + r.h - 6, r.w - 4, 4, low);
        }
        let x = r.x + (r.w - self.t.width(word, 1)) / 2;
        self.t.write(self.p, word, x, r.y + (r.h - 12) / 2 - if pressed { 1 } else { 2 }, if main { c.on_red } else { c.ink }, 1);
    }

    /// Which of a few; what is chosen is ink, for red is the page's main thing. Gives back where each lies.
    pub fn segment(&mut self, r: Rect, words: &[&str], chosen: usize) -> Vec<Rect> {
        let c = self.c;
        self.p.plate(r, c.card, c.line);
        let w = (r.w - 4) / words.len() as i32;
        (0..).zip(words).map(|(i, word)| {
            let at = Rect::new(r.x + 2 + i * w, r.y + 2, w, r.h - 4);
            let on = i as usize == chosen;
            if on {
                self.p.plate(at.inset(2), c.ink, c.ink);
            }
            let x = at.x + (w - self.t.width(word, 1)) / 2;
            self.t.write(self.p, word, x, at.y + (at.h - 12) / 2 - 1, if on { c.card } else { c.mute }, 1);
            at
        }).collect()
    }

    /// How full, in blocks of six points, so that an eye can count them; full of red from `hot` on.
    pub fn bar(&mut self, x: i32, y: i32, w: i32, part: f32, hot: f32) {
        let n = w / 8;
        let full = if part <= 0.0 { 0 } else { ((n as f32 * part.min(1.0)).round() as i32).max(1) };
        let c = if part >= hot { self.c.red } else { self.c.ink };
        (0..n).for_each(|i| self.p.rect(x + i * 8, y, 6, 8, if i < full { c } else { mix(self.c.card, self.c.shade, 0.7) }));
    }

    /// The figure a page is about, and its unit after it.
    pub fn figure(&mut self, x: i32, y: i32, number: &str, unit: &str) -> i32 {
        let end = self.t.write(self.p, number, x, y, self.c.ink, 4);
        self.t.write(self.p, unit, end + 4, y + 24, self.c.mute, 2)
    }

    /// A word on red: what is so now, never a decoration.
    pub fn flag(&mut self, x: i32, y: i32, word: &str) -> i32 {
        let w = self.t.width(word, 1) + 10;
        self.p.rect(x, y, w, 18, self.c.red);
        self.t.write(self.p, word, x + 5, y + 2, self.c.on_red, 1);
        x + w
    }
}
