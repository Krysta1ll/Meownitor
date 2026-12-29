//! 雲海: above the clouds. They roll by in lines between the rows of keys, and peaks stand out of them like islands.

use super::land::{smoke, PINE};
use crate::dots::{bayer, hash, noise, plane};
use crate::press::{Land, Press};
use crate::set::{Pool, EM};

/// A crane: wings up, level, down.
const CRANE: [&[&str]; 3] = [
    &["..........##.......", ".........####......", ".........####......", "..........####.....", "..........#####....", "r#.........#####...", "######.....#####...", "....#############..", "........###########", "..........####...##"],
    &["...................", "...................", "..............#####", "...........#######.", "r#.......#######...", "######.########....", "....############...", "........###########", "..........####...##", "..................."],
    &["r#.................", "######.............", "....############...", "........###########", ".........####....##", ".........####......", "..........####.....", "..........####.....", "...........###.....", "............##....."],
];
const HOUSE: &[&str] = &["......##......", ".....####.....", "....######....", "..##########..", "##############", "..#oooooooo#..", "..#oggo#oo#...", "..#oggo#oo#...", "..#oooo#oo#...", "..##########.."];

/// Where the flat foot of each row of clouds lies, and in which plane; between them there is air.
const ROWS: [(f32, u8); 6] = [(43.0, plane::FAR + 1), (65.0, plane::NEAR), (87.0, plane::NEAR), (109.0, plane::GROUND + 1), (131.0, plane::GROUND + 1), (153.0, plane::GROUND + 1)];

pub fn print(p: &mut Press) {
    p.sheet(52.0);
    p.stars(70, 30.0, 241);
    let sun = p.one(150.0);
    p.disc(sun, 24.0, 12.0, 43.0);
    air(p);
    let (ink, red) = (p.high.ink, p.high.red);
    // far ranges, only their tops
    isles(p, plane::FAR, 0.05, 46.0, 43.0, 25.0, 15.0, 0.75, 257);
    bank(p, 0);
    for i in 0..2 {
        let x = p.wide + 24.0 - (p.v.t * 3.2 + p.v.walk * 0.10 + 60.0 + i as f32 * 21.0).rem_euclid(p.wide + 60.0);
        let y = 14.0 + 7.0 * i as f32 + (p.v.t * 0.35 + i as f32).sin() * 2.0;
        // a few strokes of the wings, then it sails
        let beat = p.v.t * 1.9 + i as f32 * 0.9;
        let wing = if (p.v.t * 0.21 + i as f32 * 0.3).fract() < 0.55 { [0, 1, 2, 1][beat as usize & 3] } else { 1 };
        p.figure(CRANE[wing], p.s(x), p.s(y), plane::CLOUD + plane::THING, false, &[(b'r', red)]);
    }
    // the peak with the hut
    isles(p, plane::MID, 0.16, 168.0, 65.0, 47.0, 24.0, 1.0, 263);
    for (i, x) in p.stand(168.0, 0.16, 30.0) {
        let (x, y) = (x + p.s(168.0 * mid(i, 263)), p.s(65.0 - 47.0 * high(i, 263)));
        let (y, gold) = (y + p.s(4.0), p.high.gold);
        p.figure(HOUSE, x, y, plane::MID + plane::THING, i % 2 == 0, &[(b'g', if p.v.night { gold } else { ink })]);
        smoke(p, x / p.u + 4.0, y / p.u - 9.0, 16.0, 3.0, 9.0, 8, ink);
        if p.v.night {
            p.glow(x, y - 3.0, 12.0, gold, 1.0);
        }
        for (dx, dy, flip) in [(-13.0, 10.0, false), (13.0, 12.0, true)] {
            p.figure(PINE, x + p.s(dx), y + p.s(dy), plane::MID + plane::THING, flip, &[]);
        }
    }
    (1..ROWS.len()).for_each(|r| bank(p, r));
}

/// The air between two rows is a little darker right over the clouds, so that they stand out white. By night what shines down there
/// comes through from under them.
fn air(p: &mut Press) {
    let (night, tone, gold, w, u) = (p.v.night, p.c.air, p.c.gold, p.f.w, p.u);
    p.f.plane = plane::SKY;
    for (r, &(foot, _)) in ROWS.iter().enumerate() {
        let (a, b) = (p.s(foot - 22.0) as i32, p.s(foot) as i32);
        p.f.each(0, a.max(0), w, b, |x, y| {
            let k = (y - a) as f32 / (b - a) as f32;
            if night {
                let under = noise(x as f32 / u * 0.03 + r as f32 * 7.0, 271);
                return if r > 1 && bayer(x, y) < 0.34 * (1.0 - k * 2.6) * (under - 0.25) { Some(gold) } else { (bayer(x, y) < 0.10 + 0.30 * k).then_some(tone) };
            }
            (bayer(x, y) < 0.62 * (k - 0.22)).then_some(tone)
        });
    }
}

/// Where in its stretch a peak stands, 0 to 1, and how high it is.
fn mid(i: i32, seed: i32) -> f32 {
    0.35 + 0.3 * hash(i, 1, seed)
}
fn high(i: i32, seed: i32) -> f32 {
    0.78 + 0.22 * hash(i, 2, seed)
}

/// Peaks one by one, steep, with a shoulder: rock in ink and a screen of blue.
#[allow(clippy::too_many_arguments)]
fn isles(p: &mut Press, plane_: u8, pace: f32, each: f32, foot: f32, tall: f32, half: f32, tone: f32, seed: i32) {
    let top = move |x: f32| {
        let a = x / each;
        let mut up = 0.0_f32;
        for i in a.floor() as i32 - 1..=a.floor() as i32 + 1 {
            let d = (a - i as f32 - mid(i, seed)) * each / half;
            let side = if d < 0.0 { 1.0 } else { 0.86 };
            let peak = (1.0 - (d.abs() * side)).max(0.0).powf(0.62);
            let shoulder = 0.55 * (1.0 - ((d - 0.62).abs() / 0.5)).max(0.0).powf(0.5);
            up = up.max(high(i, seed) * peak.max(shoulder));
        }
        // rough where it is steep
        foot + 2.0 - (tall + 2.0) * up + 1.8 * noise(x * 0.55, seed) * f32::from(u8::from(up > 0.0))
    };
    let blue = p.c.blue;
    p.land(&Land { seed, foot, level: foot, plane: plane_, pace, pool: Pool::Rock, tone: 0.42 * tone, tint: blue, tinted: 0.45, lead: 12, shade: 1.5, sun: p.one(150.0), edge: true }, top);
    // washed in from the ridge, and gone where the clouds begin; the side away from the sun is darker
    let (u, g, w, sun) = (p.u, p.gone(pace) as f32, p.f.w, p.one(150.0));
    p.f.plane = plane_;
    for x in 0..w {
        let at = (x as f32 + g) / u;
        let (t, lean) = (top(at), top(at + 1.5) - top(at - 1.5));
        let away = if (x as f32) / u < sun { lean < 0.0 } else { lean > 0.0 };
        for y in (t * u) as i32 + 1..p.s(foot) as i32 {
            let k = (y as f32 / u - t) / (foot - t);
            if bayer(x, y) < tone * (1.0 - k).powf(1.4) * if away { 0.75 } else { 0.34 } {
                p.f.dot(x, y, blue);
            }
        }
    }
}

/// One line of clouds: white, flat below, its round tops written, and lines in it that follow them.
fn bank(p: &mut Press, r: usize) {
    let (foot, plane_) = ROWS[r];
    let (u, t, night, q) = (p.u, p.v.t, p.v.night, p.v.fine as f32);
    let n = r as i32;
    let slide = t * (0.8 + 0.35 * r as f32) + p.v.walk * (0.10 + 0.15 * r as f32);
    let scale = 14.0 + 2.6 * r as f32;
    let top = move |x: f32| {
        let a = (x + slide + 37.0 * r as f32) / scale;
        let mut best = 0.0_f32;
        for j in a.floor() as i32 - 1..=a.floor() as i32 + 1 {
            if noise(j as f32 * 0.31, 60 + n) > 0.40 {
                let d = (a - j as f32 - 0.5) / (0.66 + 0.3 * hash(j, 1, 61 + n));
                // each swells and sinks by itself
                let swell = 1.0 + 0.10 * (t * 0.5 + hash(j, 3, 61 + n) * 6.0).sin();
                best = best.max((1.0 - d * d).max(0.0).sqrt() * (5.0 + 8.0 * hash(j, 2, 62 + n)) * swell);
            }
        }
        best
    };
    let (body, dots) = if night { (p.c.air, p.c.pale) } else { (p.c.paper, p.c.air) };
    let (base, edge) = (p.s(foot), p.far(p.at(foot).ink, if night { 0.55 } else { 0.35 }));
    p.f.plane = plane_;
    for x in 0..p.f.w {
        let h = top(x as f32 / u) * u;
        for j in 0..h as i32 {
            let y = base as i32 - 1 - j;
            p.f.dot(x, y, if j == h as i32 - 1 { edge } else if x & 1 == 0 && y & 1 == 0 && (j as f32) < h * 0.24 { dots } else { body });
        }
    }
    let step = EM as f32 / q / u;
    let ink = p.at(foot).ink;
    let gone = (slide / step).fract() * step;
    for i in 0..=(p.wide / step) as i32 + 1 {
        let x = i as f32 * step - gone;
        // the letters go with their cloud
        let own = ((slide / step).floor() as i32 + i, n);
        let (h, s) = (top(x), top(x - 1.2) - top(x + 1.2));
        if h < 0.8 {
            continue;
        }
        let pool = if s < -0.9 { Pool::Rise } else if s > 0.9 { Pool::Fall } else { Pool::Crest };
        p.letter(x * u, base - h * u, pool, hash(own.0, own.1, 63) * 0.7, p.far(ink, 0.05), plane_, false);
        for (k, far) in [(0.62, 0.42), (0.30, 0.60)] {
            if h > 4.0 && hash(own.0 / 5, own.1, 64) < 0.75 {
                let s = s * k;
                let pool = if s < -0.9 { Pool::Rise } else if s > 0.9 { Pool::Fall } else { Pool::Flat };
                p.letter(x * u, base - h * k * u, pool, 0.2 + 0.3 * hash(own.0, own.1, 65), p.far(ink, far), plane_, false);
            }
        }
    }
}
