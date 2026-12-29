//! One keyboard: a place, the two cats and the keys, moved on by the time that goes by and by what is pressed.

use crate::cats::{draw, Act, Face, Light, Look, Pose, Wear, Who};
use crate::dots::{bayer, contrast, hash, ink, mix, plane, smooth, Frame, Ink};
use crate::keys::{Key, Kind, Letter, Letters, Mark};
use crate::place::Place;
use crate::seats::{Written, POSES};
use crate::press::{blank, Inks, Press, View};
use crate::set::{compose, Set, EM, TYPED};

/// A key sends one through the page: the letters it meets jump.
#[derive(Clone, Copy, Debug)]
struct Ring {
    x: f32,
    y: f32,
    age: f32,
}

/// A letter that has been typed. It springs from its key, and comes down in the page of the land as one of its letters.
#[derive(Clone, Copy, Debug)]
struct Loose {
    /// Which of [`Vista::marks`] it is.
    mark: u16,
    /// The middle of its key, in dots.
    x: f32,
    y: f32,
    walk: f32,
    age: f32,
}

/// A line in the land, and which poses a cat has room for at each dot of it.
struct Lane {
    foot: i32,
    rooms: Vec<u8>,
}

struct Cat {
    who: Who,
    /// The line it walks along, in dots from the top.
    foot: i32,
    x: f32,
    /// Off the ground, and how fast.
    high: f32,
    speed: f32,
    act: Act,
    was: Act,
    change: f32,
    until: f32,
    glad: f32,
}

/// How strongly what is behind a candidate stands apart from their ink at least.
const FAR: f32 = 3.6;
/// Over how many dots it finds its own ink again.
const SOFT: i32 = 6;
/// Colours that are remembered with what they are printed in. A place has a few dozen; while one gives way to another each picture has
/// new ones, and the list begins anew when it is full.
const PALES: usize = 256;

/// How long a place takes to give way to the next, in seconds.
const TURN: f32 = 1.1;
/// How far their paws reach into the row of letters under them, in units.
const INTO: f32 = 3.0;
/// So far apart, in cells of a cat, are the two of them on a line at least.
const APART: i32 = 36;
/// How fast one goes on that has stopped behind letters, in units a second.
const HURRY: f32 = 74.0;
/// How far a key carries the cats, in units.
const STRIDE: f32 = 8.0;
/// How long a typed letter is in the air, how long it stays, and how many there are at most.
const SPRING: f32 = 0.42;
const STAY: f32 = 22.0;
const LOOSE: usize = 48;
/// How long a ring is seen.
const RING: f32 = 0.8;

/// For each plane below the keys how much of what lies in it has come, 0 to 1.
pub type Form = [f32; plane::KEY as usize];

pub struct Vista {
    pub place: Place,
    pub keys: Vec<Key>,
    pub show_cats: bool,
    view: View,
    /// Where the cats still have to go, in units.
    ahead: f32,
    from: Option<(Place, f32)>,
    held: Vec<bool>,
    rings: Vec<Ring>,
    loose: Vec<Loose>,
    /// The letters that have been typed, [`LOOSE`] of them, and behind them the notes of the keys.
    marks: Vec<Mark>,
    /// How many letters have been typed: the next one's number, round and round, for they go in the order they came.
    count: usize,
    /// How often `marks` has changed.
    stamp: usize,
    letters: Letters,
    lanes: Vec<Lane>,
    written: Written,
    /// A cat is on its way to where it can stay.
    restless: bool,
    secret: bool,
    still: bool,
    /// How much of the land is there, plane by plane; none: all of it.
    form: Option<Form>,
    cats: [Cat; 2],
    frame: Frame,
    type_: Vec<Set>,
    other: Frame,
    other_type: Vec<Set>,
    was: Vec<u32>,
    /// How quiet the land is round the letters ([`Letters::calm`]).
    calm: Vec<u8>,
    /// Colours behind the candidates that are too near their ink, by that ink, and what they are printed in there.
    pale: Vec<(Ink, Ink, Ink)>,
    prev_px: Vec<u32>,
    prev_type: Vec<Set>,
    prev_stamp: usize,
    prev_seam: [f32; 4],
    has_prev: bool,
    changed: bool,
}

/// What stands right behind a candidate is printed paler where it would be taken for a part of the word: a tower, a tree by day, the
/// moon by night. From the word outwards it finds its own ink again.
fn recede(f: &mut Frame, words: impl Iterator<Item = [i32; 4]> + Clone, [ink, paper]: [Ink; 2], pale: &mut Vec<(Ink, Ink, Ink)>) {
    let (top, end) = words.clone().fold((f.h, 0), |(a, b), [_, y, _, h]| (a.min(y - SOFT), b.max(y + h + SOFT)));
    let near = |at: i32, from: i32, side: i32| 1.0 - (from - at).max(at - from - side + 1).max(0) as f32 / (SOFT + 1) as f32;
    let mut last = (u32::MAX, 0);
    for y in top.max(0)..end.min(f.h) {
        for x in 0..f.w {
            let k = words.clone().map(|[a, b, w, h]| near(x, a, w).min(near(y, b, h))).fold(0.0, f32::max);
            if k <= 0.0 {
                continue;
            }
            let px = &mut f.px[(y * f.w + x) as usize];
            let c = *px & 0xff_ffff;
            if last.0 != c {
                let known = pale.iter().find(|p| (p.0, p.1) == (ink, c)).map(|p| p.2);
                last = (c, known.unwrap_or_else(|| {
                    let to = (0..=16).map(|k| mix(c, paper, k as f32 / 16.0)).find(|to| contrast(*to, ink) >= FAR).unwrap_or(paper);
                    if pale.len() == PALES {
                        pale.clear();
                    }
                    pale.push((ink, c, to));
                    to
                }));
            }
            if last.1 != c {
                *px = *px & 0xff00_0000 | mix(c, last.1, smooth(k));
            }
        }
    }
}

impl Vista {
    /// A picture of `w` by `h` dots, `fine` pixels of the screen to a dot.
    #[must_use]
    pub fn new(w: i32, h: i32, fine: i32) -> Self {
        let cat = |who, x| Cat { who, foot: 0, x, high: 0.0, speed: 0.0, act: Act::Stand, was: Act::Stand, change: 1.0, until: 0.0, glad: 0.0 };
        let mut new = Self {
            place: Place::Sea,
            keys: Vec::new(),
            show_cats: true,
            view: View { fine: fine.clamp(1, 16), ..View::default() },
            ahead: 0.0,
            from: None,
            held: Vec::new(),
            rings: Vec::new(),
            loose: Vec::new(),
            marks: vec![Mark::default(); LOOSE],
            count: 0,
            stamp: 0,
            letters: Letters::new(fine.clamp(1, 16)),
            lanes: Vec::new(),
            written: Written::default(),
            restless: false,
            secret: false,
            still: false,
            form: None,
            cats: [cat(Who::Momo, 60.0), cat(Who::Mimi, 130.0)],
            frame: Frame::new(w, h),
            type_: Vec::new(),
            other: Frame::new(1, 1),
            other_type: Vec::new(),
            was: Vec::new(),
            calm: Vec::new(),
            pale: Vec::with_capacity(PALES),
            prev_px: vec![0; (w.max(1) * h.max(1)) as usize],
            prev_type: Vec::new(),
            prev_stamp: 0,
            prev_seam: [0.0; 4],
            has_prev: false,
            changed: true,
        };
        new.seat_anew();
        new
    }

    /// The figures of the last picture, and the type that lies between them: what a graphics processor needs.
    #[must_use]
    pub fn parts(&self) -> (&Frame, &[Set]) {
        (&self.frame, &self.type_)
    }

    /// Whether the last [`Self::draw`] differed from the one before it.
    #[must_use]
    pub const fn changed(&self) -> bool {
        self.changed
    }

    /// The type that is not in the table, and a number: they are the same as before while it is.
    #[must_use]
    pub fn marks(&self) -> (&[Mark], usize) {
        (&self.marks, self.stamp)
    }

    /// `plain`: letters on sheets of paper, for whoever asked for more contrast or less that shows through. `secret`: what is typed is
    /// nobody's business, and the picture tells nothing but that a cap went down. `still`: nothing moves by itself.
    pub fn manner(&mut self, plain: bool, secret: bool, still: bool) {
        self.view.plain = plain;
        if secret && !self.secret {
            self.marks[..LOOSE].fill(Mark::default());
            self.stamp += 1;
        }
        if secret || still {
            self.rings.clear();
            self.loose.clear();
        }
        if still {
            (self.from, self.ahead) = (None, 0.0);
            for (k, h) in self.keys.iter_mut().zip(&self.held) {
                k.down = f32::from(u8::from(*h));
            }
        }
        (self.secret, self.still) = (secret, still);
    }

    /// Whether something is on its way: keys, cats, letters in the air, a place that gives way to another.
    #[must_use]
    pub fn busy(&self) -> bool {
        self.ahead > 0.0 || self.restless || self.from.is_some() || !self.rings.is_empty() || self.loose.iter().any(|l| l.age < SPRING)
            || self.keys.iter().any(|k| k.down != 0.0) || self.cats.iter().any(|c| c.high > 0.0 || c.speed != 0.0 || c.glad > 0.0)
    }

    #[must_use]
    pub fn view(&self) -> &View {
        &self.view
    }

    pub fn view_mut(&mut self) -> &mut View {
        &mut self.view
    }

    /// Sets a board at once, with no way from what it was.
    pub fn set(&mut self, place: Place, night: bool, cats: bool) {
        let other = place != self.place;
        (self.place, self.view.night, self.show_cats, self.from) = (place, night, cats, None);
        if other {
            self.seat_anew();
        }
    }

    /// Goes to a place, the old one giving way to it along a ragged front.
    pub fn go(&mut self, place: Place) {
        if place != self.place {
            self.from = (!self.still).then_some((self.place, 0.0));
            self.place = place;
            self.find_lanes();
        }
    }

    /// Lays out the keys. One that is where it was is as far down as it was, whatever is written on it now.
    pub fn lay(&mut self, mut keys: Vec<Key>) {
        let mut held = vec![false; keys.len()];
        for (i, k) in keys.iter_mut().enumerate() {
            if let Some(j) = self.keys.iter().position(|o| (o.x, o.y, o.w, o.h) == (k.x, k.y, k.w, k.h)) {
                k.down = self.keys[j].down;
                held[i] = self.held[j];
            }
        }
        let notes = &self.marks[LOOSE..];
        if notes.len() != keys.len() || notes.iter().zip(&keys).any(|(n, k)| *n != k.note) {
            self.marks.truncate(LOOSE);
            self.marks.extend(keys.iter().map(|k| k.note));
            self.stamp += 1;
        }
        let first = self.keys.is_empty();
        if self.keys == keys {
            return;
        }
        (self.keys, self.held) = (keys, held);
        self.calm.clear();
        self.calm.resize(self.frame.px.len(), 0);
        for k in self.keys.iter().filter(|k| matches!(k.kind, Kind::Letter | Kind::Side)) {
            self.letters.calm(k, self.frame.w, &mut self.calm);
        }
        if first || self.still {
            self.seat_anew();
        } else {
            self.find_lanes();
        }
    }

    fn unit(&self) -> f32 {
        self.frame.unit()
    }

    /// The lines the cats walk along, from the top: over the words and over the keys, a ledge of the place, under every row of letters
    /// with their paws in the tops of the next, and along the space bar; and where on each a cat can rest without touching a letter. A
    /// line with nowhere to rest is none: behind letters they pass, they never stay there.
    fn find_lanes(&mut self) {
        let (u, k) = (self.unit(), self.scale());
        self.written.clear(self.frame.w, self.frame.h);
        for k in &self.keys {
            match k.kind {
                Kind::Bar => {}
                // a plate; and a word the host writes, which is somewhere in its cell
                Kind::Enter | Kind::Chosen => {
                    let k = self.place.look().plate(k);
                    self.written.rect([k.x, k.y, k.w, k.h]);
                }
                Kind::Word if k.mark.w == 0 => self.written.rect([k.x + 2, k.y + 2, k.w - 4, k.h - 4]),
                _ => self.letters.write(k, &mut self.written),
            }
        }
        let into = (INTO * u).round() as i32;
        let letters = || self.keys.iter().filter(|k| k.kind == Kind::Letter);
        let ledge = self.place.ledge().map(|y| (y * u).round() as i32);
        let mut feet: Vec<i32> = ledge.into_iter().collect();
        feet.extend(self.keys.iter().filter(|k| matches!(k.kind, Kind::Word | Kind::Chosen)).map(|k| k.y - 1).min());
        feet.extend(letters().map(|k| self.letters.top(k) - 2).min());
        for k in letters() {
            let below = self.keys.iter().filter(|o| o.y == k.y + k.h && !matches!(o.kind, Kind::Space | Kind::Bar));
            let foot = below.map(|o| self.letters.top(o)).min().map_or(k.y + k.h, |top| top + into);
            // with the paws in the tops of the letters, or clear of them
            feet.extend([foot, foot - into - 2]);
        }
        feet.extend(self.keys.iter().filter(|k| k.kind == Kind::Space).map(|k| k.y + k.h - 4).max());
        if feet.is_empty() {
            feet.push((u * 64.0) as i32);
        }
        feet.sort_unstable();
        feet.dedup();
        self.lanes.clear();
        for foot in feet {
            let rooms = self.written.along(foot, k);
            let much = |r: &[u8]| r.iter().filter(|r| **r != 0).count();
            match self.lanes.last_mut() {
                _ if much(&rooms) == 0 => {}
                // of two lines that nearly are one, that with more room
                Some(last) if foot - last.foot < 8 * k => {
                    if much(&rooms) > much(&last.rooms) {
                        *last = Lane { foot, rooms };
                    }
                }
                _ => self.lanes.push(Lane { foot, rooms }),
            }
        }
    }

    /// Dots to a cell of a cat.
    fn scale(&self) -> i32 {
        self.unit().round().max(1.0) as i32
    }

    /// The poses the `n`-th cat can rest in where it is, a bit each: none, it goes on.
    fn rests(&self, n: usize) -> u8 {
        let c = &self.cats[n];
        let x = (c.x * self.unit()) as usize;
        if self.near(n).is_some() {
            return 0;
        }
        self.lanes.iter().find(|l| l.foot == c.foot).and_then(|l| l.rooms.get(x)).copied().unwrap_or(0)
    }

    /// How far before the `n`-th cat the other one stands, if they would touch.
    fn near(&self, n: usize) -> Option<f32> {
        let (c, o, k) = (&self.cats[n], &self.cats[1 - n], self.scale());
        let ahead = (o.x - c.x) * self.unit();
        ((c.foot - o.foot).abs() < 20 * k && ahead >= 0.0 && ahead < (APART * k) as f32).then_some(ahead)
    }

    /// A cat goes on; at the end of a row it goes on in the next, as writing does. The one before it goes on with it.
    fn advance(&mut self, n: usize, by: f32) {
        let wide = self.frame.w as f32 / self.unit();
        if self.near(n).is_some() {
            self.forward(1 - n, by, wide);
        }
        self.forward(n, if self.near(n).is_some() { 0.0 } else { by }, wide);
    }

    fn forward(&mut self, n: usize, by: f32, wide: f32) {
        let c = &mut self.cats[n];
        c.x += by;
        if c.x > wide + 19.0 {
            c.x = -18.0;
            c.foot = self.lanes.iter().find(|l| l.foot > c.foot).or(self.lanes.first()).map_or(c.foot, |l| l.foot);
        }
    }

    /// Puts both where they can stay, at once: one by the space bar, the other further up.
    fn seat_anew(&mut self) {
        self.find_lanes();
        let feet = |n: usize| self.lanes.get(n).map(|l| l.foot);
        let (last, middle) = (feet(self.lanes.len().wrapping_sub(1)), feet(self.lanes.len() / 2));
        for (n, foot) in [last, middle].into_iter().enumerate() {
            self.cats[n].foot = foot.unwrap_or(self.cats[n].foot);
        }
        for n in 0..2 {
            for _ in 0..2000 {
                if self.rests(n) != 0 {
                    break;
                }
                self.advance(n, 1.0);
            }
            self.settle(n, 0.0);
        }
    }

    /// Takes a pose there is room for.
    fn settle(&mut self, n: usize, t: f32) {
        let rooms = self.rests(n);
        let acts = || POSES.iter().enumerate().filter(move |(i, _)| rooms >> i & 1 == 1).map(|(_, p)| p.0);
        let many = acts().count();
        if many == 0 {
            return;
        }
        // from a walk they stand still first; left to themselves they look about, wash, sit down
        let c = &self.cats[n];
        let stand = matches!(c.act, Act::Walk | Act::Cheer) && rooms & 1 == 1;
        let pick = (hash((t * 3.0) as i32, n as i32, 51) * many as f32) as usize;
        let act = if stand { Act::Stand } else { acts().nth(pick.min(many - 1)).unwrap_or(Act::Stand) };
        let span = if act == Act::Stand { 1.6 } else { 4.0 + 5.0 * hash((t * 7.0) as i32, n as i32, 52) };
        let c = &mut self.cats[n];
        c.go(act, t, span);
        // it does not pass through a pose there is no room for
        if !acts().any(|a| a == c.was) {
            c.change = 1.0;
        }
    }

    /// A finger comes down on a key: the cats take a step in this very frame, and one that stands before the key hops.
    pub fn press(&mut self, i: usize) {
        let Some(&key) = self.keys.get(i) else { return };
        let (x, y, u) = (key.x as f32 + key.w as f32 / 2.0, key.y as f32 + key.h as f32 / 2.0, self.unit());
        self.held[i] = true;
        self.keys[i].down = 1.0;
        if self.still {
            return;
        }
        if self.secret {
            self.ahead = (self.ahead + STRIDE).min(STRIDE * 4.0);
            return;
        }
        if self.rings.len() == 6 {
            self.rings.remove(0);
        }
        self.rings.push(Ring { x, y, age: 0.0 });
        if key.kind == Kind::Letter && key.mark.w > 0 {
            if self.loose.len() == LOOSE {
                self.loose.remove(0);
            }
            let mark = self.count % LOOSE;
            self.marks[mark] = key.mark;
            self.count += 1;
            self.stamp += 1;
            self.loose.push(Loose { mark: mark as u16, x, y, walk: self.view.walk, age: 0.0 });
        }
        for c in &mut self.cats {
            let foot = c.foot;
            let before = foot > key.y && foot - (20.0 * u) as i32 <= key.y + key.h && (c.x * u - x).abs() < key.w as f32 / 2.0 + 13.0 * u;
            if before && c.high == 0.0 {
                c.speed = 78.0;
            }
        }
        if matches!(key.kind, Kind::Enter | Kind::Chosen | Kind::Word) {
            self.cheer(true, true);
        } else {
            self.ahead = (self.ahead + STRIDE).min(STRIDE * 4.0);
        }
    }

    /// For a land that comes about bit by bit.
    pub fn form(&mut self, form: Option<Form>) {
        self.form = form;
    }

    /// A ring through the page without a key.
    pub fn ring(&mut self, x: f32, y: f32) {
        self.rings.push(Ring { x, y, age: 0.0 });
    }

    /// The cats are glad.
    pub fn cheer(&mut self, mimi: bool, momo: bool) {
        if self.still {
            return;
        }
        for c in &mut self.cats {
            if if c.who == Who::Mimi { mimi } else { momo } {
                c.glad = 1.2;
                c.go(Act::Cheer, self.view.t, 1.2);
            }
        }
    }

    pub fn release(&mut self, i: usize) {
        if let Some(h) = self.held.get_mut(i) {
            *h = false;
            if self.still {
                self.keys[i].down = 0.0;
            }
        }
    }

    /// Moves everything on by `dt` seconds.
    pub fn step(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.1);
        self.view.t += dt;
        // faster typing, longer strides; they come to rest softly
        let speed = if self.ahead > 0.0 { (self.ahead * 5.0).clamp(9.0, 74.0) } else { 0.0 };
        let gone = (speed * dt).min(self.ahead);
        self.ahead -= gone;
        self.view.walk += gone;
        let t = self.view.t;
        self.restless = false;
        for n in 0..2 {
            // each has a pace of its own
            self.advance(n, gone * (0.30 + 0.13 * n as f32));
            let c = &mut self.cats[n];
            if c.speed != 0.0 || c.high > 0.0 {
                c.high += c.speed * dt;
                c.speed -= 460.0 * dt;
                if c.high <= 0.0 {
                    (c.high, c.speed) = (0.0, 0.0);
                }
            }
            c.change = (c.change + dt * 6.0).min(1.0);
            c.glad = (c.glad - dt).max(0.0);
            let cheering = c.act == Act::Cheer && t < c.until;
            let rooms = self.rests(n);
            if self.ahead > 0.5 && !cheering {
                self.cats[n].go(Act::Walk, t, 0.25);
            } else if rooms == 0 && self.show_cats {
                // not here: quickly on to where there is room
                self.restless = true;
                self.advance(n, HURRY * dt);
                self.cats[n].go(Act::Walk, t, 0.0);
            } else {
                let c = &self.cats[n];
                let fits = POSES.iter().position(|p| p.0 == c.act).is_some_and(|i| rooms >> i & 1 == 1);
                if t > c.until || !fits && !cheering {
                    self.settle(n, t);
                }
            }
        }
        for (k, h) in self.keys.iter_mut().zip(&self.held) {
            // down at once, up softly
            if *h {
                k.down += (1.0 - k.down) * (dt * 40.0).min(1.0);
            } else {
                k.down = if k.down.abs() < 0.02 { 0.0 } else { k.down * (1.0 - (dt * 13.0).min(1.0)) };
            }
        }
        self.rings.iter_mut().for_each(|r| r.age += dt);
        self.rings.retain(|r| r.age < RING);
        self.loose.iter_mut().for_each(|l| l.age += dt);
        self.loose.retain(|l| l.age < STAY);
        if let Some((_, k)) = &mut self.from {
            *k += dt / TURN;
            if *k >= 1.0 {
                self.from = None;
            }
        }
    }

    /// Lays out the whole picture: figures and type.
    pub fn draw(&mut self) {
        let v = self.view;
        let look = self.place.look();
        let c = look.inks(v.night);
        let u = self.unit();
        let f = &mut self.frame;
        self.type_.clear();
        let horizon = land(self.place, f, &mut self.type_, &mut self.was, v);
        if let Some((old, k)) = self.from {
            if (self.other.w, self.other.h) != (f.w, f.h) {
                self.other = Frame::new(f.w, f.h);
            }
            self.other_type.clear();
            land(old, &mut self.other, &mut self.other_type, &mut self.was, v);
            let (w, h) = (f.w, f.h);
            let still_old = |x: i32, y: i32| behind(x, w, k) + (bayer(x, y) - 0.5) * 0.30 + (hash(x >> 2, y >> 2, 53) - 0.5) * 0.14 > 0.0;
            for y in 0..h {
                for x in 0..w {
                    if still_old(x, y) {
                        f.px[(y * w + x) as usize] = self.other.px[(y * w + x) as usize];
                    }
                }
            }
            let at = |s: &Set| still_old((s.x + EM / 2) / v.fine, (s.y + EM / 2) / v.fine);
            self.type_.retain(|s| !at(s));
            self.type_.extend(self.other_type.iter().filter(|s| at(s)));
        }
        if let Some(form) = &self.form {
            arrive(f, &mut self.type_, form, v, &c, horizon);
        }
        // the writing in a cell, without the room round it
        let words = self.keys.iter().filter(|k| k.kind == Kind::Word).map(|k| [k.x + 3, k.y + 2, k.w - 6, k.h - 4]);
        if words.clone().next().is_some() {
            let [ink, edge, ..] = look.words(v.night);
            recede(f, words, [ink, edge], &mut self.pale);
        }
        // caps of their own need no quiet round them
        if look == crate::look::Look::Simple && !v.plain && !self.calm.is_empty() {
            let paper = look.words(v.night)[1];
            for (px, k) in f.px.iter_mut().zip(&self.calm).filter(|(_, k)| **k != 0) {
                *px = *px & 0xff00_0000 | mix(*px & 0xff_ffff, paper, f32::from(*k) / 255.0);
            }
            for s in &mut self.type_ {
                let (x, y) = ((s.x + EM / 2).div_euclid(v.fine), (s.y + EM / 2).div_euclid(v.fine));
                let k = if (0..f.w).contains(&x) && (0..f.h).contains(&y) { self.calm[(y * f.w + x) as usize] } else { 0 };
                s.ink = mix(s.ink, paper, f32::from(k) / 255.0);
            }
        }
        for r in &self.rings {
            ring(&mut self.type_, r, v, c.red, u);
        }
        self.letters.clear();
        // caps and clothes change where the new land reaches them
        let (from, place, wide) = (self.from, self.place, f.w);
        let at = |x: i32| from.filter(|(_, k)| behind(x, wide, *k) > 0.0).map_or(place, |(old, _)| old);
        for (i, k) in self.keys.iter().enumerate() {
            self.letters.key = i as u16;
            at(k.x + k.w / 2).look().key(f, k, v, &mut self.letters);
        }
        if self.show_cats {
            for cat in &self.cats {
                let x = (cat.x * u) as i32;
                cat.paint(f, v, at(x).wear(cat.who), x, cat.foot - (cat.high * u).round() as i32);
            }
        }
        // letters stand before the cats, so that every key can be read
        self.letters.paint(f, &mut self.type_, LOOSE as u16);
        for l in &self.loose {
            let m = &self.marks[usize::from(l.mark)];
            if l.age < SPRING {
                if !v.plain {
                    spring(f, l, m, c.red, c.paper);
                }
            } else {
                settle(&mut self.type_, l, m, v, u, [c.red, look.land(v.night).ink], look.land(v.night) == c);
            }
        }
        look.front(f, &mut self.type_, v, |x| at(x) == place);
        if let Some((old, _)) = from {
            old.look().front(f, &mut self.type_, v, |x| at(x) == old);
        }
        let same = self.has_prev
            && self.prev_stamp == self.stamp
            && self.prev_seam.map(f32::to_bits) == self.view.seam.map(f32::to_bits)
            && self.prev_px == self.frame.px
            && self.prev_type == self.type_;
        self.changed = !same;
        if !same {
            if self.prev_px.len() != self.frame.px.len() {
                self.prev_px.resize(self.frame.px.len(), 0);
            }
            self.prev_px.copy_from_slice(&self.frame.px);
            self.prev_type.clear();
            self.prev_type.extend_from_slice(&self.type_);
            self.prev_stamp = self.stamp;
            self.prev_seam = self.view.seam;
            self.has_prev = true;
        }
    }

    /// How many pixels of the screen a picture has.
    #[must_use]
    pub const fn size(&self) -> usize {
        (self.frame.w * self.frame.h * self.view.fine * self.view.fine) as usize
    }

    /// The last picture in pixels of the screen, red first, `w * fine` across; `out` is of that [`Self::size`].
    pub fn pixels(&self, out: &mut [u32]) {
        compose(&self.frame, &self.type_, &self.marks, self.view.fine, &self.view.seam, out);
    }
}

/// Prints a place in its look, and says where its sheet is darkest at night.
fn land(place: Place, f: &mut Frame, type_: &mut Vec<Set>, was: &mut Vec<u32>, v: View) -> f32 {
    let look = place.look();
    let mut press = Press::new(f, type_, v, look.land(v.night), look.inks(v.night));
    place.print(&mut press);
    let horizon = press.horizon;
    look.treat(f, was, v);
    horizon
}

/// How far a dot still lies in the old place when `k` of the change is over: the new land comes in from where the cats are heading.
fn behind(x: i32, wide: i32, k: f32) -> f32 {
    1.2 - x as f32 / wide as f32 - smooth(k) * 1.4
}

/// Takes out what has not come yet, dot by dot: the bare sheet lies there, and the type of what is farther away.
fn arrive(f: &mut Frame, type_: &mut Vec<Set>, form: &Form, v: View, c: &Inks, horizon: f32) {
    let w = f.w;
    let there = |x: i32, y: i32, plane: u8| form.get(usize::from(plane)).is_none_or(|k| *k >= 1.0 || *k > 0.0 && 0.4 * x as f32 / w as f32 + 0.6 * hash(x >> 1, y >> 1, 61) < *k);
    for (i, d) in f.px.iter_mut().enumerate() {
        let (x, y, at) = (i as i32 % w, i as i32 / w, (*d >> 24) as u8);
        // the dots round the disc lie in the sky, but come with it
        let at = if at == plane::SKY && *d & 0xff_ffff == c.disc { plane::DISC } else { at };
        if !there(x, y, at) {
            *d = if there(x, y, plane::SKY) { blank(x, y, horizon, v.night, c) } else { c.paper };
        }
    }
    type_.retain(|s| there((s.x + EM / 2) / v.fine, (s.y + EM / 2) / v.fine, s.plane));
}

/// A cat alone, its feet in the middle of the lowest row but one; what is not the cat stays 0.
#[must_use]
pub fn portrait(w: i32, h: i32, who: Who, act: Act, face: Face, t: f32, night: bool) -> Frame {
    let mut f = Frame::new(w, h);
    let (light, rim) = lit(who, night);
    draw(&mut f, who, &act.pose(t), w / 2, h - 2, &Look { face: Some(face), light, rim: Some(rim), t, ..Look::default() });
    f
}

/// How the clay cat on the keyboard moves at one moment, in its points and degrees.
#[derive(Clone, Copy, Debug, Default)]
pub struct Moves {
    pub breath: f32,
    /// Its head goes up.
    pub head: f32,
    /// Its head turns to where it looks.
    pub turn: f32,
    pub ears: [f32; 2],
    pub tail: f32,
    /// Its front paws are lifted.
    pub paws: [f32; 2],
}

/// A cat alone as [`portrait`] has it, that sits as `act` and moves as its fellow of clay does: a point of that one is a dot here.
#[must_use]
pub fn sitter(w: i32, h: i32, who: Who, act: Act, face: Face, moves: &Moves, wear: Wear, night: bool, left: bool) -> Frame {
    let mut pose = act.pose(0.0);
    // Whole dots: where it rests may be just on the edge to the next one.
    let up = f64::from(moves.head + 0.5 * moves.breath).round();
    pose.head = [pose.head[0] + f64::from(moves.turn * 0.25).round(), pose.head[1] - up];
    pose.tail[1] += f64::from(moves.tail) * 0.03;
    if act == Act::Ride {
        // Behind the edge it peeks over, with the rest of it.
        pose.tail = [1.6, 0.0, 1.0];
    }
    pose.ear = f64::from(u8::from(moves.ears.iter().all(|e| e.abs() > 6.5)));
    for ((paw, lift), out) in pose.front.iter_mut().zip(moves.paws).zip([7.5, 5.0]) {
        if lift > 0.3 {
            // Those of a loaf lie under it, and come out for this.
            *paw = [paw[0].max(out), paw[1].min(-0.6) - f64::from(lift)];
        }
    }
    let mut f = Frame::new(w, h);
    let (light, rim) = lit(who, night);
    draw(&mut f, who, &pose, w / 2, h - 2, &Look { wear, face: Some(face), light, rim: Some(rim), flip: left, ..Look::default() });
    f
}

/// The light on a cat's outline, and the outline away from it.
fn lit(who: Who, night: bool) -> (Light, u32) {
    let rim = match (who, night) {
        (Who::Mimi, false) => 0x5b5470,
        (Who::Mimi, true) => 0x8d95c8,
        (Who::Momo, false) => 0x5b3a30,
        (Who::Momo, true) => 0x3a2a48,
    };
    (Light { to: (-1.0, -1.0), ink: ink(if night { 0xd6e0ff } else { 0xfff3da }) }, ink(rim))
}

/// The letters a ring passes jump, and are red for that moment.
fn ring(type_: &mut [Set], r: &Ring, v: View, red: u32, u: f32) {
    let k = r.age / RING;
    let q = v.fine as f32;
    let reach = (5.0 + 58.0 * smooth(k)) * u;
    for s in type_.iter_mut().filter(|s| s.plane >= plane::NEAR) {
        let (x, y) = ((s.x + EM / 2) as f32 / q, (s.y + EM / 2) as f32 / q);
        let d = ((x - r.x).hypot((y - r.y) / 0.62) - reach).abs() / (5.0 * u);
        if d < 1.0 {
            let up = (1.0 - d) * (1.0 - k);
            s.y -= (up * 1.4 * q) as i32;
            if up > 0.30 {
                s.ink = red;
                s.bold = true;
            }
        }
    }
}

/// A typed letter that has come down: small now, a letter of the land that goes by with it. Red at first, then in the ink of the land.
fn settle(type_: &mut Vec<Set>, l: &Loose, m: &Mark, v: View, u: f32, [red, land]: [u32; 2], bold: bool) {
    let q = v.fine;
    let gone = ((v.walk - l.walk) * (0.30 + 0.70 * l.y / (150.0 * u)) * u).floor();
    let (w, h) = (i32::from(m.w), i32::from(m.h));
    let rock = ((v.t * 1.5 + l.x * 0.05).sin() * 0.35 * q as f32) as i32;
    let (x, y) = ((l.x - gone) as i32 * q - w / 2, ((l.y + 9.0 * u) * q as f32) as i32 - h / 2 + rock);
    let fade = ((l.age - 5.0) / 6.0).clamp(0.0, 1.0);
    type_.push(Set { x, y, glyph: TYPED + l.mark, ink: mix(red, land, fade), plane: plane::FRONT, bold });
}

/// The same letter while it is in the air.
fn spring(f: &mut Frame, l: &Loose, m: &Mark, red: u32, paper: u32) {
    let u = f.unit();
    let k = l.age / SPRING;
    let y = l.y - 17.0 * (k * std::f32::consts::PI).sin() * u + k * 9.0 * u;
    let at = (l.x as i32 - i32::from(m.w) / 2, y.round() as i32 - i32::from(m.h) / 2);
    Letter::lone(m, at, red, paper).paint(f);
}

impl Cat {
    fn paint(&self, f: &mut Frame, v: View, wear: Wear, x: i32, y: i32) {
        // the paws go with the ground: a walk is told by the way, not by the clock
        let own = self.who as i32 as f32;
        let at = |a: Act| a.pose(if a == Act::Walk { (v.walk * 1.36 + self.x) / 11.0 } else { v.t + own * 3.1 });
        let pose = if self.high > 0.0 { Act::Cheer.pose(0.0) } else { Pose::mix(&at(self.was), &at(self.act), f64::from(smooth(self.change))) };
        let blink = (v.t * 0.27 + own * 0.4).fract() < 0.035;
        let face = if self.glad > 0.0 || self.high > 0.0 { Face::Happy } else if blink { Face::Blink } else { Face::Neutral };
        let (light, rim) = lit(self.who, v.night);
        let k = f.unit().round().max(1.0) as i32;
        draw(f, self.who, &pose, x, y, &Look { wear, face: Some(face), light, rim: Some(rim), t: v.t, k, ..Look::default() });
    }

    fn go(&mut self, act: Act, t: f32, span: f32) {
        if act != self.act {
            self.was = self.act;
            self.act = act;
            self.change = 0.0;
        }
        self.until = t + span;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dots::{apart, light};
    use crate::seats::{LEFT, ROWS, UP};
    use crate::set;

    /// The keys of a phone, 41 letters of Zhuyin on them, some of them typed.
    fn board(place: Place, night: bool, fine: i32) -> Vista {
        let mut v = Vista::new(201, 150, fine);
        v.set(place, night, true);
        let letter = |n: i32| {
            let rows = set::rows(n as u16);
            let all = rows.iter().fold(0, |a, r| a | r);
            let (low, wide) = (all.trailing_zeros(), 16 - all.leading_zeros() - all.trailing_zeros());
            let used: Vec<u64> = rows.iter().skip_while(|r| **r == 0).map(|r| u64::from(r >> low)).collect();
            let high = used.iter().rposition(|r| *r != 0).unwrap_or(0) + 1;
            Mark { w: wide as u8, h: high as u8, rows: std::array::from_fn(|j| used.get(j).copied().unwrap_or(0)) }
        };
        let mut keys: Vec<Key> = (0..41).map(|i| Key { x: i % 11 * 201 / 11, y: 42 + i / 11 * 22, w: 18, h: 22, mark: letter(i), ..Key::default() }).collect();
        keys.push(Key { x: 2, y: 22, w: 197, h: 18, kind: Kind::Bar, ..Key::default() });
        // words all along the bar, wherever they may stand
        keys.extend((0..10).map(|i| Key { x: 4 + i * 18, y: 22, w: 18, h: 18, kind: Kind::Word, mark: letter(25 + i), ..Key::default() }));
        v.lay(keys);
        v
    }

    /// Boards as the keyboards have them, in dots: how many letters in each row, how far a row is set in, how high the rows are, how
    /// large a letter is; the last row has two keys, the space bar and the return key.
    const BOARDS: [(&str, (i32, i32), &[(i32, i32)], i32, (u8, u8)); 9] = [
        ("zhuyin", (201, 150), &[(11, 0), (10, 9), (10, 9), (11, 0)], 23, (12, 12)),
        ("zhuyin on its side", (330, 125), &[(11, 0), (10, 14), (10, 14), (11, 0)], 17, (12, 12)),
        ("pinyin", (201, 144), &[(10, 0), (9, 10), (7, 30)], 28, (7, 9)),
        ("pinyin on its side", (330, 118), &[(10, 0), (9, 16), (7, 50)], 18, (7, 9)),
        ("nine keys", (201, 144), &[(5, 0), (5, 0), (5, 0)], 28, (18, 11)),
        ("cangjie", (201, 144), &[(10, 0), (9, 10), (7, 30)], 28, (13, 13)),
        ("symbols", (201, 144), &[(10, 0), (10, 0), (7, 30)], 28, (6, 11)),
        ("a small phone", (188, 130), &[(11, 0), (10, 8), (10, 8), (11, 0)], 20, (12, 12)),
        ("a tablet", (512, 200), &[(11, 0), (10, 20), (10, 20), (11, 0)], 32, (24, 24)),
    ];

    /// `words`: how many candidates there are.
    fn laid(place: Place, (_, (w, h), rows, high, (mw, mh)): (&str, (i32, i32), &[(i32, i32)], i32, (u8, u8)), words: i32) -> Vista {
        let mut v = Vista::new(w, h, 3);
        v.set(place, false, true);
        let mark = Mark { w: mw, h: mh, rows: [(1 << mw) - 1; 24] };
        let top = h - high * (rows.len() as i32 + 1) - 2;
        let mut keys = vec![Key { x: 0, y: top - 20, w, h: 18, kind: Kind::Bar, ..Key::default() }];
        keys.extend((0..words).map(|i| Key { x: 6 + i * 36, y: top - 20, w: 30, h: 18, kind: if i == 0 { Kind::Chosen } else { Kind::Word }, ..Key::default() }));
        for (r, &(n, inset)) in (0..).zip(rows) {
            let wide = (w - inset * 2) / n;
            keys.extend((0..n).map(|i| Key { x: inset + i * wide, y: top + r * high, w: wide, h: high, mark, ..Key::default() }));
        }
        let y = top + rows.len() as i32 * high;
        keys.extend([(0, w / 8, Kind::Side), (w / 8, w / 8, Kind::Side), (w / 4, w / 2, Kind::Space), (w * 3 / 4, w / 4, Kind::Enter)].map(|(x, w, kind)| {
            Key { x, y, w, h: high, kind, mark: if kind == Kind::Space { Mark::default() } else { mark }, ..Key::default() }
        }));
        v.lay(keys);
        v
    }

    /// The dots of cats that lie on a stroke, or on a plate or a word of the host's.
    fn touched(v: &Vista) -> Vec<(i32, i32)> {
        let mut f = Frame::new(v.frame.w, v.frame.h);
        for c in &v.cats {
            c.paint(&mut f, v.view, v.place.wear(c.who), (c.x * v.unit()) as i32, c.foot);
        }
        (0..f.px.len() as i32).map(|i| (i % f.w, i / f.w)).filter(|&(x, y)| f.plane_at(x, y) == plane::CAT && v.written.on(x, y)).collect()
    }

    /// Every dot a cat takes in a pose, over time, in any clothes, by day and by night.
    fn outline(act: Act) -> [u64; ROWS] {
        let mut mask = [0_u64; ROWS];
        for who in [Who::Momo, Who::Mimi] {
            for place in Place::ALL {
                for n in 0..700 {
                    let mut f = Frame::new(80, 60);
                    let c = Cat { who, foot: 0, x: 31.7, high: 0.0, speed: 0.0, act, was: act, change: 1.0, until: 99.0, glad: 0.0 };
                    c.paint(&mut f, View { t: n as f32 * 0.137, night: n % 2 == 1, ..View::default() }, place.wear(who), 40, 40);
                    for (i, _) in f.px.iter().enumerate().filter(|(_, px)| (**px >> 24) as u8 == plane::CAT) {
                        mask[(i as i32 / 80 - 40 + UP) as usize] |= 1 << (i as i32 % 80 - 40 + LEFT);
                    }
                }
            }
        }
        mask
    }

    #[test]
    fn the_chosen_word_lies_wholly_on_its_plate() {
        for board in BOARDS {
            for place in Place::ALL {
                for plain in [false, true] {
                    for high in [6, 8, 9, 10, 12, 15] {
                        let mut v = laid(place, board, 0);
                        let word = Key { x: 8, y: 14, w: 40, h: high, kind: Kind::Chosen, ..Key::default() };
                        v.view.plain = plain;
                        v.show_cats = false;
                        v.lay(vec![word]);
                        for night in [false, true] {
                            v.view.night = night;
                            v.draw();
                            let ink = if plain { v.place.look().inks(night).paper } else { v.place.look().words(night)[2] };
                            for (x, y) in (word.y..word.y + high).flat_map(|y| (word.x + 3..word.x + word.w - 3).map(move |x| (x, y))) {
                                assert_eq!(v.frame.plane_at(x, y), plane::KEY, "{} {place:?} {high}: beside the plate at {x}, {y}", board.0);
                                assert!(contrast(v.frame.at(x, y), ink) >= 3.0, "{} {place:?} {high}: not to be read at {x}, {y}", board.0);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_poses_are_no_larger_than_their_outlines() {
        for (act, pose) in POSES {
            let seen = outline(act);
            assert!(pose.iter().zip(&seen).all(|(p, s)| s & !p == 0), "{act:?} is {seen:#x?}");
        }
    }

    #[test]
    fn a_resting_cat_touches_no_letter() {
        for board in BOARDS {
            for place in Place::ALL {
                for words in [0, 5] {
                    let mut v = laid(place, board, words);
                    let mut feet = Vec::new();
                    for stop in 0..12 {
                        // some typing, and time to find a place
                        for i in 0..stop % 4 + 1 {
                            v.press(1 + words as usize + i);
                            v.release(1 + words as usize + i);
                            (0..5).for_each(|_| v.step(0.05));
                        }
                        let mut left = 400;
                        while v.busy() && left > 0 {
                            v.step(0.05);
                            left -= 1;
                        }
                        assert!(left > 0, "{} {place:?} with {words}: they never rest", board.0);
                        for _ in 0..8 {
                            // between two poses, a sixth of a second, an elbow may
                            if v.cats.iter().any(|c| c.change < 1.0) {
                                v.step(0.1);
                                v.step(0.1);
                            }
                            let on = touched(&v);
                            assert_eq!(on, [], "{} {place:?} with {words}, stop {stop}: {:?}", board.0, v.cats.iter().map(|c| (c.foot, c.x, c.act, c.was, c.change)).collect::<Vec<_>>());
                            (0..14).for_each(|_| v.step(0.05));
                        }
                        let [a, b] = &v.cats;
                        assert!((a.foot - b.foot).abs() >= 20 || ((a.x - b.x) * v.unit()).abs() >= APART as f32, "{} {place:?}: one on the other", board.0);
                        feet.extend([a.foot, b.foot]);
                    }
                    feet.sort_unstable();
                    feet.dedup();
                    // a bar full of words leaves a small phone nothing but the row of the space bar
                    assert!(feet.len() > 1 || words == 5, "{} {place:?} with {words}: always on one line, {feet:?}", board.0);
                }
            }
        }
    }

    #[test]
    fn the_ink_of_the_letters_is_theirs_alone() {
        for night in [false, true] {
            let (c, ink) = (Inks::land(night), Inks::of(night).ink);
            for l in [c.red, c.blue, c.green, c.pink, c.gold, c.orange, c.disc, c.ink, c.air, c.pale] {
                assert!(contrast(l, ink) >= 3.0, "{l:06x} night {night}: {}", contrast(l, ink));
            }
        }
    }

    /// What one sees of a place behind the letters: how much of a row's cells is like a letter in lightness (on the mean, in percent),
    /// the bar with its words first, how much of the worst key's, and how strongly the letters stand out from their ground, in the middle and at worst.
    fn seen(place: Place, night: bool) -> (Vec<f32>, f32, f32, f32) {
        const FINE: i32 = 3;
        let mut v = board(place, night, FINE);
        let bare: Vec<Key> = v.keys.iter().map(|k| Key { mark: Mark { rows: [0; 24], ..k.mark }, ..*k }).collect();
        v.show_cats = false;
        let keys = v.keys.clone();
        let ink = light(place.look().words(night)[0]);
        let [mut with, mut without] = [vec![0; v.size()], vec![0; v.size()]];
        let (mut rows, mut worst, mut stand) = ([(0.0, 0.0); 5], 0.0_f32, Vec::new());
        for spot in 0..12 {
            v.view.walk = spot as f32 * 37.0;
            v.view.t = 2.0 + v.view.walk / 40.0;
            for (keys, out) in [(&keys, &mut with), (&bare, &mut without)] {
                v.lay(keys.clone());
                v.draw();
                v.pixels(out);
            }
            for k in keys.iter().filter(|k| matches!(k.kind, Kind::Letter | Kind::Word)) {
                let (mut all, mut like, mut ground, mut count) = (0.0, 0.0, 0.0, 0.0);
                for y in k.y * FINE..(k.y + k.h) * FINE {
                    for x in k.x * FINE..(k.x + k.w) * FINE {
                        let n = (y * v.frame.w * FINE + x) as usize;
                        let l = light(with[n]);
                        all += 1.0;
                        like += f32::from(u8::from(with[n] == without[n] && apart(l, ink) < 2.2));
                        if apart(l, ink) > 1.6 {
                            ground += l;
                            count += 1.0;
                        }
                    }
                }
                let share = like / all * 100.0;
                let row = &mut rows[((k.y - 20) / 22) as usize];
                *row = (row.0 + share, row.1 + 1.0);
                worst = worst.max(share);
                stand.push(apart(ground / count, ink));
            }
        }
        stand.sort_by(f32::total_cmp);
        (rows.iter().map(|r| r.0 / r.1).collect(), worst, stand[stand.len() / 2], stand[0])
    }

    #[test]
    fn every_dot_of_a_letter_is_there_over_a_cat() {
        std::thread::scope(|s| {
            for place in Place::ALL {
                s.spawn(move || {
                    for night in [false, true] {
                        let mut v = board(place, night, 3);
                        let mut over = 0;
                        for spot in 0..240 {
                            for (n, c) in v.cats.iter_mut().enumerate() {
                                (c.x, c.foot) = ((spot % 60) as f32 * 3.7, [63, 86, 109, 130][(spot / 60 + n) % 4]);
                            }
                            v.draw();
                            let written = v.frame.clone();
                            // the same picture before the letters were laid
                            let bare: Vec<Key> = v.keys.iter().map(|k| Key { mark: Mark { rows: [0; 24], ..k.mark }, ..*k }).collect();
                            let marks: Vec<(Mark, (i32, i32))> = v.letters.laid().map(|(m, at)| (*m, at)).collect();
                            let old = std::mem::replace(&mut v.keys, bare);
                            v.draw();
                            v.keys = old;
                            for (m, (x, y)) in &marks {
                                for (i, j) in (0..24).flat_map(|j| (0..64).map(move |i| (i, j))).filter(|&(i, j)| m.on(i, j) && v.frame.plane_at(x + i, y + j) == plane::CAT) {
                                    over += 1;
                                    let c = written.at(x + i, y + j);
                                    let round: Vec<u32> = (-1..=1).flat_map(|b| (-1..=1).map(move |a| (i + a, j + b))).filter(|&(a, b)| !m.on(a, b)).map(|(a, b)| written.at(x + a, y + b)).collect();
                                    let read = round.iter().filter(|r| contrast(c, **r) >= crate::keys::READ).count();
                                    assert!(written.plane_at(x + i, y + j) == plane::TYPE && read * 2 >= round.len(), "{place:?} {night} at {spot}: {i} {j} is {c:06x} among {round:06x?}");
                                }
                            }
                        }
                        assert!(over > 2000, "{over} dots of letters lay on cats");
                    }
                });
            }
        });
    }

    #[test]
    fn letters_are_read_at_a_glance_in_every_place() {
        let cases: Vec<_> = Place::ALL.into_iter().flat_map(|p| [(p, false), (p, true)]).collect();
        let found = std::thread::scope(|s| {
            let runs: Vec<_> = cases.iter().map(|&(p, n)| s.spawn(move || seen(p, n))).collect();
            runs.into_iter().map(|r| r.join().unwrap()).collect::<Vec<_>>()
        });
        let mut bad = 0;
        for ((place, night), (rows, worst, middle, least)) in cases.iter().zip(found) {
            // letters on caps are held to how strongly they stand out from those
            let open = place.look() == crate::look::Look::Simple;
            let good = (!open || rows.iter().all(|r| *r <= 5.0) && worst <= 12.0) && middle >= 7.0 && least >= 4.5;
            bad += usize::from(!good);
            println!("{} {:<8} {:<5} rows {rows:>5.1?} worst {worst:>4.1} | {middle:>4.1} {least:>4.1}", if good { "  " } else { "!!" }, place.id(), if *night { "night" } else { "day" });
        }
        assert!(bad == 0, "{bad} are hard to read");
    }
}
