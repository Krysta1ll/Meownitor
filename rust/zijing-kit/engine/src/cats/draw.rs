//! From a pose to dots. The cat is first laid into cells of its own, each knowing the part it belongs to; the seams between
//! the parts and the outline come from there.

use std::f64::consts::PI;

use super::sprites::letter;
use super::wear::{hue, Mantle, Pinned, Rows, CHERRY, DUCK, FISH, FUR, KERCHIEF, OAT, PINE, UMBRELLA};
use super::{round, Back, Clothes, Face, Feet, Hold, Joint, Neck, Pose, Tail, Wear, Who};
use crate::dots::{ink, plane, Frame, Ink};

/// The light of the place, on the outline of the cat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    /// The way to the lamp, right and down.
    pub to: (f32, f32),
    pub ink: Ink,
}

impl Default for Light {
    fn default() -> Self {
        Self { to: (-0.6, -0.8), ink: CREAM }
    }
}

/// How a cat looks apart from its pose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub wear: Wear,
    /// The face; without one the pose decides whether the eyes look up.
    pub face: Option<Face>,
    pub light: Light,
    /// The outline away from the lamp; without one it is the cat's own.
    pub rim: Option<Ink>,
    /// Facing left.
    pub flip: bool,
    /// How hard the scarf blows, 0 to 1.
    pub wind: f32,
    /// In a gap between two rows of keys: a small helmet, the scarf pulled in.
    pub snug: bool,
    /// A glass bowl over the head, in place of a hat.
    pub helmet: bool,
    /// Seconds, for what moves by itself: wings, cape, scarf, sparks.
    pub t: f32,
    /// Dots a cell.
    pub k: i32,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            wear: Wear::default(),
            face: None,
            light: Light::default(),
            rim: None,
            flip: false,
            wind: 0.0,
            snug: false,
            helmet: false,
            t: 0.0,
            k: 1,
        }
    }
}

const CREAM: Ink = ink(0xfa_ef_d6);

struct Coat {
    body: Ink,
    /// The legs on the far side.
    far: Ink,
    /// Tail and paws.
    tip: Ink,
    /// Where one part of the body lies over another.
    seam: Ink,
    rim: Ink,
}

const MIMI: Coat =
    Coat { body: ink(0x2b_27_25), far: ink(0x1f_1b_1a), tip: ink(0x2b_27_25), seam: ink(0x4b_44_40), rim: ink(0x8d_8f_b5) };
const MOMO: Coat =
    Coat { body: ink(0xf4_e6_d3), far: ink(0xe3_cf_b6), tip: ink(0x5c_3d_2e), seam: ink(0xe3_cf_b6), rim: ink(0x4b_3c_46) };

/// Cells a side, and the cell of (0, 0).
const N: i32 = 76;
const MID: i32 = 38;
const TOP: i32 = 50;

struct Cells {
    /// The part a cell belongs to, counted from 1 in the order they are laid; 0 is empty.
    part: [u8; (N * N) as usize],
    ink: [Ink; (N * N) as usize],
    /// The part being laid.
    n: u8,
    /// 1 facing right, -1 facing left.
    f: i32,
}

impl Cells {
    fn set(&mut self, x: i32, y: i32, c: Ink) {
        let (x, y) = (x + MID, y + TOP);
        if (0..N).contains(&x) && (0..N).contains(&y) {
            let i = (y * N + x) as usize;
            self.part[i] = self.n;
            self.ink[i] = c;
        }
    }

    fn part(&self, x: i32, y: i32) -> u8 {
        let (x, y) = (x + MID, y + TOP);
        if (0..N).contains(&x) && (0..N).contains(&y) { self.part[(y * N + x) as usize] } else { 0 }
    }

    /// A new part: a stroke from `a` to `b`, `ra` thick at one end and `rb` at the other.
    fn limb(&mut self, a: Joint, b: Joint, ra: f64, rb: f64, c: Ink) {
        self.painted(a, b, ra, rb, |_, _| c);
    }

    /// A limb whose colour is asked for at `k` along it (0 to 1) and `d` cells below its middle.
    fn painted(&mut self, a: Joint, b: Joint, ra: f64, rb: f64, c: impl Fn(f64, f64) -> Ink) {
        self.n += 1;
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let q = if a == b { 1.0 } else { dx * dx + dy * dy };
        let (long, r, f) = (q.sqrt(), ra.max(rb) + 1.0, f64::from(self.f));
        let span = |i: usize| ((a[i].min(b[i]) - r).floor() as i32, (a[i].max(b[i]) + r).floor() as i32);
        let ((x0, x1), (y0, y1)) = (span(0), span(1));
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (u, v) = (f64::from(x) - a[0], f64::from(y) - a[1]);
                let k = ((u * dx + v * dy) / q).clamp(0.0, 1.0);
                let (far_u, far_v) = (u - dx * k, v - dy * k);
                // Not `hypot`: its last bit is up to the platform, and a square root is the same everywhere.
                if (far_u * far_u + far_v * far_v).sqrt() < ra + (rb - ra) * k {
                    self.set(x, y, c(k, (v * dx - u * dy) / long * f));
                }
            }
        }
    }

    fn ball(&mut self, at: Joint, r: f64, c: Ink) {
        self.limb(at, at, r, r, c);
    }

    /// A new part: a drawing at (x, y). `turn` says where a column and row of it lie from there.
    fn stamp(&mut self, rows: Rows, x: i32, y: i32, turn: impl Fn(i32, i32) -> (i32, i32)) {
        self.n += 1;
        for (j, row) in (0..).zip(rows) {
            for (i, ch) in (0..).zip(row.bytes()) {
                if ch != b'.' {
                    let (u, v) = turn(i, j);
                    self.set(x + u, y + v, hue(ch));
                }
            }
        }
    }

    /// A drawing held at a joint, facing as the cat does.
    fn pinned(&mut self, (rows, [i0, j0]): Pinned, at: Joint) {
        let f = self.f;
        self.stamp(rows, round(at[0]), round(at[1]), |i, j| ((i - i0) * f, j - j0));
    }
}

fn along(a: Joint, b: Joint, k: f64) -> Joint {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k]
}

fn from(a: Joint, x: f64, y: f64) -> Joint {
    [a[0] + x, a[1] + y]
}

/// Draws a cat with its feet at the dot (x, y), in the plane of the cats. Returns where its front paws are, in the middle
/// between the two.
pub fn draw(frame: &mut Frame, who: Who, pose: &Pose, x: i32, y: i32, look: &Look) -> (f32, f32) {
    let coat = match who {
        Who::Mimi => &MIMI,
        Who::Momo => &MOMO,
    };
    let (wear, t, f) = (look.wear, f64::from(look.t), if look.flip { -1 } else { 1 });
    let side = f64::from(f);
    let (sn, cs) = pose.rot.sin_cos();
    // The whole cat turns about its middle, six cells up.
    let at = |[x, y]: Joint| [(x * cs - (y + 6.0) * sn) * side, x * sn + (y + 6.0) * cs - 6.0];
    let mut cells = Cells { part: [0; (N * N) as usize], ink: [0; (N * N) as usize], n: 0, f };

    tail(&mut cells, pose, wear.tail, coat.tip, at);

    let leg = |cells: &mut Cells, root: Joint, paw: Joint, dx: f64, c: Ink| {
        let (a, b) = (at(from(root, dx, 1.5)), at(paw));
        cells.limb(a, b, 1.7, 1.35, c);
        if who == Who::Momo {
            cells.ball(b, 1.35, coat.tip);
        }
        if let Some([shoe, shaft]) = wear.feet.map(Feet::inks) {
            cells.ball(from(b, 0.0, -1.6), 1.5, shaft);
            cells.ball(b, 1.6, shoe);
        }
    };
    let sleeve = |cells: &mut Cells, paw: Joint, dx: f64, inside: (f64, f64)| {
        if let Some((suit, cuff)) = wear.clothes.and_then(|s| Some((s, s.cuff()?))) {
            let (a, cloth) = (at(from(pose.chest, dx, 1.5)), suit.at(inside.0, inside.1));
            cells.painted(a, along(a, at(paw), 0.62), 2.1, 1.8, |k, _| if k > 0.8 { cuff } else { cloth });
        }
    };
    leg(&mut cells, pose.hip, pose.hind[1], -1.0, coat.far);
    leg(&mut cells, pose.chest, pose.front[1], 1.5, coat.far);
    sleeve(&mut cells, pose.front[1], 1.5, (0.9, 3.0));
    trunk(&mut cells, pose, wear.clothes, coat.body, at);
    leg(&mut cells, pose.hip, pose.hind[0], 2.0, coat.body);
    leg(&mut cells, pose.chest, pose.front[0], -1.0, coat.body);
    sleeve(&mut cells, pose.front[0], -1.0, (0.7, 0.0));

    if let Some(back) = wear.back {
        on_back(&mut cells, pose, back, t, at);
    }

    // The head keeps its pixels: it leans by sliding, and turns only once the cat is really going over.
    let c = at(pose.head);
    let turn = pose.rot + pose.tilt;
    let (hs, hc) = if turn.abs() < 0.6 { (0.0, 1.0) } else { turn.sin_cos() };
    let (hx, hy) = (round(c[0]), round(c[1]));
    if let Some(neck) = wear.neck {
        let at = |x: f64| [c[0] + (x * hc - 4.4 * hs) * side, c[1] + x * hs + 4.4 * hc];
        around_neck(&mut cells, neck, look, at);
    }

    let face = look.face.unwrap_or(if pose.up > 0.6 { Face::Up } else { Face::Neutral });
    let (map, fold) = (who.head(face), if pose.ear > 0.5 { 2 } else { 0 });
    cells.n += 1;
    let head = cells.n;
    for y in -8..=8 {
        for x in -8..=8 {
            let (u, v) = (f64::from(x) * side, f64::from(y));
            let (col, row) = (round(u * hc + v * hs) + 5, round(-u * hs + v * hc) + 5);
            // Ears that lie back sink behind the head.
            let row = if row < 3 { row - fold } else { row };
            let cell = usize::try_from(row).ok().and_then(|r| map.get(r)?.get(usize::try_from(col).ok()?));
            if let Some(&ch) = cell.filter(|ch| **ch != b'.') {
                cells.set(hx + x, hy + y, letter(ch));
            }
        }
    }

    let on = |i: i32, j: i32| {
        let (i, j) = (f64::from(i), f64::from(j));
        (round((i * hc - j * hs) * side), round(i * hs + j * hc))
    };
    if let Some(glasses) = wear.glasses {
        let up = i32::from(face == Face::Up);
        cells.stamp(glasses.drawing(), hx, hy, |i, j| on(i - 5, j - 1 - up));
    }
    if let Some(hat) = wear.hat.filter(|_| !look.helmet) {
        let (rows, bottom) = hat.drawing();
        let wide = rows.iter().map(|r| r.len()).max().unwrap_or(0) as i32;
        // Centred by the brim, so that a bobble hanging to one side does not push the hat off the head.
        let brim = rows.last().map_or(0, |r| r.trim_end_matches('.').len()) as i32;
        let half = if brim > wide - 2 { wide } else { brim } / 2;
        let top = bottom - 5 + 1 - rows.len() as i32;
        cells.stamp(rows, hx, hy, |i, j| on(i - half, j + top));
    }
    let hand = at(pose.front[1]);
    if let Some(hold) = wear.hold {
        cells.pinned(hold.drawing(), hand);
    }

    let mut paint = Paint { frame, x, y, k: look.k };
    let plane = std::mem::replace(&mut paint.frame.plane, plane::CAT);
    outlined(&mut paint, &cells, coat, head, look);
    if look.helmet {
        helmet(&mut paint, &cells, hx, hy, look);
    }
    if let Some(hold) = wear.hold {
        moving(hold, t, |x, y, c| paint.cell(round(hand[0]) + round(x) * f, round(hand[1]) + round(y), c));
    }
    paint.frame.plane = plane;

    let near = at(pose.front[0]);
    let paw = |o: i32, i: usize| (f64::from(o) + (near[i] + hand[i]) / 2.0 * f64::from(look.k)) as f32;
    (paw(x, 0), paw(y, 1))
}

fn tail(cells: &mut Cells, pose: &Pose, on: Option<Tail>, tip: Ink, at: impl Fn(Joint) -> Joint) {
    let [mut a, bend, long] = pose.tail;
    let mut q = from(pose.hip, -3.4, 1.5);
    for i in 0..5 {
        let r = from(q, a.cos() * long, a.sin() * long);
        cells.limb(at(q), at(r), 0.95, 0.95, tip);
        q = r;
        a += bend;
        let Some(thing) = on.filter(|_| i == 2) else { continue };
        let m = at(r);
        match thing {
            Tail::Ribbon => {
                cells.limb(m, from(m, -2.6, -1.4), 0.7, 1.4, hue(b'p'));
                cells.limb(m, from(m, 2.6, -1.4), 0.7, 1.4, hue(b'p'));
                cells.ball(m, 1.1, hue(b'P'));
            }
            Tail::Bell => {
                cells.ball(m, 1.5, hue(b'r'));
                cells.ball(from(m, 0.0, 2.0), 1.3, hue(b'y'));
            }
            // These are not mirrored with the cat, as in the source.
            Tail::Fish => cells.stamp(FISH, round(m[0]) - 4, round(m[1]) - 1, |i, j| (i, j)),
            Tail::Umbrella => cells.stamp(UMBRELLA, round(m[0]) - 3, round(m[1]) - 6, |i, j| (i, j)),
            Tail::Duck => cells.stamp(DUCK, round(m[0]) - 3, round(m[1]) - 5, |i, j| (i, j)),
        }
    }
}

fn trunk(cells: &mut Cells, pose: &Pose, suit: Option<Clothes>, body: Ink, at: impl Fn(Joint) -> Joint) {
    let (hip, chest) = (at(pose.hip), at(pose.chest));
    if pose.arch > 0.0 {
        // No clothes fit an arched back.
        let top = at(from(along(pose.hip, pose.chest, 0.5), 0.0, -pose.arch));
        cells.limb(hip, top, 4.2, 3.8, body);
        cells.n -= 1; // both halves are one part, without a seam
        cells.limb(top, chest, 3.8, 4.1, body);
    } else {
        cells.limb(hip, chest, 4.6, 4.3, body);
        if let Some(suit) = suit {
            cells.painted(at(along(pose.hip, pose.chest, 0.12)), chest, 4.7, 4.5, |k, d| suit.at(k, d));
        }
    }
}

fn on_back(cells: &mut Cells, pose: &Pose, back: Back, t: f64, at: impl Fn(Joint) -> Joint) {
    if let Some((drawing, [dx, dy], flap)) = back.drawing() {
        let b = at(from(pose.chest, dx, dy));
        let up = round(1.2 * (t * flap).sin());
        cells.pinned(drawing, [b[0], f64::from(round(b[1]) - up)]);
        return;
    }
    let hem = at(from(pose.hip, -3.6, -0.6 + 0.5 * (t * 2.0).sin()));
    cells.painted(at(from(pose.chest, -0.5, -2.4)), hem, 2.6, 4.4, |k, d| {
        if d < -2.6 {
            ink(0xf0_8a_63)
        } else if d > 2.2 || (d + 0.4).abs() < 0.6 && k > 0.3 {
            hue(b'R')
        } else {
            hue(b'r')
        }
    });
    cells.ball(at(from(pose.chest, 2.4, -2.4)), 1.0, hue(b'y'));
}

/// `at` gives a place on the neck, from the nape (negative) to the throat.
fn around_neck(cells: &mut Cells, neck: Neck, look: &Look, at: impl Fn(f64) -> Joint) {
    let side = f64::from(cells.f);
    let ring = |cells: &mut Cells, inks: &[u8]| {
        cells.painted(at(-4.2), at(4.2), 1.5, 1.5, |k, _| hue(inks[(k * 9.9) as usize % inks.len()]));
    };
    let scarf = match neck {
        Neck::Bell => {
            cells.limb(at(-3.6), at(3.6), 0.8, 0.8, hue(b'r'));
            return cells.ball(from(at(1.0), 0.0, 1.4), 1.5, hue(b'y'));
        }
        Neck::Tie => {
            let b = at(1.5);
            cells.limb(b, from(b, -3.0 * side, -1.0), 0.6, 1.7, hue(b'r'));
            cells.limb(b, from(b, 3.0 * side, -1.0), 0.6, 1.7, hue(b'r'));
            return cells.ball(b, 1.0, hue(b'R'));
        }
        Neck::Pine => return cape(cells, &PINE, at),
        Neck::Fur => return cape(cells, &FUR, at),
        Neck::Cherry => return cape(cells, &CHERRY, at),
        Neck::Kerchief => return cape(cells, &KERCHIEF, at),
        Neck::Oat => return cape(cells, &OAT, at),
        Neck::Leaves => return ring(cells, b"gG"),
        Neck::Petal => return ring(cells, b"pPw"),
        Neck::Macaron => return ring(cells, b"pwgwyw"),
        Neck::Teal => [hue(b't'), hue(b'T'), hue(b'r')],
        // The loose end has a red of its own, a little lighter than `R`.
        Neck::Scarf => [hue(b'r'), ink(0xc8_43_2f), hue(b'y')],
        Neck::Blue => [hue(b'b'), hue(b'B'), hue(b'w')],
        Neck::Green => [hue(b'g'), hue(b'G'), hue(b'w')],
        Neck::Pink => [hue(b'p'), hue(b'P'), hue(b'w')],
    };
    let [near, loose, end] = scarf;
    let (a, w) = (at(-3.0), f64::from(look.wind));
    let fall = if look.snug { -1.5 } else { 4.0 - 3.4 * w.abs() };
    let e = [a[0] - side * (1.5 + 4.0 * w.abs()), a[1] + fall + (f64::from(look.t) * 9.0).sin() * w];
    cells.limb(a, e, 1.0, 1.0, loose);
    cells.ball(e, 0.9, end);
    cells.limb(at(-3.6), at(3.6), 1.05, 1.05, near);
}

/// It hangs from under the chin over shoulders and chest, wider towards its hem.
fn cape(cells: &mut Cells, m: &Mantle, at: impl Fn(f64) -> Joint) {
    let side = f64::from(cells.f);
    let top = at(-0.6);
    cells.n += 1;
    for j in -1..=m.long {
        let down = f64::from(j);
        let (half, mid) = (3.8 + down * 0.35, top[0] - side * down * 0.3);
        let c = if j == m.long || m.collar && j <= 0 { m.hem } else { m.cloth };
        for x in round(mid - half)..=round(mid + half) {
            cells.set(x, round(top[1]) + j, c);
        }
    }
    let throat = from(at(1.8), 0.0, 1.4);
    if let Some(bow) = m.bow {
        cells.limb(from(throat, -1.6, 0.0), from(throat, 1.6, 0.0), 0.8, 0.8, bow);
    }
    if let Some(bell) = m.bell {
        cells.ball(from(throat, 0.0, 1.2), 1.1, bell);
    }
}

/// The way from cells to the dots of the picture.
struct Paint<'a> {
    frame: &'a mut Frame,
    x: i32,
    y: i32,
    k: i32,
}

impl Paint<'_> {
    fn cell(&mut self, x: i32, y: i32, c: Ink) {
        self.frame.rect(self.x + x * self.k, self.y + y * self.k, self.k, self.k, c);
    }
}

/// The cells, the seams between them, and round them the outline, lit on the lamp's side.
fn outlined(paint: &mut Paint, cells: &Cells, coat: &Coat, head: u8, look: &Look) {
    let (lx, ly) = (round(f64::from(look.light.to.0)), round(f64::from(look.light.to.1)));
    let rim = look.rim.unwrap_or(coat.rim);
    for y in -TOP..N - TOP {
        for x in -MID..N - MID {
            let v = cells.part(x, y);
            let (l, d) = (cells.part(x - 1, y), cells.part(x, y + 1));
            if v == 0 {
                let (r, u) = (cells.part(x + 1, y), cells.part(x, y - 1));
                if l | r | u | d != 0 {
                    let lit = lx < 0 && r != 0 || lx > 0 && l != 0 || ly < 0 && d != 0 || ly > 0 && u != 0;
                    paint.cell(x, y, if lit { look.light.ink } else { rim });
                }
                continue;
            }
            let c = cells.ink[((y + TOP) * N + x + MID) as usize];
            // The tail and the first leg (parts 1 to 6) and neighbours in order run together without a seam.
            let over = |w: u8| w != 0 && w < v - 1 && v > 6;
            paint.cell(x, y, if c == coat.body && v < head && (over(d) || over(l)) { coat.seam } else { c });
        }
    }
}

fn helmet(paint: &mut Paint, cells: &Cells, hx: i32, hy: i32, look: &Look) {
    let (rx, ry, up) = if look.snug { (7.4, 6.0, 0.0) } else { (9.6, 9.0, 1.0) };
    for i in 0..64 {
        let (sn, cs) = (f64::from(i) / 64.0 * PI * 2.0).sin_cos();
        let (x, y) = (round(f64::from(hx) + cs * rx), round(f64::from(hy) - up + sn * ry));
        if cells.part(x, y) == 0 {
            let lamp = cs * f64::from(look.light.to.0) + sn * f64::from(look.light.to.1);
            paint.cell(x, y, if lamp > 0.5 { CREAM } else { ink(if lamp > -0.3 { 0xb5_d6_dc } else { 0x6f_86_a8 }) });
        }
    }
    if !look.snug {
        for (x, y) in [(-6, -6), (-6, -5), (-6, -4), (-5, -7)] {
            paint.cell(hx + x, hy + y, CREAM);
        }
    }
}

/// What moves about a thing in the paw, in cells from the paw.
fn moving(hold: Hold, t: f64, mut dot: impl FnMut(f64, f64, Ink)) {
    match hold {
        Hold::Sparkler => {
            for i in 0..9 {
                let i = f64::from(i);
                let life = t * 2.4 + i / 9.0;
                let (k, a) = (life % 1.0, i * 2.4 + life.floor());
                let c = if k < 0.4 { b'w' } else if k < 0.75 { b'y' } else { b'r' };
                dot(3.0 + a.cos() * k * 5.0, -3.0 + a.sin() * k * 5.0 + k * k * 2.0, hue(c));
            }
        }
        Hold::Rod => {
            for i in 0..12 {
                let i = f64::from(i);
                dot(8.0 + 0.6 * (t * 1.4 + i * 0.2).sin(), -4.0 + i, hue(b'w'));
            }
            dot(8.0, 8.0 + f64::from(round((t * 2.0).sin())), hue(b'r'));
        }
        _ => {}
    }
}
