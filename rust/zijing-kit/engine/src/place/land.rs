//! The places in print. What each of them holds is what the first drawing of 字景 held; it has more in it now, and all of it moves.

use crate::dots::{bayer, hash, mix, plane, noise, noise2, smooth, Ink};
use crate::press::{downs, figure, peaks, Land, Press, Stand};
use crate::set::Pool;

const LIGHTHOUSE: &[&str] = &[
    "....#....", "....#....", "..#####..", ".#######.", "..#ooo#..", "..#ooo#..", ".#######.", "#.#.#.#.#", ".#######.", "...ooo#..", "..#ooo#..", "..#oo##..", "..#####..", "..#####..", "..#ooo##.", ".##ooo##.", ".#oooo##.", ".#######.", ".#######.", ".########", "##ooo####", "##oo#####", "#########",
];
const TORII: &[&str] = &[
    "r.....................r", "rr...................rr", "rrrrrrrrrrrrrrrrrrrrrrr", ".#####################.", "...rrrrrrrrrrrrrrrrr...", "....rr.....r.....rr....", "....rr.....r.....rr....", "..rrrrrrrrrrrrrrrrrrr..", "....rr...........rr....", "....rr...........rr....", "....rr...........rr....", "....rr...........rr....", "....rr...........rr....", "....rr...........rr....", "....rr...........rr....", "....rr...........rr....", "...####.........####...",
];
const SAIL: &[&str] = &["......#......", ".....##......", ".....##o.....", "....###oo....", "...####ooo...", "..#####oooo..", ".######ooooo.", "......#......", "#############", ".##########..", "..########..."];
pub(super) const PINE: &[&str] = &["......##.....", "....######...", "..#####.###..", "......#...#..", "..###.#......", "#######.##...", "..##..####...", "......#.###..", ".....##......", ".....#.......", "....##.......", "....##......."];

pub fn sea(p: &mut Press) {
    let shore = 21.0;
    p.sheet(shore);
    p.stars(26, shore - 3.0, 3);
    p.disc(p.one(126.0), 20.0, 17.0, shore);
    p.clouds(5, 3, 9.0, 17.0);
    p.birds(4, 7.0, 2);
    // an island far out: hair thin words, its crest a line of strokes
    let g = p.gone(0.06);
    let top = |u: f32, x: f32| -> f32 { let q = (x + g as f32) / u; shore - 11.0 * ((noise(q * 0.018, 8) - 0.42) * 2.2).clamp(0.0, 1.0) - 1.6 * noise(q * 0.09, 9) };
    let (u, w, paper, air, night) = (p.u, p.f.w, p.c.paper, p.c.air, p.v.night);
    p.f.plane = plane::FAR;
    let old = p.f.floor;
    p.f.floor = p.s(shore) as i32;
    for x in 0..w {
        let t = top(u, x as f32);
        if t < shore - 2.0 {
            for y in p.s(t) as i32..p.f.floor {
                let shade = x & 1 == 0 && y & 1 == 0 && noise((x + g) as f32 / u * 0.05, 10) > 0.5;
                p.f.dot(x, y, if night { if bayer(x, y) < 0.5 { air } else { paper } } else if shade { air } else { paper });
            }
        }
    }
    p.f.floor = old;
    let hair = p.far(p.high.ink, 0.50);
    p.page(4.0, shore, 12, (0.06, 0.06), plane::FAR, |p, c| {
        let t = top(p.u, c.x);
        let y = c.y / p.u;
        if t > shore - 2.0 || y < t - 1.0 {
            return None;
        }
        if y < t + 1.0 {
            let s = top(p.u, c.x - 2.0) - top(p.u, c.x + 2.0);
            return Some(Stand { pool: if s > 0.5 { Pool::Rise } else if s < -0.5 { Pool::Fall } else { Pool::Flat }, rank: c.h, ink: p.far(p.high.ink, 0.25), lift: 0 });
        }
        (c.word < 0.66).then_some(Stand { pool: Pool::Pinyin, rank: c.h * 0.8, ink: hair, lift: 0 })
    });
    // what stands on the shore
    let near = plane::NEAR + plane::THING;
    for (i, x) in p.stand(230.0, 0.30, 30.0) {
        let (x, y) = (x + p.s(188.0), p.s(shore));
        let red = p.high.red;
        p.figure(LIGHTHOUSE, x, y + 1.0, near, false, &[]);
        for (dx, flip) in [(-26.0, false), (-17.0, true), (-92.0, i % 2 == 0)] {
            p.figure(PINE, x + p.s(dx), y + 1.0, near, flip, &[]);
        }
        if p.v.night {
            // the beam goes round
            let a = p.v.t * 0.55 + i as f32;
            let (lx, ly, gold) = (x, y - 17.0, p.high.gold);
            let reach = a.cos() * 74.0 * p.u;
            let n = reach.abs() as i32;
            for k in 4..n {
                let q = k as f32 / n.max(1) as f32;
                for j in -((q * 7.0) as i32)..=(q * 7.0) as i32 {
                    let (bx, by) = ((lx + reach.signum() * k as f32) as i32, ly as i32 + j - (q * 5.0) as i32);
                    if bayer(bx, by) < 0.42 * (1.0 - q) && by >= 0 && by < p.s(shore) as i32 && bx >= 0 && bx < w {
                        let c = mix(p.f.at(bx, by), gold, 0.6);
                        p.f.plane = plane::CLOUD;
                        p.f.dot(bx, by, c);
                    }
                }
            }
            p.glow(lx, ly, 9.0, gold, 1.0);
        }
        p.figure(TORII, x - p.s(142.0), y + p.s(7.0), near, false, &[(b'r', red)]);
    }
    p.verge(shore, 0.30, plane::NEAR, 12, true);
    let bank = shore + 9.0;
    p.sea(bank, p.foot, Some((p.one(126.0), 17.0)));
    p.f.plane = plane::NEAR;
    let (y0, y1) = (p.s(shore) as i32 + 1, p.s(bank) as i32);
    p.f.rect(0, y0, w, y1 - y0, paper);
    p.page(shore + 2.0, bank - 1.6, 12, (0.30, 0.30), plane::NEAR, |p, c| (c.word < 0.80 - 0.34 * c.k).then_some(Stand { pool: if c.h < 0.8 { Pool::Pixel } else { Pool::Bopo }, rank: c.h * 1.2, ink: p.far(p.high.ink, 0.10), lift: 0 }));
    p.shade(bank, 15.0);
    let x = p.wide + 13.0 - (p.v.t * 0.9 + p.v.walk * 0.22 + 120.0).rem_euclid(p.wide + 39.0);
    let rock = ((p.v.t * 1.1).sin() * 1.2).round();
    p.figure(SAIL, p.s(x), p.s(bank + 13.0) + rock, plane::GROUND + plane::THING, false, &[]);
    p.rock(42.0, 24.0, 14);
    // where the waves break on it
    let foam = (p.v.t * 0.45).fract();
    for i in 0..26 {
        let k = i as f32 / 26.0;
        let y = p.foot - 24.0 * (1.0 - k.powf(1.5)) - 2.0 - 6.0 * hash(i, (p.v.t * 0.45).floor() as i32, 15) * (foam * std::f32::consts::PI).sin();
        let c = if i % 3 == 0 { p.c.blue } else { p.c.ink };
        p.letter(p.s(k * 44.0 + 1.0), p.s(y), Pool::Snow, hash(i, 7, 16), c, plane::FRONT, i % 2 == 0);
    }
}

pub(super) const HUT: &[&str] = &["......###........", ".....#####.......", "....#######.#....", "..###########....", ".#############...", "###############..", "..#ooo###ooo#....", "..#o#o###o#o#....", "..#ooo###ooo#....", "..#######ooo#....", "..#######ooo#...."];
const LANTERN: &[&str] = &["...#...", "..###..", "#######", ".#ggg#.", ".#ggg#.", ".#####.", "...#...", "...#...", "..###..", ".#####."];
const PAGODA: &[&str] = &[
    ".........#.........", ".........#.........", "........###........", ".........#.........", ".......#####.......", ".....#########.....", "...#.#o##o##o#.#...", ".......#####.......", "....###########....", "..#####o##o##o###..", ".......#####.......", "...#############...", ".######o##o##o####.", "......#######......", "..###############..", "######oo##o##oo####", "......#######......", ".#################.", "######oo###oo######", ".....#########.....", ".....##oo#oo##.....", ".....##oo#oo##.....", "...#############...",
];
const DEER: &[&str] = &["#.#.........", "###.........", ".##.........", ".###........", ".##.........", "..#########.", "..##########", "..#########.", "..#..#..#.#.", "..#..#..#.#.", "..#..#..#.#."];
const CACTUS: &[&str] = &["...##....", "...##..#.", "#..##..#.", "#..##..#.", "#..#####.", "####.#...", "..##.....", "..##.....", "..##.....", "..##....."];
const CAMEL: &[&[&str]] = &[
    &["............##.", "...r.......###.", "..rrr.##...#...", ".#rrr####..#...", "############...", "#.#########....", "..##....##.....", "..#.#...#.#....", ".#..#...#..#...", ".#..##.##..##.."],
    &["............##.", "...r.......###.", "..rrr.##...#...", ".#rrr####..#...", "############...", "#.#########....", "..##....##.....", "..##....##.....", "..#.....#......", "..##....##....."],
];
const CABIN: &[&str] = &["....##..#####....", "....####ooooo##..", "..##oooooooooo#..", ".#oooooooooooooo#", "#################", ".##############..", ".##ggg####ggg##..", ".##g#g####g#g##..", ".##ggg####ggg##..", ".########oo####..", ".########oo####.."];
const SNOWMAN: &[&str] = &["..####..", "..####..", ".######.", "..#oo#..", ".#o##o#.", ".#oooo#.", "rrrrrr..", ".#ooooo#", "#oo#ooo#", "#oooooo#", "#oo#ooo#", ".######."];
const RABBIT: &[&str] = &[".#.#...", ".#.#...", ".###...", ".####..", "..#####", "..#####", ".##.##."];
const JUNK: &[&str] = &[
    "...........#..........", ".........r##..........", "...#....rrr##.........", "..r##...rrrr##...#....", "..rr##..rrrrr##.r##...", ".rrrr##.rrrrrr##rr##..", ".rrrrr##rrrrrrr##rr##.", "...#....#######..#....", "...#.......#.....#....", "#..#.......#.....#..##", "######################", ".####################.", "..o##o##o##o##o##o##..", "...################...",
];
const ROCKET: &[&str] = &["....r....", "....r....", "...rrr...", "...rrr...", "..#ooo#..", "..#ooo#..", "..#o#o#..", "..#o#o#..", "..#ooo#..", "..#ooo#..", "..#rrr#..", "..#ooo#..", ".##ooo##.", ".##ooo##.", "#.#####.#", "#..###..#", "....#...."];
const ROVER: &[&str] = &["....#....", "....#..##", "..####.#.", ".########", "#########", ".#.#.#.#.", "###.#.###", ".#..#..#."];
const PLANE: &[&str] = &["#..............", "##.............", "###....##......", "##############.", "##o#o#o#o#o#oo#", ".#############.", "....####.......", "...###........."];
const TREE: &[&str] = &[
    "............g............", "...........ggg...........", "............g............", "............#............", "...........###...........", "..........#r###..........", ".........###o###.........", "..........#####..........", ".........##g####.........", "........####o###r........", ".......######o####.......", ".........#######.........", "........#r#######........", ".......#####o#####.......", "......#######oo##g#......", ".....#######o######......", "........#########........", ".......##g########.......", "......#######o#####......", ".....#########oo##r#.....", "....#r########o######....", "...#########o#########...", "..........#####..........", "..........#####..........",
];

const NEAR_THING: u8 = plane::NEAR + plane::THING;

/// A range of low hills with its words. Gives back its crest, to stand things on.
#[allow(clippy::too_many_arguments)]
pub(super) fn hills(p: &mut Press, plane_: u8, seed: i32, base: f32, rise: f32, wide: f32, foot: f32, sun: f32, tone: f32, pool: Pool, tint: Ink) -> impl Fn(f32) -> f32 + Copy {
    let top = move |x: f32| base - rise * downs(x, wide, seed);
    let pace = [0.0, 0.0, 0.0, 0.0, 0.06, 0.0, 0.14, 0.0, 0.30][usize::from(plane_)];
    p.land(&Land { seed, foot, level: base, plane: plane_, pace, pool, tone, tint, tinted: 0.10, lead: 12, shade: 0.75, sun, edge: true }, top);
    top
}

/// Trees along a crest.
#[allow(clippy::too_many_arguments)]
pub(super) fn grove(p: &mut Press, plane_: u8, pace: f32, each: f32, share: f32, r: f32, seed: i32, leaf: &[Ink], heart: Option<Ink>, top: impl Fn(f32) -> f32) {
    for (i, x) in p.stand(each, pace, 14.0) {
        if hash(i, 1, seed) < share {
            let x = x + p.s(each * 0.7 * hash(i, 2, seed));
            let y = top((x + p.gone(pace) as f32) / p.u);
            let c = leaf[(hash(i, 3, seed) * leaf.len() as f32) as usize % leaf.len()];
            let far = (f32::from(plane::NEAR) - f32::from(plane_)) * 0.09;
            let (c, h) = (p.far(c, far), heart.unwrap_or_else(|| mix(c, p.c.ink, 0.62)));
            p.tree(x, y * p.u + 1.0, r * (0.75 + 0.5 * hash(i, 4, seed)), i * 7 + seed, c, h, plane_);
        }
    }
}

/// A strip of near ground between two heights, set in words.
pub(super) fn page_of_path(p: &mut Press, y0: f32, y1: f32) {
    let (w, paper) = (p.f.w, p.c.paper);
    p.f.plane = plane::NEAR;
    p.f.rect(0, p.s(y0) as i32, w, p.s(y1 - y0) as i32, paper);
    p.page(y0 + 1.0, y1 - 1.0, 12, (0.30, 0.30), plane::NEAR, |p, c| (c.word < 0.74).then_some(Stand { pool: Pool::Hira, rank: c.h * 0.8, ink: p.far(p.c.ink, 0.12), lift: 0 }));
}

/// Grass or grain under the wind: whole gusts of leaning letters go over it.
fn meadow(p: &mut Press, top: f32, dark: Ink, light: Ink, thick: f32) {
    let t = p.v.t;
    p.ground(top, 0.30, |p, c| {
        let gust = noise2(c.wx * 0.022 - t * 0.42, c.k * 3.2 - t * 0.10, 61);
        let near = c.k;
        let on = c.word < thick * (0.55 + 0.45 * near) + 0.16 * gust;
        let blow = smooth((gust - 0.52) * 5.0);
        on.then(|| {
            if c.h < blow {
                Stand { pool: Pool::Blade, rank: c.h * 1.4, ink: p.far(light, 0.35 * (1.0 - near)), lift: (blow * 2.0) as i32 }
            } else if c.h > 0.72 {
                Stand { pool: Pool::Hira, rank: c.h * 0.7, ink: p.far(dark, 0.48 * (1.0 - near)), lift: 0 }
            } else {
                Stand { pool: Pool::Grass, rank: c.h * 1.3, ink: p.far(dark, 0.50 * (1.0 - near)), lift: 0 }
            }
        })
    });
}

/// Reeds in the near corner, bending together.
pub(super) fn reeds(p: &mut Press, n: i32, tip: Ink) {
    p.rock(34.0, 17.0, 71);
    let gust = noise(p.v.t * 0.5, 72) * 0.5 + 0.1;
    for i in 0..n {
        let (x, tall) = (2.0 + 27.0 * hash(i, 1, 73), 17.0 + 20.0 * hash(i, 2, 73));
        let y = p.foot - 14.0 * (1.0 - (x / 34.0).powf(1.5));
        let body = if p.v.night { p.c.pale } else { p.c.ink };
        let m = (tall * p.u) as i32;
        p.f.plane = plane::FRONT;
        for j in 0..m {
            let k = j as f32 / m as f32;
            let bend = (gust + 0.12 * (p.v.t * 1.3 + i as f32).sin()) * k * k * tall * 0.55 + (hash(i, 3, 73) - 0.5) * 9.0 * k;
            let c = if k > 0.72 { tip } else { body };
            let wide = if k > 0.76 && k < 0.95 { 2 } else { 1 };
            p.f.rect(p.s(x + bend) as i32, (p.s(y) - j as f32) as i32, wide, 1, c);
        }
    }
}

#[allow(clippy::too_many_arguments)]
/// Smoke in words: they rise, drift, and thin out.
pub(super) fn smoke(p: &mut Press, x: f32, y: f32, high: f32, wide: f32, drift: f32, n: i32, c: Ink) {
    for i in 0..n {
        let q = p.v.t * 0.09 + hash(i, 1, 81);
        let (k, h) = (q.fract(), hash(i, q.floor() as i32, 82));
        if h < 1.1 - k {
            let (a, b) = (x + (h - 0.5) * wide * (0.3 + 1.7 * k) + drift * k * k + (p.v.t + i as f32).sin() * 0.6, y - high * k);
            let c = p.far(c, 0.15 + 0.6 * k);
            p.letter(p.s(a), p.s(b), if h < 0.5 { Pool::Leaf } else { Pool::Hira }, h, c, plane::CLOUD, k < 0.3);
        }
    }
}

/// Letters coming down: petals, leaves, snow.
pub(super) fn fall(p: &mut Press, n: i32, pool: Pool, fall: f32, slide: f32, inks: &[Ink], seed: i32) {
    let (w, h) = (p.wide, p.foot);
    for i in 0..p.many(n) {
        let (a, b, c) = (hash(i, 1, seed), hash(i, 2, seed), hash(i, 3, seed));
        let y = (b * (h + 12.0) + p.v.t * fall * (0.7 + 0.6 * c)).rem_euclid(h + 12.0) - 6.0;
        let x = (a * (w + 24.0) + p.v.t * slide * (0.5 + c) - p.v.walk * (0.3 + 0.5 * c) + (p.v.t * (0.8 + c) + i as f32).sin() * 3.0).rem_euclid(w + 24.0) - 12.0;
        let turn = hash(i, (p.v.t * (0.8 + c)) as i32, seed + 1);
        p.letter(p.s(x), p.s(y), pool, turn, inks[i as usize % inks.len()], plane::FRONT, c > 0.55);
    }
}

pub fn fields(p: &mut Press) {
    p.sheet(64.0);
    p.stars(40, 34.0, 4);
    let sun = p.one(160.0);
    p.disc(sun, 21.0, 11.0, p.foot);
    p.clouds(6, 3, 12.0, 32.0);
    p.birds(3, 9.0, 5);
    let (green, ink, blue) = (p.c.green, p.c.ink, p.c.blue);
    let _ = hills(p, plane::FAR, 23, 52.0, 27.0, 70.0, 64.0, sun, 0.50, Pool::Kata, blue);
    let mid = hills(p, plane::MID, 11, 58.0, 17.0, 46.0, 66.0, sun, 0.62, Pool::Hira, blue);
    grove(p, plane::MID, 0.14, 12.0, 0.62, 3.6, 31, &[green], None, mid);
    let near = hills(p, plane::NEAR, 3, 64.0, 7.0, 40.0, 72.0, sun, 0.78, Pool::Pixel, green);
    for (i, x) in p.stand(150.0, 0.30, 30.0) {
        let foot = |x: f32, p: &Press| near((x + p.gone(0.30) as f32) / p.u) * p.u + 1.0;
        let (a, b) = (x + p.s(24.0), x + p.s(108.0));
        let (ya, yb, red) = (foot(a, p), foot(b, p), p.c.red);
        p.figure(HUT, a, ya, NEAR_THING, i % 2 == 0, &[]);
        smoke(p, a / p.u + 4.0, ya / p.u - 9.0, 24.0, 4.0, 9.0, 9, ink);
        p.figure(TORII, b, yb, NEAR_THING, false, &[(b'r', red)]);
        if p.v.night {
            let gold = p.c.gold;
            p.glow(a, ya - 3.0, 12.0, gold, 0.9);
        }
    }
    grove(p, plane::NEAR, 0.30, 21.0, 0.70, 6.2, 37, &[green], None, near);
    // the fields: words under the wind, and a stream through them that holds the sky
    meadow(p, 72.0, ink, green, 0.62);
    let (t, gone, u, h, paper) = (p.v.t, p.gone(0.6) as f32, p.u, p.f.h, p.c.paper);
    let (y0, night) = (p.s(76.0) as i32, p.v.night);
    p.f.plane = plane::GROUND + plane::THING;
    for y in y0..h {
        let d = (y - y0) as f32 / u;
        let mid = 122.0 + 26.0 * (d * 0.055 + 0.6).sin() - d * 0.55 - (gone / u * (0.35 + d * 0.012)).rem_euclid(330.0);
        for shift in 0..=(p.wide / 330.0).ceil() as i32 {
            let (a, w) = ((mid + shift as f32 * 330.0) * u, (1.6 + d * 0.105) * u);
            for x in (a - w) as i32..=(a + w) as i32 {
                let bank = (x as f32 - a).abs() > w - 1.0;
                let wave = hash(x / 3, y, 91 + (t * 1.3 + hash(x / 3, y, 92) * 4.0) as i32);
                p.f.dot(x, y, if bank { if hash(x, y, 93) < 0.6 { ink } else { paper } } else if wave < 0.30 { blue } else if night { p.c.air } else { paper });
            }
        }
    }
    fireflies(p, 22, 66.0);
    reeds(p, 6, green);
}

/// Lights that come and go over a field at night.
pub(super) fn fireflies(p: &mut Press, n: i32, top: f32) {
    if !p.v.night {
        return;
    }
    let span = p.wide + 19.0;
    for i in 0..p.many(n) {
        let (a, c) = (hash(i, 1, 101), hash(i, 2, 101));
        let on = (p.v.t * (0.8 + a) + i as f32 * 2.1).sin();
        if on > 0.0 {
            let x = (a * span - p.v.walk * (0.3 + 0.6 * c) + (p.v.t * 0.5 + i as f32).sin() * 5.0).rem_euclid(span) - 10.0;
            let y = top + (p.foot - top) * c + (p.v.t * 0.9 + i as f32 * 1.3).sin() * 3.0;
            let (x, y, gold) = (p.s(x), p.s(y), p.c.gold);
            p.glow(x, y, 4.5, gold, 1.1 * on);
            p.f.plane = plane::FRONT;
            p.f.rect(x as i32, y as i32, 1, 1, gold);
        }
    }
}

/// A front of the town: a dark house with its windows cut out of it.
#[allow(clippy::too_many_arguments)]
fn tower(p: &mut Press, x: f32, base: f32, w: f32, h: f32, seed: i32, plane_: u8, lit: Ink) {
    let u = p.u;
    let (x0, y1, w, h) = (x as i32, p.s(base) as i32, (w * u) as i32, (h * u) as i32);
    let far = (f32::from(plane::NEAR) - f32::from(plane_)) / 4.0;
    let (night, ink) = (p.v.night, p.at(base).ink);
    let body = if night { if far > 0.4 { p.c.air } else { mix(p.c.paper, 0, 0.3) } } else { p.far(ink, 0.62 * far) };
    p.f.plane = plane_;
    p.f.rect(x0, y1 - h, w, h, body);
    let edge = if night { p.far(ink, 0.25 + 0.6 * far) } else { body };
    p.f.plane = plane_ + plane::THING;
    match (hash(seed, 1, 111) * 6.0) as i32 {
        0 => p.f.rect(x0 + w / 2, y1 - h - 6, 1, 6, edge),
        1 => { p.f.rect(x0 + 1, y1 - h - 2, w - 2, 2, body); p.f.rect(x0 + 1, y1 - h - 3, w - 2, 1, edge); }
        2 => for j in 0..w / 2 { p.f.rect(x0 + j, y1 - h - j / 2 - 1, w - 2 * j, 1, if j == 0 { body } else { edge }); },
        3 => { p.f.rect(x0 + 1, y1 - h - 4, 4, 3, edge); p.f.rect(x0 + 2, y1 - h - 1, 1, 1, edge); p.f.rect(x0 + 3, y1 - h - 1, 1, 1, edge); }
        _ => {}
    }
    if night {
        p.f.rect(x0, y1 - h, w, 1, edge);
        p.f.rect(x0, y1 - h, 1, h, edge);
    }
    let paper = p.c.paper;
    for r in 0..(h - 3) / 3 {
        for k in 0..(w - 2) / 2 {
            let on = hash(seed + k, r, 112 + (p.v.t * 0.03 + hash(seed + k, r, 113)).floor() as i32) < if far > 0.4 { 0.30 } else { 0.46 };
            if on {
                p.f.rect(x0 + 1 + k * 2, y1 - h + 2 + r * 3, 1, if hash(seed, k, 114) < 0.3 { 2 } else { 1 }, if night { lit } else { paper });
            }
        }
    }
}

/// A road with its lanes, the wires' shade and, by night, every light over it drawn out in the wet.
fn road(p: &mut Press, top: f32) {
    let (night, u) = (p.v.night, p.u);
    p.ground(top, 0.20, |p, c| {
        let lane = c.k;
        (c.word < 0.40 + 0.22 * lane).then_some(Stand { pool: if c.h < 0.55 { Pool::Flat } else if c.h < 0.8 { Pool::Dust } else { Pool::Kata }, rank: c.h, ink: p.far(p.c.ink, 0.45 * (1.0 - lane)), lift: 0 })
    });
    let ink = p.c.ink;
    p.f.plane = plane::GROUND + plane::THING;
    for (k, y) in [(0.45_f32, top + 30.0), (0.9, top + 60.0)] {
        let len = 15.0 + 20.0 * k;
        for (_, x) in p.stand(len * 1.7, 0.30 + 0.62 * k, len) {
            let c = if night { p.c.pale } else { ink };
            for j in 0..(1.0 + 1.6 * k * u) as i32 {
                p.f.rect(x as i32 + j * 2, p.s(y) as i32 + j, p.s(len) as i32, 1, c);
            }
        }
    }
    p.f.rect(0, p.s(top) as i32, p.f.w, 1, ink);
    if !night {
        return;
    }
    let gold = p.c.gold;
    p.mirror(top, 74.0, 0.45, 0.8, |seen| (seen & 0xff_ffff == gold).then_some(gold));
}

/// A house of the street: a front of paper with its lines drawn, a roof, and a shop below. Its roof is black where it stands higher
/// than the letters.
fn house(p: &mut Press, x: f32, base: f32, w: f32, h: f32, seed: i32) {
    let (x0, y1, w, h) = (x as i32, p.s(base) as i32, p.s(w) as i32, p.s(h) as i32);
    let (night, c, y0) = (p.v.night, p.c, y1 - h);
    let wall = if night { mix(c.paper, 0, 0.3) } else { c.paper };
    p.f.plane = plane::NEAR;
    p.f.rect(x0, y0, w, h, wall);
    p.f.plane = NEAR_THING;
    p.f.rect(x0, y0, 1, h, c.ink);
    p.f.rect(x0 + w - 1, y0, 1, h, c.ink);
    let roof = if night { p.far(p.at(base - h as f32 / p.u).ink, 0.35) } else { p.at(base - h as f32 / p.u).ink };
    match (hash(seed, 1, 111) * 4.0) as i32 {
        // tiles, hanging over at both sides
        0 | 1 => for j in 0..6 {
            p.f.rect(x0 - 2 + j, y0 - j, w + 4 - 2 * j, 1, if j == 1 { wall } else { roof });
        },
        // a flat one with a tank for water on it
        2 => {
            p.f.rect(x0 - 1, y0, w + 2, 2, roof);
            p.f.rect(x0 + 3, y0 - 5, 5, 4, roof);
            p.f.rect(x0 + 4, y0 - 1, 1, 1, roof);
            p.f.rect(x0 + 6, y0 - 1, 1, 1, roof);
        }
        // a stepped front with an aerial
        _ => {
            p.f.rect(x0, y0 - 1, w, 2, roof);
            p.f.rect(x0 + w / 4, y0 - 4, w - w / 4 * 2, 4, roof);
            p.f.rect(x0 + w - 4, y0 - 9, 1, 8, roof);
            p.f.rect(x0 + w - 6, y0 - 8, 5, 1, roof);
        }
    }
    for r in 0..(h - 17) / 7 {
        for k in 0..(w - 4) / 5 {
            let (a, b) = (x0 + 3 + k * 5, y0 + 4 + r * 7);
            let lit = hash(seed + k, r, 112 + (p.v.t * 0.03 + hash(seed + k, r, 113)).floor() as i32) < 0.55;
            p.f.rect(a, b, 3, 3, if night { if lit { c.gold } else { c.air } } else { p.far(c.ink, 0.25) });
            if !night && lit {
                p.f.rect(a + 1, b, 1, 3, wall);
            }
        }
    }
    // the shop: an awning, a lit front, a door, a sign that hangs out
    p.f.rect(x0, y1 - 11, w, 1, c.ink);
    for k in 0..w / 2 {
        p.f.rect(x0 + k * 2, y1 - 10, 2, 3, if k & 1 == 0 { c.gold } else { wall });
        p.f.rect(x0 + k * 2, y1 - 7, 1, 1, if k & 1 == 0 { c.gold } else { wall });
    }
    p.f.rect(x0 + 2, y1 - 5, w - 9, 4, if night { c.gold } else { p.far(c.ink, 0.55) });
    p.f.rect(x0 + w - 5, y1 - 6, 3, 6, if night { mix(c.gold, 0, 0.35) } else { c.ink });
    if hash(seed, 10, 30) < 0.6 {
        let mark: &[&str] = [&[".o.", "ooo", "o.o"][..], &["o.o", ".o.", "ooo"][..], &["ooo", ".o.", ".o."][..], &["o.o", "ooo", "o.o"][..]][(hash(seed, 12, 30) * 4.0) as usize % 4];
        let ys = y1 - 23;
        p.f.rect(x0 + w - 1, ys, 5, 11, c.gold);
        p.f.sprite(mark, x0 + w, ys + 1, &[(b'o', wall)], 1, false);
        p.f.sprite(&[".o.", "ooo", ".o."], x0 + w, ys + 6, &[(b'o', wall)], 1, false);
        if night {
            p.glow((x0 + w + 1) as f32, (ys + 5) as f32, 11.0, c.gold, 0.7);
        }
    }
}

pub fn street(p: &mut Press) {
    p.sheet(56.0);
    p.stars(26, 30.0, 34);
    crescent(p, 30.0, 12.0, 8.0);
    p.clouds(37, 2, 13.0, 26.0);
    let gold = p.c.gold;
    for (i, x) in p.stand(13.0, 0.08, 18.0) {
        tower(p, x, 58.0, 11.0 + 5.0 * hash(i, 5, 29), 16.0 + 30.0 * hash(i, 4, 29), i * 13 + 2, plane::FAR, gold);
    }
    for (i, x) in p.stand(27.0, 0.30, 34.0) {
        house(p, x, 64.0, 18.0 + 7.0 * hash(i, 5, 30), 17.0 + 20.0 * hash(i, 6, 30), i * 17 + 5);
    }
    road(p, 64.0);
    lamps(p, 88.0);
    wires(p, 18.0);
}

/// A thin moon; by day it is there too, cut in ink.
fn crescent(p: &mut Press, x: f32, y: f32, r: f32) {
    let (cx, cy, rr) = (p.s(x), p.s(y), p.s(r));
    let c = if p.v.night { p.high.disc } else { p.high.ink };
    p.f.plane = plane::DISC;
    p.f.oval(cx, cy, rr, rr, |i, j, _| ((i as f32 + 0.5 - cx - rr * 0.42).hypot(j as f32 + 0.5 - cy + rr * 0.22) > rr * 0.86).then_some(c));
}

fn lamps(p: &mut Press, each: f32) {
    for (_, x) in p.stand(each, 0.42, 14.0) {
        let (x, y, ink, gold) = (x + p.s(40.0), p.s(72.0), p.c.ink, p.c.gold);
        p.figure(&["..#####..", ".#.....#.", "ggg...ggg", "ggg...ggg", ".#.....#.", "....#....", "....#....", "....#....", "....#....", "....#....", "....#....", "....#....", "....#....", "....#....", "....#....", "....#....", "...###...", "..#####.."], x, y, plane::GROUND + plane::THING, false, &[(b'g', if p.v.night { gold } else { ink })]);
        if p.v.night {
            for q in [-3.0, 3.0] {
                p.glow(x + q, y - 15.0, 11.0, gold, 1.0);
            }
        }
    }
}

/// Wires across the street, and who sits on them.
fn wires(p: &mut Press, y: f32) {
    let g = p.gone(0.30);
    let ink = p.far(p.high.ink, if p.v.night { 0.45 } else { 0.0 });
    let u = p.u;
    let at = move |x: f32, k: f32| { let q = ((x + g as f32) / u / 120.0).rem_euclid(1.0); (y + k * 4.0 + 22.0 * q * (1.0 - q)) * u };
    for k in [0.0, 1.0] {
        p.f.plane = plane::NEAR + plane::THING;
        for x in 0..p.f.w {
            p.f.dot(x, at(x as f32, k) as i32, ink);
        }
    }
    for (i, x) in p.stand(17.0, 0.30, 4.0) {
        if hash(i, 1, 131) < 0.34 {
            let hop = ((p.v.t * 0.6 + hash(i, 2, 131) * 9.0).sin() > 0.93) as i32;
            p.f.plane = plane::NEAR + plane::THING;
            p.f.sprite(&[".##", "###", ".#."], x as i32, at(x, 0.0) as i32 - 3 - hop, &[(b'#', p.high.ink)], 1, i % 2 == 0);
        }
    }
}

pub fn bamboo(p: &mut Press) {
    p.sheet(64.0);
    p.stars(12, 40.0, 6);
    p.disc(p.one(118.0), 30.0, 11.0, p.foot);
    let (green, ink) = (p.c.green, p.c.ink);
    let t = p.v.t;
    // far stems are only strokes, set one under the other
    for (each, pace, far, seed) in [(4.2, 0.10, 0.62, 7), (7.4, 0.18, 0.40, 12)] {
        for (i, x) in p.stand(each, pace, 4.0) {
            let x = x + p.s(each * 0.6 * hash(i, 1, seed));
            let sway = (t * 0.5 + i as f32).sin() * 1.2;
            let c = p.far(if hash(i, 2, seed) < 0.3 { green } else { ink }, far);
            let mut y = -2.0 + 6.0 * hash(i, 3, seed);
            while y < 60.0 + 8.0 * hash(i, 4, seed) {
                let k = 1.0 - y / 64.0;
                let joint = hash(i, y as i32 / 9, seed + 1) < 0.16;
                p.letter(x + p.s(sway * k), p.s(y), if joint { Pool::Flat } else { Pool::Stem }, hash(i, y as i32, seed + 2), c, plane::FAR, false);
                y += 2.0;
            }
        }
        p.mist(30.0, 64.0, 0.45);
    }
    let (floor, u) = (64.0, p.u);
    p.ground(floor, 0.26, |p, c| {
        let light = noise2(c.wx * 0.05 + (t * 0.2).sin() * 0.3, c.k * 4.0, 141);
        let fallen = c.h > 0.86;
        (c.word < 0.62 - 0.42 * smooth((light - 0.5) * 4.0) + 0.16 * c.k).then_some(Stand { pool: if fallen { Pool::Blade } else if c.h < 0.5 { Pool::Grass } else { Pool::Hira }, rank: c.h, ink: p.far(if fallen || c.h < 0.12 { p.c.green } else { p.c.ink }, 0.45 * (1.0 - c.k)), lift: 0 })
    });
    // near stems: joints, a light edge, twigs with leaves
    let near: [(i32, f32); 2] = [(0, p.s(5.0)), (1, p.f.w as f32 - p.s(6.0))];
    for (wide, foot, seed) in [(3, 58.0, 53), (5, 92.0, 57)] {
        // those of the wood end where it does; two stand nearer, at the edges, and stay there
        let stems = p.stand(25.0, 0.30, 14.0).filter(|_| seed == 53).map(|(i, x)| (i, x + 12.5 * hash(i, 2, 53) * u)).chain(near.into_iter().filter(|_| seed == 57));
        for (i, x) in stems {
            let sway = (t * 0.45 + i as f32 * 1.3).sin() * 1.4;
            let lean = (hash(i, 3, seed) - 0.5) * if seed == 53 { 8.0 } else { 3.0 };
            let (y1, w) = (p.s(foot + 8.0 * hash(i, 4, seed)) as i32, (wide as f32 * p.u).round() as i32);
            let dark = mix(green, ink, if p.v.night { 0.0 } else { 0.45 });
            let light = mix(green, p.c.paper, 0.45);
            p.f.plane = if seed == 53 { NEAR_THING } else { plane::FRONT };
            for y in 0..y1 {
                let k = 1.0 - y as f32 / y1 as f32;
                let cx = (x + p.s(lean * k + sway * k * k)) as i32;
                let j = (y1 - y + (hash(i, 5, seed) * 17.0) as i32) % (15 + wide * 2);
                if j == 0 {
                    p.f.rect(cx - w / 2 - 1, y, w + 2, 1, ink);
                } else if j == 1 {
                    p.f.rect(cx - w / 2, y, w, 1, light);
                } else {
                    p.f.rect(cx - w / 2, y, w, 1, green);
                    p.f.rect(cx - w / 2, y, 1, 1, light);
                    p.f.rect(cx - w / 2 + w - 1, y, 1, 1, dark);
                }
                if j == 2 && hash(i, y, seed + 1) < 0.55 && y < y1 - 20 {
                    let dir = if hash(i, y, seed + 2) < 0.5 { -1.0 } else { 1.0 };
                    for q in 0..9 {
                        let r = q as f32 / 9.0;
                        let (a, b) = (cx as f32 + dir * (2.0 + r * 11.0 * p.u), y as f32 - r * 5.0 * p.u + r * r * 7.0 * p.u + (t * 1.1 + i as f32).sin() * r);
                        p.f.dot(a as i32, b as i32, ink);
                        if q > 2 && q % 2 == 0 {
                            p.f.rect(a as i32, b as i32 + 1, 1, 3, green);
                            p.f.rect(a as i32 + dir as i32, b as i32 + 2, 1, 2, green);
                        }
                    }
                }
            }
        }
    }
    p.verge(floor, 0.30, plane::NEAR, 21, true);
    for (_, x) in p.stand(170.0, 0.30, 12.0) {
        let (x, y, gold) = (x + p.s(66.0), p.s(floor) + 1.0, p.c.gold);
        p.figure(LANTERN, x, y, NEAR_THING, false, &[(b'g', if p.v.night { gold } else { p.c.paper })]);
        if p.v.night {
            p.glow(x, y - 6.0, 16.0, gold, 1.0);
        }
    }
    fall(p, 16, Pool::Blade, 9.0, -5.0, &[green, ink], 143);
    fireflies(p, 14, 40.0);
}

pub fn snow(p: &mut Press) {
    p.sheet(60.0);
    p.stars(60, 40.0, 54);
    aurora(p);
    let sun = p.one(152.0);
    p.disc(sun, 19.0, 9.0, p.foot);
    let (green, blue, ink) = (p.c.green, p.c.blue, p.c.ink);
    let land = |seed, foot, plane_, pace, tone, shade| Land { seed, foot, level: foot - 4.0, plane: plane_, pace, pool: Pool::Rock, tone, tint: blue, tinted: 0.45, lead: 12, shade, sun, edge: true };
    let a = |x: f32| 56.0 - 46.0 * peaks(x, 74.0, 29);
    p.land(&land(29, 64.0, plane::FAR, 0.06, 0.34, 1.0), a);
    let b = |x: f32| 60.0 - 34.0 * peaks(x + 31.0, 52.0, 17);
    p.land(&land(17, 66.0, plane::MID, 0.14, 0.44, 1.25), b);
    let near = |x: f32| 64.0 - 5.0 * downs(x, 44.0, 14);
    p.land(&Land { pool: Pool::Snow, tone: 0.30, shade: 0.2, tinted: 0.3, pace: 0.30, ..land(14, 72.0, plane::NEAR, 0.30, 0.3, 0.2) }, near);
    for (i, x) in p.stand(9.0, 0.30, 8.0) {
        if hash(i, 1, 151) < 0.74 {
            let x = x + p.s(6.0 * hash(i, 2, 151));
            let y = near((x + p.gone(0.30) as f32) / p.u) * p.u + 1.0;
            p.fir(x, y, 9.0 + 10.0 * hash(i, 3, 151), green, plane::NEAR, true);
        }
    }
    let (gold, red) = (if p.v.night { p.c.gold } else { p.c.paper }, p.c.red);
    for (_, x) in p.stand(190.0, 0.30, 20.0) {
        let (c, m) = (x + p.s(52.0), x + p.s(140.0));
        let at = |x: f32, p: &Press| near((x + p.gone(0.30) as f32) / p.u) * p.u + 2.0;
        let (yc, ym) = (at(c, p), at(m, p));
        p.figure(CABIN, c, yc, NEAR_THING, false, &[(b'g', gold)]);
        smoke(p, c / p.u - 4.0, yc / p.u - 11.0, 26.0, 4.0, 10.0, 10, ink);
        p.figure(SNOWMAN, m, ym, NEAR_THING, false, &[(b'r', red)]);
        if p.v.night {
            p.glow(c, yc - 3.0, 13.0, gold, 1.0);
        }
    }
    drifts(p, 70.0);
    fall(p, 46, Pool::Snow, 10.0, -4.0, &[ink, blue, p.far(ink, 0.4)], 153);
}

/// Lying snow: almost nothing, a few words where the wind has drawn a line.
fn drifts(p: &mut Press, top: f32) {
    let t = p.v.t;
    p.ground(top, 0.62, |p, c| {
        let ridge = (c.wx * 0.05 + c.k * 9.0 + 2.2 * noise2(c.wx * 0.02, c.k * 2.0, 155)).sin();
        let glint = c.h > 0.985 && ((t * 2.0 + c.i as f32).sin() > 0.3);
        if glint {
            return Some(Stand { pool: Pool::Star, rank: 0.9, ink: p.c.blue, lift: 0 });
        }
        (ridge > 0.52 && c.word < 0.78).then_some(Stand { pool: if ridge > 0.82 { Pool::Flat } else { Pool::Swell }, rank: c.h, ink: p.far(if ridge > 0.82 { p.c.ink } else { p.c.blue }, 0.30 * (1.0 - c.k) + 0.1), lift: (ridge * 2.0) as i32 })
    });
}

/// Curtains of light: columns of letters that fall through a screen of dots.
fn aurora(p: &mut Press) {
    if !p.v.night {
        return;
    }
    let (w, u, t) = (p.f.w, p.u, p.v.t);
    for (k, base, tall, a, c) in [(0, 30.0, 30.0, p.c.green, p.c.blue), (1, 20.0, 22.0, p.c.blue, p.c.green)] {
        let foot = move |q: f32| base + 7.0 * (q * 0.031 + t * 0.05).sin() + 4.0 * (q * 0.083 - t * 0.08).sin();
        p.f.plane = plane::SKY;
        for x in 0..w {
            let q = x as f32 / u + k as f32 * 90.0;
            let here = smooth(noise(q * 0.022 + t * 0.02, 73 + k) * 1.9 + 0.05) * (0.5 + 0.5 * noise(q * 0.42 + t * 0.35, 71 + k));
            for y in 0..p.s(60.0) as i32 {
                let up = foot(q) - y as f32 / u;
                if (0.0..tall).contains(&up) && bayer(x, y) < (1.0 - up / tall).powf(1.3) * here {
                    let o = mix(p.f.at(x, y), mix(a, c, (up / tall * 1.6).min(1.0)), 0.62);
                    p.f.dot(x, y, o);
                }
            }
        }
        for i in 0..p.many(44) {
            let q = i as f32 * 4.6;
            let s = (t * (0.10 + 0.12 * hash(i, k, 217)) + hash(i, k, 218)).fract();
            if noise((q + k as f32 * 90.0) * 0.022 + t * 0.02, 73 + k) > 0.45 {
                let y = foot(q + k as f32 * 90.0) - tall * (1.0 - s);
                for j in 0..4 {
                    p.letter(q * u, (y - j as f32 * 2.1) * u, Pool::Pinyin, hash(i, j + (t * 1.2) as i32, 219), mix(a, p.high.ink, 0.35 * (1.0 - j as f32 / 4.0)), plane::SKY, j == 0);
                }
            }
        }
    }
}

pub fn moon(p: &mut Press) {
    let line = 42.0;
    p.sheet(line);
    p.stars(80, line - 4.0, 14);
    // the great moon is gold
    p.high.disc = p.high.gold;
    p.disc(p.one(110.0), line - 3.0, 31.0, line);
    p.clouds(31, 3, 14.0, 34.0);
    p.birds(5, 11.0, 9);
    let (ink, gold) = (p.high.ink, p.c.gold);
    p.verge(line, 0.30, plane::NEAR, 62, false);
    let (g, w) = (p.gone(0.30), p.f.w);
    for x in (0..w).step_by(2) {
        // plume grass along the edge of the world, black against the moon
        let q = x + g;
        let clear = (62.0..94.0).contains(&(q as f32 / p.u).rem_euclid(130.0));
        if hash(q / 2, 1, 161) < 0.62 && !clear {
            let tall = p.s(4.0 + 9.0 * hash(q / 2, 2, 161) * noise(q as f32 * 0.05, 162) * 1.6) as i32;
            let gust = noise(q as f32 * 0.02 - p.v.t * 0.5, 163);
            p.f.plane = NEAR_THING;
            for j in 0..tall {
                let k = j as f32 / tall as f32;
                let off = (gust * k * k * tall as f32 * 0.7) as i32;
                p.f.rect(x + off, p.s(line) as i32 - j, if k > 0.6 { 2 } else { 1 }, 1, ink);
            }
        }
    }
    for (i, x) in p.stand(130.0, 0.30, 10.0) {
        let up = ((p.v.t * 1.1 + i as f32 * 2.0).sin() * 3.0).max(0.0);
        let y = p.s(line) - up;
        p.figure(RABBIT, x + p.s(70.0), y, NEAR_THING, i % 2 == 0, &[]);
        let y = p.s(line);
        p.figure(RABBIT, x + p.s(84.0), y, NEAR_THING, true, &[]);
    }
    meadow(p, line + 1.0, p.c.ink, gold, 0.60);
    // under the moon the grass shines
    let (t, u, top) = (p.v.t, p.u, p.s(line) as i32 + 2);
    let (under, foot) = (p.one(110.0), p.foot);
    p.f.plane = plane::GROUND;
    p.f.each(0, top, w, p.f.floor, |x, y| {
        let d = (y - top) as f32 / u;
        let off = ((x as f32 / u - under) / (20.0 + d * 0.5)).abs();
        let gust = noise2((x + g) as f32 / u * 0.03 - t * 0.4, d * 0.05, 164);
        (x & 1 == 0 && y & 1 == 0 && hash(x, y, 165) < (0.42 * (1.0 - off) + 0.35 * (gust - 0.4)) * (1.0 - d / foot)).then_some(gold)
    });
    reeds(p, 7, gold);
}

/// The mountain that stands alone: 0 at its foot, 1 at its top.
fn cone(q: f32) -> f32 {
    let q = q.abs();
    if q < 0.08 { 1.0 - q * 0.2 } else { (0.984 * (1.0 - (q - 0.08) / 1.0).max(0.0)).powf(1.55) }
}

pub fn fuji(p: &mut Press) {
    p.sheet(60.0);
    p.stars(50, 34.0, 8);
    let sun = p.one(42.0);
    p.disc(sun, 20.0, 9.0, p.foot);
    p.clouds(15, 3, 11.0, 30.0);
    let (blue, pink, ink) = (p.c.blue, p.c.pink, p.c.ink);
    let cx = 116.0;
    let top = move |x: f32| 58.0 - 53.0 * cone((x - cx) / 104.0);
    p.land(&Land { seed: 67, foot: 64.0, level: 60.0, plane: plane::FAR, pace: 0.0, pool: Pool::Rock, tone: 0.42, tint: blue, tinted: 0.8, lead: 12, shade: 1.5, sun, edge: true }, top);
    // the snow on it ends in points; under it the flank is screened, darker away from the sun
    let (u, w) = (p.u, p.f.w);
    p.f.plane = plane::FAR + plane::THING;
    for x in 0..w {
        let a = x as f32 / u - cx;
        let t = top(x as f32 / u);
        let edge = 22.0 + 11.0 * (noise(a / (t + 12.0) * 15.0 + 40.0, 6) - 0.3);
        for y in (t * u) as i32 + 1..p.s(58.0) as i32 {
            let d = y as f32 / u;
            if d < edge {
                continue;
            }
            let gully = noise(a / (d + 8.0) * 24.0 + 40.0, 3);
            let k = if a > 0.0 { 0.52 } else { 0.16 } + (gully - 0.5) * 0.7 - (d - edge) * 0.010;
            if bayer(x, y) < k {
                p.f.dot(x, y, if d < edge + 1.5 { ink } else { blue });
            }
        }
    }
    p.mist(48.0, 62.0, 0.9);
    let mid = hills(p, plane::MID, 63, 62.0, 6.0, 40.0, 68.0, sun, 0.66, Pool::Hira, blue);
    let deep = mix(pink, p.c.red, 0.45);
    grove(p, plane::MID, 0.14, 9.0, 0.60, 3.6, 171, &[pink], Some(deep), mid);
    for (_, x) in p.stand(260.0, 0.14, 24.0) {
        let x = x + p.s(28.0);
        p.figure(PAGODA, x, p.s(58.0), plane::MID + plane::THING, false, &[]);
    }
    let shore = 72.0;
    page_of_path(p, 66.0, shore);
    grove(p, plane::NEAR, 0.30, 26.0, 0.74, 7.4, 173, &[pink], Some(deep), move |_| 66.0);
    p.verge(66.0, 0.30, plane::NEAR, 64, false);
    p.sea(shore, p.foot, None);
    // the mountain lies in the lake, broken by every wave
    p.f.plane = plane::GROUND;
    let y0 = p.s(shore) as i32;
    let night = p.v.night;
    // how dark it lies there: not at all beside it, nor where its snow is
    let dark = |x: f32, d: f32, h: f32| {
        let (q, up) = (x / u + h * (1.0 + d * 0.10), 58.0 - d * 0.86);
        if up > top(q) && up >= 24.0 { (if q > cx { 0.40 } else { 0.20 }) * (1.0 - d / 92.0) + h * 0.16 } else { 0.0 }
    };
    for y in (y0..p.f.floor).step_by(if night { 3 } else { 1 }) {
        let d = (y - y0) as f32 / u;
        let mut x = 0;
        while x < w {
            // by night a few long strokes: a screen of light dots would lie behind the letters like a mesh
            let len = if night { 4 + (hash(x, y, 178) * 12.0) as i32 } else { 1 };
            let k = dark((x + len / 2) as f32, d, p.swell((x + len / 2) as f32 / u, d));
            if k > 0.0 && if night { hash(x, y, 179) < k * 1.7 } else { bayer(x, y) < k } {
                p.f.rect(x, y, len, 1, blue);
            }
            x += len + i32::from(night) * 3;
        }
    }
    let red = p.c.disc;
    p.f.plane = plane::GROUND + plane::THING;
    for j in 0..p.s(30.0) as i32 {
        let d = 34.0 + j as f32 / u;
        let half = 9.5 * (1.0 - ((d - 49.0) / 15.5).powi(2)).max(0.0).sqrt();
        let mut i = p.s(sun - half) as i32;
        while i < p.s(sun + half) as i32 {
            let len = 2 + (hash(i, j, 175) * 5.0) as i32;
            if p.swell(i as f32 / u, d) * 0.7 + (hash(i, j, 176) - 0.5) > -0.12 {
                p.f.rect(i, y0 + p.s(d) as i32, len, 1, red);
            }
            i += len + 1;
        }
    }
    p.shade(shore, 14.0);
    fall(p, 26, Pool::Leaf, 8.0, -6.0, &[pink, deep], 177);
}

pub fn harbour(p: &mut Press) {
    // the town lies far across the water, above the letters
    let shore = 21.0;
    p.sheet(shore);
    p.stars(18, 14.0, 5);
    let sun = p.one(30.0);
    p.disc(sun, 13.0, 10.0, shore);
    p.birds(3, 5.0, 12);
    let (red, night) = (p.c.red, p.v.night);
    let (gold, land_gold) = (p.high.gold, p.c.gold);
    let peak = |x: f32| shore - 15.0 * downs(x, 88.0, 79);
    p.land(&Land { seed: 79, foot: shore + 1.0, level: shore, plane: plane::FAR, pace: 0.05, pool: Pool::Pinyin, tone: 0.44, tint: p.high.blue, tinted: 0.15, lead: 12, shade: 0.9, sun, edge: true }, peak);
    for (i, x) in p.stand(9.0, 0.09, 12.0) {
        tower(p, x, shore, 7.0 + 4.0 * hash(i, 5, 9), 4.0 + 13.0 * hash(i, 4, 9), i * 13, plane::FAR + plane::THING - 1, gold);
    }
    for (i, x) in p.stand(16.0, 0.14, 20.0) {
        let h = 4.0 + 19.0 * hash(i, 4, 19) * hash(i, 6, 19);
        tower(p, x, shore, 10.0 + 6.0 * hash(i, 5, 19), h, i * 17 + 5, plane::NEAR, gold);
        if night && hash(i, 7, 19) < 0.42 {
            let (sx, sy) = (x + p.s(2.0), p.s(shore - h) - p.s(2.0));
            p.f.plane = NEAR_THING;
            p.f.rect(sx as i32, sy as i32, p.s(6.0) as i32, 2, gold);
            p.glow(sx + p.s(3.0), sy + 1.0, 8.0, gold, 0.8);
        }
    }
    wheel(p, 150.0, 11.0, 9.0, shore);
    p.f.plane = NEAR_THING;
    let ink = p.high.ink;
    p.f.rect(0, p.s(shore) as i32 - 1, p.f.w, 1, ink);
    p.sea(shore, p.foot, None);
    if night {
        // what shines on the shore runs down the water under it
        p.mirror(shore, 96.0, 0.2, 1.3, |seen| (seen & 0xff_ffff == gold).then_some(land_gold));
    }
    p.shade(shore, 34.0);
    for (_, x) in p.stand(260.0, 0.34, 30.0) {
        let rock = ((p.v.t * 0.9).sin() * 1.2).round();
        p.figure(JUNK, x + p.s(92.0), p.s(shore + 46.0) + rock, plane::GROUND + plane::THING, false, &[(b'r', red)]);
    }
    for (k, down) in [(0.10, 27.0), (0.62, 70.0)] {
        let x = p.wide + 13.0 - (p.v.t * (0.6 + k) + p.v.walk * (0.16 + 0.2 * k) + p.wide * (k + 0.2)).rem_euclid(p.wide + 39.0);
        let rock = ((p.v.t * 1.1 + k * 9.0).sin() * 1.2).round();
        p.figure(SAIL, p.s(x), p.s(shore + down) + rock, plane::GROUND + plane::THING, false, &[]);
    }
    let x = (p.v.t * 1.6 - p.v.walk * 0.2 + 30.0).rem_euclid(p.wide + 49.0) - 24.0;
    p.figure(&["......#........", ".....###.......", "..###########..", "..#o#o#o#o#o#..", "###############", "#o#o#o#o#o#o#o#", "###############", "###############", "..############."], p.s(x), p.s(shore + 90.0) + ((p.v.t * 1.2).sin() * 1.1).round(), plane::GROUND + plane::THING, false, &[]);
}

fn wheel(p: &mut Press, x: f32, y: f32, r: f32, foot: f32) {
    for (_, at) in p.stand(340.0, 0.17, 30.0) {
        let (cx, cy, rr, ink) = (at + p.s(x), p.s(y), p.s(r), p.far(p.at(foot).ink, 0.15));
        p.f.plane = NEAR_THING;
        for q in [-1.0, 1.0] {
            p.f.line(cx, cy, cx + q * rr * 0.5, p.s(foot), 1, ink);
        }
        for i in 0..72 {
            let a = i as f32 / 72.0 * std::f32::consts::TAU;
            p.f.dot((cx + a.cos() * rr) as i32, (cy + a.sin() * rr) as i32, ink);
        }
        for i in 0..12 {
            let a = p.v.t * 0.06 + i as f32 / 12.0 * std::f32::consts::TAU;
            let c = [p.at(foot).red, p.at(foot).gold, p.at(foot).blue][i % 3];
            if i % 2 == 0 {
                p.f.line(cx, cy, cx + a.cos() * rr, cy + a.sin() * rr, 1, ink);
            }
            p.f.rect((cx + a.cos() * rr) as i32 - 1, (cy + a.sin() * rr) as i32, 2, 2, c);
        }
    }
}

pub fn volcano(p: &mut Press) {
    p.sheet(62.0);
    p.stars(30, 30.0, 64);
    let (ink, red, hot, blue) = (p.c.ink, p.c.red, p.c.orange, p.c.blue);
    let warm = mix(red, hot, 0.5);
    let (cx, t) = (p.one(104.0), p.v.t);
    p.glow(p.s(cx), p.s(10.0), 34.0, hot, if p.v.night { 0.9 } else { 0.35 });
    smoke(p, cx, 13.0, 11.0, 12.0, 104.0, 90, p.high.ink);
    let top = move |x: f32| { let a = (x - cx).abs(); (if a < 7.0 { 14.0 + (7.0 - a) * 0.25 } else { 14.0 + 48.0 * (1.0 - (1.0 - ((a - 7.0) / 84.0).min(1.0)).powf(1.5)) }) + noise(x * 0.4, 95) * 1.2 };
    p.land(&Land { seed: 95, foot: 64.0, level: 62.0, plane: plane::FAR, pace: 0.0, pool: Pool::Rock, tone: 0.55, tint: blue, tinted: 0.12, lead: 12, shade: 1.5, sun: p.one(30.0), edge: true }, top);
    // three streams, each finding its own way down; what is hottest runs fastest
    let u = p.u;
    p.f.plane = plane::FAR + plane::THING;
    for (k, lane) in [-0.40_f32, 0.06, 0.52].into_iter().enumerate() {
        for y in p.s(14.0) as i32..p.s(64.0) as i32 {
            let d = y as f32 / u;
            let half = 7.0 + 84.0 * (1.0 - (1.0 - ((d - 14.0) / 48.0).clamp(0.0, 1.0)).powf(0.667));
            let way = cx + lane * half + (noise(d * 0.16 + k as f32 * 9.0, 12) - 0.5) * 7.0;
            let wide = ((1.0 + (d - 14.0) * 0.035) * u).round() as i32;
            for i in 0..=wide {
                let flow = noise2(k as f32 * 7.0 + i as f32 * 0.6, d * 0.5 - t * 1.4, 13);
                p.f.dot((way * u) as i32 + i, y, if flow > 0.62 { hot } else if flow > 0.34 { warm } else { red });
            }
        }
    }
    let near = hills(p, plane::NEAR, 93, 64.0, 5.0, 30.0, 72.0, 30.0, 0.80, Pool::Rock, blue);
    grove(p, plane::NEAR, 0.30, 34.0, 0.4, 5.0, 94, &[ink], Some(ink), near);
    // the plain has burst: words are the slabs, fire is in the joints
    p.ground(70.0, 0.14, |p, c| {
        let heat = noise2(c.wx * 0.012 + 3.0, c.k * 2.4, 16);
        (c.word < 0.44).then_some(Stand { pool: if c.h < 0.6 { Pool::Kata } else { Pool::Rock }, rank: c.h * 1.1, ink: p.far(if heat > 0.62 && c.h < 0.3 { p.c.red } else { p.c.ink }, 0.42 * (1.0 - c.k)), lift: 0 })
    });
    // the joints, in thin lines that glow and go out
    let (gone, night) = (p.v.walk, p.v.night);
    let at = move |x: f32, y: f32| ((x + gone * (0.30 + 0.70 * (y - 72.0) / 78.0)) / (12.0 + (y - 72.0) * 0.22), 7.0 * (1.0 + (y - 72.0) * 0.10).ln());
    let joint = move |x: f32, y: f32| { let (a, b) = at(x, y); noise2(a, b, 17) - noise2(a + 40.0, b + 9.0, 18) };
    p.trace(72.0, p.foot, plane::GROUND + plane::THING, joint, move |x, y| {
        let (a, b) = at(x, y);
        let heat = noise2(a * 0.35, b * 0.4, 19) + 0.06 * (t * 1.2 + a * 3.0).sin();
        let flow = noise2(a * 5.0 - t * 0.6, b * 5.0, 20);
        (heat > 0.40).then_some(if flow > 0.62 { hot } else if flow > 0.36 || night { warm } else { red })
    });
    for i in 0..34 {
        let (a, c) = (hash(i, 1, 98), hash(i, 2, 98));
        let k = (t * (0.08 + 0.10 * c) + a).fract();
        let x = cx + (c - 0.5) * 60.0 * k + (t + i as f32).sin() * 2.0;
        let y = 14.0 - 26.0 * (k * std::f32::consts::PI).sin() * (0.4 + 0.6 * a) + 60.0 * k * k;
        p.f.plane = plane::FRONT;
        p.f.rect(p.s(x) as i32, p.s(y) as i32, 1, 1, if k < 0.4 { hot } else { warm });
    }
    p.rock(40.0, 20.0, 99);
}

pub fn desert(p: &mut Press) {
    p.sheet(60.0);
    milky(p, p.one(40.0), 1.6);
    p.stars(80, 44.0, 74);
    let sun = p.one(150.0);
    p.disc(sun, 25.0, 17.0, p.foot);
    p.birds(2, 14.0, 13);
    let (orange, red, blue) = (p.c.orange, p.c.red, p.c.blue);
    // tables of rock
    let mesa = |x: f32| { let k = (x / 58.0).fract(); let i = (x / 58.0).floor() as i32; let h = 8.0 + 13.0 * hash(i, 1, 105); (if hash(i, 2, 105) < 0.7 && k > 0.2 && k < 0.72 { 58.0 - h * (1.0 - ((k - 0.46).abs() / 0.26).powi(6)) } else { 58.0 }) + noise(x * 0.5, 106) * 0.8 };
    p.land(&Land { seed: 105, foot: 62.0, level: 58.0, plane: plane::FAR, pace: 0.05, pool: Pool::Kata, tone: 0.5, tint: blue, tinted: 0.2, lead: 12, shade: 1.0, sun, edge: true }, mesa);
    let dune = |p: &mut Press, seed: i32, base: f32, rise: f32, wide: f32, plane_: u8, pace: f32, foot: f32| {
        let lean = 0.66;
        let top = move |x: f32| { let a = x / wide; let (i, f) = (a.floor() as i32, a - a.floor()); let k = if f < lean { smooth(f / lean) } else { 1.0 - smooth((f - lean) / (1.0 - lean)) }; base - rise * (0.55 + 0.45 * hash(i, 2, seed)) * k };
        p.land(&Land { seed, foot, level: base, plane: plane_, pace, pool: Pool::Dust, tone: 0.34, tint: orange, tinted: 0.5, lead: 13, shade: 0.0, sun, edge: true }, top);
        // the slip face lies in its own shade
        let (u, g, w) = (p.u, p.gone(pace), p.f.w);
        p.f.plane = plane_;
        for x in 0..w {
            let q = (x + g) as f32 / u;
            let a = q / wide;
            let (i, f) = (a.floor() as i32, a - a.floor());
            let t = top(q);
            for y in (t * u) as i32 + 1..p.s(foot) as i32 {
                let d = y as f32 / u - t;
                let crest = lean + d / rise * 0.34 * (1.0 + 0.5 * (d * 0.13 + i as f32).sin());
                if f > crest && f < 1.0 && bayer(x, y) < 0.66 - d * 0.012 {
                    p.f.dot(x, y, if p.v.night { p.c.pale } else { orange });
                }
            }
        }
        top
    };
    let _ = dune(p, 103, 62.0, 13.0, 78.0, plane::MID, 0.14, 66.0);
    let step = ((p.v.t * 1.6) as usize) & 1;
    for i in 0..5 {
        let x = p.wide + 13.0 - (p.v.t * 1.1 + p.v.walk * 0.16 + i as f32 * 19.0).rem_euclid(p.wide + 49.0);
        p.figure(CAMEL[(step + i) & 1], p.s(x), p.s(59.0 - 2.0 * (x * 0.05).sin()), plane::MID + plane::THING, true, &[(b'r', red)]);
    }
    let near = dune(p, 101, 74.0, 17.0, 128.0, plane::NEAR, 0.30, 86.0);
    for (i, x) in p.stand(96.0, 0.30, 12.0) {
        let x = x + p.s(30.0);
        let y = near((x + p.gone(0.30) as f32) / p.u) * p.u + 1.0;
        p.figure(CACTUS, x, y, NEAR_THING, i % 2 == 0, &[]);
    }
    // the wind goes on writing on the sand
    let t = p.v.t;
    p.ground(80.0, 0.40, |p, c| {
        let r = (c.k * 24.0 + 1.6 * (c.wx * 0.035 + c.k * 3.0).sin() - t * 0.22 + 1.2 * noise2(c.wx * 0.02, c.k * 3.0, 107)).sin();
        (r > 0.05 && c.word < 0.62 + 0.3 * r).then_some(Stand { pool: if r > 0.75 { Pool::Crest } else { Pool::Swell }, rank: c.h * 0.7, ink: p.far(if r > 0.75 { p.c.ink } else { p.c.orange }, 0.36 * (1.0 - c.k)), lift: (r * 3.0) as i32 })
    });
    p.rock(36.0, 18.0, 109);
}

/// A band of far stars.
fn milky(p: &mut Press, x0: f32, lean: f32) {
    if !p.v.night {
        return;
    }
    let u = p.u;
    p.f.plane = plane::SKY;
    let (ink, pale) = (p.c.ink, p.c.pale);
    p.f.each(0, 0, p.f.w, p.s(58.0) as i32, |x, y| {
        let (a, b) = (x as f32 / u, y as f32 / u);
        let d = (a - x0 - b * lean + (noise(b * 0.09, 6) - 0.5) * 18.0).abs() / 26.0;
        let k = (1.0 - d).max(0.0) * (0.25 + 0.75 * noise2(a * 0.10, b * 0.14, 7));
        (hash(x, y, 8) < k * 0.5).then(|| if hash(x, y, 9) < 0.35 { ink } else { pale })
    });
}

pub fn maple(p: &mut Press) {
    p.sheet(60.0);
    p.stars(24, 30.0, 24);
    let sun = p.one(168.0);
    p.disc(sun, 20.0, 9.0, p.foot);
    p.clouds(17, 2, 11.0, 26.0);
    let (red, orange, blue) = (p.c.red, p.c.orange, p.c.blue);
    let leaf = [orange, mix(orange, red, 0.55), orange, mix(orange, p.c.paper, 0.25)];
    let heart = red;
    let _ = hills(p, plane::FAR, 117, 50.0, 27.0, 76.0, 60.0, sun, 0.40, Pool::Kata, blue);
    let mid = hills(p, plane::MID, 115, 58.0, 19.0, 50.0, 66.0, sun, 0.44, Pool::Hira, orange);
    grove(p, plane::MID, 0.14, 7.0, 0.80, 3.8, 191, &leaf, Some(heart), mid);
    let near = hills(p, plane::NEAR, 111, 65.0, 6.0, 38.0, 72.0, sun, 0.62, Pool::Hira, orange);
    grove(p, plane::NEAR, 0.30, 16.0, 0.78, 7.6, 193, &leaf, Some(heart), near);
    for (i, x) in p.stand(210.0, 0.30, 20.0) {
        let foot = |x: f32, p: &Press| near((x + p.gone(0.30) as f32) / p.u) * p.u + 1.0;
        for (dx, flip) in [(34.0, false), (50.0, true)] {
            let a = x + p.s(dx);
            let y = foot(a, p);
            p.figure(DEER, a, y, NEAR_THING, flip ^ (i % 2 == 0), &[]);
        }
        let b = x + p.s(118.0);
        let y = foot(b, p);
        p.figure(TORII, b, y, NEAR_THING, false, &[(b'r', red)]);
    }
    let shore = 72.0;
    p.sea(shore, p.foot, None);
    // the woods lie in the water as they stand: broken into dashes of their own colours
    let warm = |c: Ink| (c & 0xff) > (c >> 16 & 0xff) + 60;
    p.mirror(shore, 70.0, 0.62, 0.44, |seen| (figure(seen) && warm(seen)).then_some(seen & 0xff_ffff));
    for i in 0..p.many(46) {
        let (a, d) = (hash(i, 1, 197), hash(i, 2, 197));
        let k = d * d;
        let span = p.wide + 13.0;
        let x = (a * span - p.v.walk * (0.10 + 0.9 * k) - p.v.t * (0.5 + k * 1.6)).rem_euclid(span) - 6.0;
        let y = shore + 5.0 + k * 74.0;
        let lift = p.swell(x, y - shore);
        p.f.plane = plane::GROUND + plane::THING;
        let c = leaf[i as usize % 4];
        p.f.sprite(if k > 0.3 { &[".l.", "lll", ".l."] } else { &["ll"] }, p.s(x) as i32, p.s(y - lift) as i32, &[(b'l', c)], 1, false);
    }
    fall(p, 24, Pool::Blade, 9.0, -6.0, &[red, orange], 199);
}

pub fn lunar(p: &mut Press) {
    p.sheet(0.1);
    if p.v.night {
        p.f.plane = plane::SKY;
        let (w, c) = (p.f.w, p.c.paper);
        p.f.rect(0, 0, w, p.s(64.0) as i32, c);
        milky(p, p.one(150.0), -1.4);
    }
    p.stars(90, 56.0, 84);
    earth(p, p.one(128.0), 27.0, 19.0);
    let (ink, blue, red) = (p.c.ink, p.c.blue, p.c.red);
    let far = |x: f32| 58.0 - 12.0 * peaks(x, 46.0, 85);
    p.land(&Land { seed: 85, foot: 62.0, level: 58.0, plane: plane::FAR, pace: 0.06, pool: Pool::Kata, tone: 0.30, tint: blue, tinted: 0.2, lead: 12, shade: 1.3, sun: 10.0, edge: true }, far);
    let near = hills(p, plane::NEAR, 81, 64.0, 5.0, 60.0, 70.0, 10.0, 0.30, Pool::Dust, blue);
    let t = p.v.t;
    // craters: a rim in ink, its shade in blue, a few words round it
    p.ground(68.0, 0.50, |p, c| (c.word < 0.30).then_some(Stand { pool: if c.h > 0.94 { Pool::Leaf } else { Pool::Dust }, rank: c.h, ink: p.far(p.c.ink, 0.35 * (1.0 - c.k)), lift: 0 }));
    for row in 0..7 {
        let k = (row as f32 / 7.0).powf(1.3);
        let y = 73.0 + 74.0 * k;
        let size = 5.0 + 17.0 * k;
        for (i, x) in p.stand(size * 3.1, 0.30 + 0.70 * k, size) {
            if hash(i, row, 201) < 0.62 {
                let r = size * (0.5 + 0.6 * hash(i, row, 202));
                let (cx, cy, rx, ry) = (x + p.s(size * hash(i, row, 203)), p.s(y + 4.0 * k * hash(i, row, 204)), p.s(r), p.s(r * 0.34));
                p.f.plane = plane::GROUND + plane::THING;
                let (paper, light) = (p.c.paper, p.far(ink, 0.15));
                let night = p.v.night;
                p.f.oval(cx, cy, rx, ry, |a, b, d| {
                    let (u, v) = ((a as f32 + 0.5 - cx) / rx, (b as f32 + 0.5 - cy) / ry);
                    if d > 0.86 { if v < 0.1 || (a & 1 == 0) { Some(light) } else { None } } else if u + v * 0.6 < 0.10 && a & 1 == 0 && b & 1 == 0 { Some(if night { ink } else { blue }) } else if u + v * 0.6 < -0.42 && bayer(a, b) < 0.5 { Some(blue) } else if night { None } else { Some(paper) }
                });
            }
        }
    }
    for (_, x) in p.stand(260.0, 0.30, 20.0) {
        let at = |x: f32, p: &Press| near((x + p.gone(0.30) as f32) / p.u) * p.u + 1.0;
        let (a, b, c) = (x + p.s(40.0), x + p.s(74.0), x + p.s(196.0) + (t * 0.4).sin() * 14.0);
        let (ya, yb, yc) = (at(a, p), at(b, p), at(c, p));
        p.figure(ROCKET, a, ya, NEAR_THING, false, &[(b'r', red)]);
        p.figure(&["#rrrrrrr", "#rrorrrr", "#rooorrr", "#rrrrrrr", "#.......", "#.......", "#.......", "#.......", "#......."], b, yb, NEAR_THING, false, &[(b'r', red)]);
        p.figure(ROVER, c, yc, NEAR_THING, false, &[]);
    }
    p.rock(38.0, 18.0, 89);
}

/// The Earth in its own colours, turning.
fn earth(p: &mut Press, x: f32, y: f32, r: f32) {
    let (cx, cy, rr, t) = (p.s(x), p.s(y), p.s(r), p.v.t);
    let (blue, green, gold, paper, dark) = (p.high.blue, p.high.green, p.high.gold, if p.v.night { p.high.ink } else { 0xff_ffff }, mix(p.high.blue, 0, 0.62));
    p.f.plane = plane::DISC;
    p.f.oval(cx, cy, rr, rr, |i, j, _| {
        let (a, b) = ((i as f32 + 0.5 - cx) / rr, (j as f32 + 0.5 - cy) / rr);
        let z = (1.0 - a * a - b * b).max(0.0).sqrt();
        let lon = a.atan2(z) * 1.5 + t * 0.03;
        let land = noise2(lon * 1.9 + 11.0, b * 2.6 + 7.0, 94) * 0.7 + noise2(lon * 5.0, b * 6.0, 95) * 0.3;
        let cloud = noise2(lon * 2.6 - t * 0.02, b * 7.0 + a, 96) * 0.65 + noise2(lon * 7.0, b * 12.0, 97) * 0.35;
        let l = -a * 0.75 - b * 0.45 + z * 0.55 + (bayer(i, j) - 0.5) * 0.35;
        Some(if l < -0.18 { dark } else if b.abs() > 0.88 || cloud > 0.61 { paper } else if land > 0.66 { gold } else if land > 0.54 { green } else { blue })
    });
}

pub fn sill(p: &mut Press) {
    let line = 86.0;
    p.sheet(line);
    let (ink, green, gold, blue, red, night) = (p.c.ink, p.c.green, p.c.gold, p.c.blue, p.c.red, p.v.night);
    p.disc(p.one(150.0), 22.0, 10.0, p.foot);
    p.clouds(73, 3, 12.0, 34.0);
    if night {
        for (i, x) in p.stand(13.0, 0.10, 18.0) {
            tower(p, x, line, 11.0 + 5.0 * hash(i, 5, 58), 26.0 + 34.0 * hash(i, 4, 58), i * 11 + 3, plane::MID, gold);
        }
    } else {
        let far = hills(p, plane::FAR, 95, 64.0, 13.0, 56.0, 72.0, p.one(150.0), 0.46, Pool::Hira, blue);
        grove(p, plane::FAR, 0.06, 8.0, 0.6, 3.4, 97, &[green], None, far);
        let near = hills(p, plane::NEAR, 98, 72.0, 3.0, 40.0, line + 1.0, p.one(150.0), 0.62, Pool::Grass, green);
        grove(p, plane::NEAR, 0.30, 34.0, 0.8, 9.0, 99, &[green], None, near);
    }
    // the window goes by quicker than the garden: its post, then the board the cats sit on
    let w = p.f.w;
    let (wood, frame) = (plane::GROUND + plane::THING, p.far(ink, 0.35));
    p.f.plane = wood;
    // a window is as wide as the picture: never more than one post in sight
    for (_, x) in p.stand(p.wide + 8.0, 0.52, 4.0) {
        let (x0, wd) = ((x + p.s(150.0)) as i32, p.s(3.0) as i32);
        p.f.rect(x0, 0, wd, p.s(line) as i32, p.c.paper);
        p.f.rect(x0, 0, 1, p.s(line) as i32, frame);
        p.f.rect(x0 + wd - 1, 0, 1, p.s(line) as i32, frame);
    }
    let bar = p.s(40.0) as i32;
    p.f.rect(0, bar, w, 3, p.c.paper);
    p.f.rect(0, bar, w, 1, frame);
    p.f.rect(0, bar + 2, w, 1, frame);
    if night {
        for i in 0..p.many(56) {
            let (a, c) = (hash(i, 1, 64), hash(i, 2, 64));
            let q = (p.v.t * (0.05 + 0.10 * c) + hash(i, 3, 64)).fract();
            let run = ((q - 0.6) / 0.4).max(0.0);
            let y = c * line + run * run * 60.0;
            if y < line - 3.0 {
                p.letter(a * w as f32, p.s(y), if run > 0.05 { Pool::Stem } else { Pool::Dust }, 0.8, blue, plane::GROUND, run > 0.05);
            }
        }
    }
    let t = p.v.t;
    p.ground(line, 0.20, |p, c| {
        // grain that runs along the boards; the sun lies on it in panes
        let board = (c.k * 64.0 / 22.0) as i32;
        let pane = !night && ((c.wx + c.k * 46.0 + 8.0).rem_euclid(48.0) < 33.0) && c.k < 0.72;
        let grain = noise2(c.wx * 0.03, c.k * 26.0, 65 + board);
        (c.word < 0.86 && grain > if pane { 0.66 } else { 0.36 }).then_some(Stand { pool: Pool::Flat, rank: c.h, ink: p.far(if pane { p.c.red } else { p.c.ink }, if pane { 0.30 } else { 0.35 }), lift: 0 })
    });
    p.f.plane = wood;
    // the boards are as wide as a row of keys: no line runs through a letter
    for k in 0..4 {
        let y = p.s(line + k as f32 * 22.0) as i32;
        p.f.rect(0, y, w, 1, ink);
        let g = p.gone(0.4 + 0.15 * k as f32);
        for x in 0..w {
            if (x + g + k * 71).rem_euclid((p.s(97.0) as i32).max(1)) == 0 && k > 0 {
                p.f.rect(x, y - p.s(22.0) as i32, 1, p.s(22.0) as i32, frame);
            }
        }
    }
    for (i, x) in p.stand(50.0, 0.52, 20.0) {
        let (x, y) = (x + p.s(24.0), p.s(line + 7.0));
        match (hash(i, 2, 66) * 4.0) as i32 {
            0 | 1 => {
                p.tree(x, y - 6.0, 6.5, i + 5, green, mix(green, ink, 0.4), plane::GROUND);
                p.figure(&["###########", ".#rrrrrrr#.", ".#rrrrrrr#.", "..#rrrrr#..", "..#rrrrr#..", "..#######.."], x, y, wood, false, &[(b'r', red)]);
            }
            2 => {
                p.figure(&["#########...", "#ooooooo###.", "#oo#o#oo#.#.", "#o#ooo#o#.#.", "#oo###oo###.", "#ooooooo#...", ".#######...."], x, y, wood, false, &[]);
                smoke(p, x / p.u - 1.0, y / p.u - 9.0, 15.0, 3.0, 2.0, 7, ink);
            }
            _ => {
                p.figure(&["....#....", "...ggg...", "...ggg...", "....g....", "....#....", "..#####..", "..#ooo#..", "..#ooo#..", "..#ooo#..", "..#ooo#..", "#########", ".#######."], x, y, wood, false, &[(b'g', if night { gold } else { p.c.paper })]);
                if night {
                    p.glow(x, y - 9.0 + (t * 7.0).sin() * 0.4, 20.0, gold, 1.0);
                }
            }
        }
    }
    curtain(p, red);
}

/// A curtain gathered at one side; its folds move with the draught.
fn curtain(p: &mut Press, trim: Ink) {
    let (u, t, h, ink, paper) = (p.u, p.v.t, p.s(118.0) as i32, p.c.ink, p.c.paper);
    let x0 = -((p.v.walk * 0.52).rem_euclid(330.0)) * u;
    p.f.plane = plane::FRONT;
    for y in 0..h {
        let q = y as f32 / h as f32;
        let wide = (27.0 - 12.0 * smooth(q * 2.4) * (1.0 - smooth((q - 0.45) * 2.6)) + 3.0 * (t * 0.6 + q * 2.0).sin() * q) * u;
        for a in 0..wide as i32 {
            let k = a as f32 / wide;
            let fold = (k * 19.0 + q * 1.6 + (t * 0.5).sin() * 0.3).sin();
            let edge = a == 0 || a == wide as i32 - 1;
            let c = if edge || fold < -0.93 { ink } else if y > h - 4 { trim } else if fold < -0.3 && (a + y) % 3 == 0 { p.c.air } else { paper };
            p.f.dot(x0 as i32 + a, y, c);
        }
    }
}

pub fn xmas(p: &mut Press) {
    p.sheet(60.0);
    p.stars(60, 40.0, 44);
    let sun = p.one(168.0);
    p.disc(sun, 19.0, 9.0, p.foot);
    p.clouds(47, 2, 12.0, 26.0);
    let (green, blue, ink, red, gold) = (p.c.green, p.c.blue, p.c.ink, p.c.red, p.c.gold);
    let lit = if p.v.night { gold } else { p.c.paper };
    let far = |x: f32| 56.0 - 30.0 * peaks(x, 70.0, 91);
    p.land(&Land { seed: 91, foot: 62.0, level: 56.0, plane: plane::FAR, pace: 0.06, pool: Pool::Rock, tone: 0.26, tint: blue, tinted: 0.5, lead: 12, shade: 1.1, sun, edge: true }, far);
    let near = |x: f32| 64.0 - 4.0 * downs(x, 50.0, 92);
    p.land(&Land { seed: 92, foot: 72.0, level: 64.0, plane: plane::NEAR, pace: 0.30, pool: Pool::Snow, tone: 0.24, tint: blue, tinted: 0.4, lead: 12, shade: 0.0, sun, edge: true }, near);
    let at = |x: f32, p: &Press| near((x + p.gone(0.30) as f32) / p.u) * p.u + 1.0;
    for (i, x) in p.stand(11.0, 0.30, 8.0) {
        if hash(i, 1, 205) < 0.5 {
            let y = at(x, p);
            p.fir(x, y, 9.0 + 9.0 * hash(i, 2, 205), green, plane::NEAR, true);
        }
    }
    for (i, x) in p.stand(34.0, 0.30, 24.0) {
        let x = x + p.s(8.0 * hash(i, 1, 54));
        let y = at(x, p) + 1.0;
        p.figure(CABIN, x, y, NEAR_THING, i % 2 == 0, &[(b'g', lit), (b'#', if hash(i, 3, 54) < 0.4 && !p.v.night { mix(red, ink, 0.2) } else { ink })]);
        smoke(p, x / p.u - 4.0, y / p.u - 11.0, 22.0, 3.0, 9.0, 6, ink);
        if p.v.night {
            p.glow(x, y - 3.0, 12.0, gold, 0.9);
        }
    }
    drifts(p, 70.0);
    for (_, x) in p.stand(230.0, 0.36, 30.0) {
        let (tx, ty) = (x + p.s(104.0), p.s(84.0));
        let blink = |k: f32| (p.v.t * 1.4 + k).sin() > -0.2;
        let (a, b) = (if blink(0.0) { red } else { ink }, if blink(2.0) { gold } else { ink });
        p.figure(TREE, tx, ty, plane::GROUND + plane::THING, false, &[(b'#', if p.v.night { green } else { mix(green, ink, 0.45) }), (b'r', a), (b'g', b)]);
        p.glow(tx, ty - 23.0, 10.0, gold, if p.v.night { 1.0 } else { 0.4 });
        let m = x + p.s(150.0);
        p.figure(SNOWMAN, m, p.s(96.0), plane::GROUND + plane::THING, false, &[(b'r', red)]);
    }
    fall(p, 60, Pool::Snow, 9.0, -3.0, &[ink, blue, p.far(ink, 0.4)], 207);
}

pub fn voyage(p: &mut Press) {
    p.sheet(48.0);
    p.stars(70, 44.0, 114);
    p.disc(p.one(142.0), 27.0, 14.0, 48.0);
    p.birds(3, 12.0, 14);
    let gold = p.c.gold;
    let x = p.one(62.0) + 12.0 * (p.v.t * 0.06).sin();
    let y = 27.0 + 2.0 * (p.v.t * 0.5).sin();
    // what the little plane has written behind it
    let mut k = 0;
    while (k as f32) * 2.0 < x - 9.0 {
        let q = x - 9.0 - k as f32 * 2.0;
        if hash(k, (p.v.t * 0.8) as i32, 209) < q / x + 0.15 {
            p.letter(p.s(q), p.s(y + 1.0 + (q * 0.08 + p.v.t).sin() * 0.6), Pool::Flat, hash(k, 2, 209), p.far(p.high.ink, 0.6 * (1.0 - q / x)), plane::CLOUD, false);
        }
        k += 1;
    }
    p.figure(PLANE, p.s(x), p.s(y + 4.0), plane::CLOUD + plane::THING, false, &[]);
    // a sea of cloud, row before row; through its gaps the lights of home
    for (r, (each, pace, down, wide, seed)) in [(17.0, 0.07, 50.0, 34.0, 1), (24.0, 0.14, 58.0, 48.0, 2), (36.0, 0.28, 72.0, 70.0, 3), (56.0, 0.52, 95.0, 100.0, 4), (84.0, 0.90, 126.0, 140.0, 5)].into_iter().enumerate() {
        let top = move |x: f32| {
            let mut best: f32 = down + 1.0;
            let a = x / each;
            for i in a.floor() as i32 - 2..=a.floor() as i32 + 2 {
                let at = (i as f32 + 0.5 + 0.5 * (hash(i, 1, seed) - 0.5)) * each;
                let half = wide * 0.33 * (0.7 + 0.6 * hash(i, 2, seed));
                let q = (x - at) / half;
                if q.abs() < 1.0 {
                    best = best.min(down - half * 0.42 * (1.0 - q * q).sqrt());
                }
            }
            best
        };
        let plane_ = [plane::FAR, plane::MID, plane::NEAR, plane::GROUND, plane::FRONT][r];
        let foot = [62.0, 76.0, 100.0, 130.0, p.foot + 1.0][r];
        p.land(&Land { seed: 300 + seed, foot, level: down + 6.0, plane: plane_, pace, pool: Pool::Hira, tone: 0.34 + 0.05 * r as f32, tint: p.c.blue, tinted: 0.35, lead: 13, shade: 0.55, sun: p.one(142.0), edge: r > 0 }, top);
    }
    if p.v.night {
        for (i, x) in p.stand(9.0, 0.40, 4.0) {
            if hash(i, 1, 211) < 0.4 {
                p.f.plane = plane::FRONT;
                p.f.rect(x as i32, p.s(88.0 + 34.0 * hash(i, 2, 211)) as i32, 1, 1, gold);
            }
        }
    }
}
