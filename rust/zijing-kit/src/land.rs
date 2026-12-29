//! Scenery, and figures as scenery: a course of values is the crest of a hill, set in type under a sun, with a cat sitting where it
//! stands now. Drawn by the engine of the keyboard, in dots two points wide.

use crate::{mix, Ink, Rect, Sheet, Theme};
pub use meowpuut_vista::place::Place;
use meowpuut_vista::cats::{draw, Act, Look, Who};
use meowpuut_vista::dots::{ink, plane, Frame};
use meowpuut_vista::press::{Inks, Land, Press, View};
use meowpuut_vista::set::{compose, Pool, Set};

pub struct Scene {
    pub at: Rect,
    frame: Frame,
    type_: Vec<Set>,
    fine: i32,
    out: Vec<u32>,
}

impl Scene {
    /// `scale`: pixels of the screen to a point, 1 to 3.
    #[must_use]
    pub fn new(at: Rect, scale: i32) -> Self {
        let frame = Frame::new(at.w / 2, at.h / 2);
        let out = vec![0; (frame.w * frame.h * scale * scale * 4) as usize];
        Self { at, frame, type_: Vec::new(), fine: scale * 2, out }
    }

    /// A fresh sheet in the inks of the page.
    fn press(&mut self, c: &Theme, t: f32) -> Press<'_> {
        self.type_.clear();
        let inks = |mut i: Inks| {
            i.paper = ink(if c.night { c.shade } else { c.card });
            if c.night {
                (i.ink, i.air, i.pale) = (ink(c.mute), ink(0x2B3B68), ink(0x3D5190));
            }
            i
        };
        let v = View { night: c.night, t, fine: self.fine, ..View::default() };
        Press::new(&mut self.frame, &mut self.type_, v, inks(Inks::land(c.night)), inks(Inks::of(c.night)))
    }

    /// One of the engine's places, with the two cats on a deck along its foot.
    pub fn place(&mut self, c: &Theme, place: Place, t: f32, asleep: bool) {
        let mut p = self.press(c, t);
        place.print(&mut p);
        let (w, h) = (self.frame.w, self.frame.h);
        self.frame.plane = plane::KEY;
        self.frame.rect(0, h - 6, w, 6, ink(c.line));
        self.frame.rect(0, h - 5, w, 4, ink(mix(c.card, c.shade, 0.7)));
        (0..w / 24).for_each(|i| self.frame.rect(i * 24 + 20, h - 5, 1, 4, ink(c.line)));
        let act = if asleep { [Act::Sleep, Act::Loaf] } else { [Act::Sit, Act::Sit] };
        for (who, act, x) in [(Who::Momo, act[0], w * 7 / 10), (Who::Mimi, act[1], w * 7 / 10 + 34)] {
            draw(&mut self.frame, who, &act.pose(t), x, h - 7, &Look { t, flip: who == Who::Mimi, ..Look::default() });
        }
    }

    /// The course of `values` (0 to 1, oldest first) as a range of hills at `t` seconds. `warm`: the hills are tinted red.
    pub fn ridge(&mut self, c: &Theme, values: &[f32], t: f32, warm: bool) {
        let (w, h) = (self.frame.w as f32, self.frame.h as f32);
        let mut p = self.press(c, t);
        let u = p.u;
        let (n, sun) = (values.len().max(2) - 1, w * 0.78 / u);
        // the last value stands a little inside, so that the cat has room
        let reach = w - 26.0;
        let at = |x: f32| {
            let k = (x / reach * n as f32).clamp(0.0, n as f32);
            let (i, f) = (k as usize, k.fract());
            let get = |i: usize| values.get(i.min(n)).copied().unwrap_or(0.0).clamp(0.0, 1.0);
            get(i) + (get(i + 1) - get(i)) * f * f * (3.0 - 2.0 * f)
        };
        let top = |x: f32| h - 5.0 - at(x) * (h - 26.0);
        p.sheet(h / u);
        p.stars(30, h * 0.6 / u, 3);
        p.disc(sun, 15.0 / u, 9.0 / u, h / u);
        p.clouds(5, 2, 7.0 / u, 16.0 / u);
        p.birds(2, 8.0 / u, 5);
        let tint = if warm { p.c.red } else { p.c.blue };
        p.land(&Land { seed: 3, foot: h / u, level: h / u, plane: plane::NEAR, pace: 0.0, pool: Pool::Hira, tone: 0.5, tint, tinted: 0.25, lead: 12, shade: 1.3, sun, edge: true },
            |x| top(x * u) / u);
        let x = reach - 2.0;
        let act = if at(x) > 0.85 { Act::Stand } else { Act::Sit };
        draw(&mut self.frame, Who::Mimi, &act.pose(t), x as i32, top(x) as i32, &Look { t, flip: true, ..Look::default() });
    }

    /// How many pixels it is wide and high.
    #[must_use]
    pub fn size(&self) -> [usize; 2] {
        [(self.frame.w * self.fine) as usize, (self.frame.h * self.fine) as usize]
    }

    /// The pixels alone, RGBA.
    pub fn pixels(&mut self) -> &[u32] {
        compose(&self.frame, &self.type_, &[], self.fine, &[0.0; 4], &mut self.out);
        &self.out
    }

    /// Lays it on a picture `wide` pixels across.
    pub fn show(&mut self, out: &mut [u32], wide: usize) {
        compose(&self.frame, &self.type_, &[], self.fine, &[0.0; 4], &mut self.out);
        let (w, s) = ((self.frame.w * self.fine) as usize, self.fine as usize / 2);
        for (j, row) in self.out.chunks_exact(w).enumerate() {
            let i = (self.at.y as usize * s + j) * wide + self.at.x as usize * s;
            out[i..i + w].copy_from_slice(row);
        }
    }
}

/// A cat on a page, its feet at a point.
pub fn cat(p: &mut Sheet, momo: bool, act: Act, x: i32, y: i32, t: f32, left: bool) {
    let mut f = Frame::new(48, 40);
    draw(&mut f, if momo { Who::Momo } else { Who::Mimi }, &act.pose(t), 24, 36, &Look { t, flip: left, ..Look::default() });
    for (i, c) in (0..).zip(&f.px).filter(|(_, c)| **c >> 24 != 0) {
        let rgb: Ink = (c & 0xff) << 16 | c & 0xff00 | c >> 16 & 0xff;
        p.rect(x + (i % 48 - 24) * 2, y + (i / 48 - 36) * 2, 2, 2, rgb);
    }
}

/// The page at the pixels of the screen: every point `scale` pixels a side.
pub fn enlarge(p: &Sheet, scale: i32, out: &mut Vec<u32>) {
    let (w, s) = (p.w as usize, scale as usize);
    out.resize(p.px.len() * s * s, 0);
    for (row, to) in p.px.chunks_exact(w).zip(out.chunks_exact_mut(w * s * s)) {
        let (first, rest) = to.split_at_mut(w * s);
        first.chunks_exact_mut(s).zip(row).for_each(|(d, c)| d.fill(*c));
        rest.chunks_exact_mut(w * s).for_each(|r| r.copy_from_slice(first));
    }
}
