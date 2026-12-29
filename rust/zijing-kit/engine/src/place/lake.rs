//! 湖: a clear lake, seen from its shore and into it. The waves throw a net of light that goes over everything under them.

use super::land::fireflies;
use crate::dots::{bayer, hash, lerp, noise2, plane, smooth, Ink};
use crate::press::{downs, Land, Press, Stand};
use crate::set::Pool;

/// The far shore, and the boards of the jetty, a little under the first row of letters.
const FAR: f32 = 21.0;
const DECK: f32 = 69.0;
const JETTY: f32 = 236.0;

/// A white heron: it stands, lifts a foot, sets it down, looks into the water, strikes.
const HERON: [&[&str]; 4] = [
    &["....###......", "...#ww###bbb.", "...#w#.......", "...#w#.......", "....#w#......", "....#w#......", "...##w#......", "..#www##.....", ".#wwwww#.....", "#wwwwww#.....", "#wwwww#......", "##www#.......", "..#.#........", "..#.#........", "..#.#........", "..#.#........", "..##.#......."],
    &["....###......", "...#ww###bbb.", "...#w#.......", "...#w#.......", "....#w#......", "....#w#......", "...##w#......", "..#www##.....", ".#wwwww#.....", "#wwwwww#.....", "#wwwww#......", "##www#.......", "..#..#.......", "..#...#......", "..#..#.......", "..#..........", "..##........."],
    &[".............", "......###....", ".....#ww##...", ".....#w#.bb..", ".....#w#...b.", "....#w#......", "...##w#......", "..#www##.....", ".#wwwww#.....", "#wwwwww#.....", "#wwwww#......", "##www#.......", "..#.#........", "..#.#........", "..#.#........", "..#.#........", "..##.#......."],
    &[".............", ".............", ".............", ".............", ".............", "...######....", "..#wwwww##...", ".#wwwwwwww#..", "#wwwwww#.#w#.", "#wwwww#...#w#", "##www#....#w#", "..#.#......#b", "..#.#.......b", "..#.#.......b", "..#.#........", "..#.#........", "..##.#......."],
];

pub fn print(p: &mut Press) {
    p.sheet(FAR);
    p.stars(26, FAR - 4.0, 231);
    let sun = p.one(136.0);
    p.disc(sun, 9.0, 7.0, FAR);
    p.clouds(235, 2, 8.0, 14.0);
    p.birds(2, 6.0, 237);
    let (blue, ink, green) = (p.high.blue, p.high.ink, p.high.green);
    let hill = |x: f32| FAR - 13.0 * downs(x, 96.0, 233);
    p.land(&Land { seed: 233, foot: FAR + 1.0, level: FAR, plane: plane::FAR, pace: 0.05, pool: Pool::Pinyin, tone: 0.34, tint: blue, tinted: 0.4, lead: 12, shade: 1.1, sun, edge: true }, hill);
    for (i, x) in p.stand(4.0, 0.12, 6.0) {
        // woods along the far shore, thick here and open there
        if hash(i, 1, 239) < 0.25 + 0.75 * smooth((noise2(i as f32 * 0.09, 0.0, 240) - 0.35) * 4.0) {
            let y = p.s(FAR) + 1.0;
            p.fir(x + p.s(3.0 * hash(i, 2, 239)), y, 5.0 + 7.0 * hash(i, 3, 239), green, plane::MID, false);
        }
    }
    let w = p.f.w;
    p.f.plane = plane::NEAR + plane::THING;
    p.f.rect(0, p.s(FAR) as i32, w, 1, ink);
    water(p);
    p.shade(FAR, 17.0);
    p.glitter(FAR, 62.0, sun, 8.0);
    net(p);
    (0..3).for_each(|i| koi(p, i));
    jetty(p);
    fireflies(p, 20, 58.0);
}

/// Far out the sky lies on the water in rows of waves; towards us one sees through them, down to weeds and pebbles.
fn water(p: &mut Press) {
    let (night, w, y0, air, t) = (p.v.night, p.f.w, p.s(FAR) as i32 + 1, p.c.air, p.v.t);
    let deep = p.s(p.foot - FAR);
    p.f.plane = plane::GROUND;
    // deepest in the middle; the net will be what is left white in it
    p.f.each(0, y0, w, p.f.floor, |x, y| {
        let k = (y - y0) as f32 / deep;
        let tone = if night { 0.34 - 0.20 * k } else { 0.19 * smooth((k - 0.10) * 2.6) * (1.0 - 0.7 * smooth((k - 0.60) * 2.4)) };
        (bayer(x, y) < tone).then_some(air)
    });
    let (black, blue, green) = (p.c.ink, p.c.blue, p.c.green);
    p.page(FAR, p.foot, crate::set::EM + 1, (0.10, 1.0), plane::GROUND, |p, c| {
        let clear = smooth((c.k - 0.22) * 2.6);
        if c.h > clear {
            let h = p.swell(c.wx, (c.y / p.u - FAR).max(0.0)) + (c.h - 0.5) * 0.16;
            let (pool, ink) = if h > 0.34 { (Pool::Crest, black) } else if h > -0.05 { (Pool::Swell, blue) } else { (Pool::Trough, blue) };
            return (c.word < if h > 0.34 { 0.9 } else { 0.62 }).then_some(Stand { pool, rank: c.h * 0.8, ink: p.far(ink, 0.45 * (1.0 - c.k)), lift: (h * 3.0) as i32 });
        }
        // what grows and lies on the bed
        let bed = noise2(c.wx * 0.045, c.k * 6.0, 243);
        if bed > 0.62 {
            let sway = (t * 0.9 + c.wx * 0.08 + c.k * 5.0).sin();
            return (c.word < 0.62).then_some(Stand { pool: Pool::Blade, rank: 0.5 + 0.5 * sway, ink: p.far(green, 0.10), lift: 0 });
        }
        (c.word < 0.16 + 0.22 * (1.0 - bed)).then_some(Stand { pool: if c.h < clear * 0.5 { Pool::Leaf } else { Pool::Dust }, rank: c.h * 0.9, ink: p.far(black, 0.35), lift: 0 })
    });
}

/// The light that waves throw on the bed, near the shore: a net of short arcs, broken, none as long as a key is wide. They swell and
/// go out one after the other.
fn net(p: &mut Press) {
    let (t, u, night) = (p.v.t, p.u, p.v.night);
    let (line, paper) = (p.c.pale, p.c.paper);
    let mut y = 88.0;
    let mut row = 0;
    while y < p.foot + 4.0 {
        let near = 1.0 + (y - 88.0) / 160.0;
        let (wide, high) = (17.0 * near, 6.5 * near);
        let gone = p.v.walk * (0.42 + 0.30 * (y - 88.0) / 62.0) + t * 0.7;
        for i in (gone / wide) as i32 - 1..=((gone + p.wide) / wide) as i32 + 1 {
            // like scales: every row hangs between the arcs of the one above it
            let (h, k) = (hash(i, row, 243), hash(i, row, 244));
            let glow = (t * (0.5 + 0.4 * h) + k * 6.3).sin() * 0.5 + 0.5;
            if glow < 0.30 {
                continue;
            }
            let mid = (i as f32 + if row & 1 == 0 { 0.0 } else { 0.5 }) * wide - gone + 3.0 * (h - 0.5) + (t * 0.6 + k * 9.0).sin();
            let (half, sag) = (wide * (0.16 + 0.24 * glow), high * (0.45 + 0.4 * k) * if hash(i, row, 246) < 0.42 { -1.0 } else { 1.0 });
            let at = |q: f32| (mid + q * half, y + 2.5 * (k - 0.5) - sag * q * q);
            for n in 0..6 {
                let (a, b) = (at(n as f32 / 3.0 - 1.0), at((n + 1) as f32 / 3.0 - 1.0));
                if !night {
                    // it takes the tone away where it falls, and so shines
                    p.f.plane = plane::GROUND;
                    p.f.line(a.0 * u, a.1 * u, b.0 * u, b.1 * u, 2, paper);
                }
                p.hair(a, b, plane::GROUND, line);
            }
        }
        y += high;
        row += 1;
    }
}

/// Koi, seen from above: a blunt head, fins that paddle, a body that bends in its stroke, a fan for a tail; pale, with red on them. They
/// keep between the rows of letters.
fn koi(p: &mut Press, i: i32) {
    let (a, b) = (hash(i, 1, 247), hash(i, 2, 247));
    let (u, t, night) = (p.u, p.v.t, p.v.night);
    let y = 86.0 + 21.5 * i as f32 + (t * 0.3 + i as f32 * 2.0).sin() * 0.8;
    let span = p.wide + 60.0;
    // it glides, and now and then beats its tail and shoots ahead
    let phase = t * (0.4 + 0.2 * b) + i as f32 * 1.9;
    let beat = phase.sin().max(0.0).powi(3);
    let way = t * 2.4 - 5.0 * phase.cos() + a * 40.0 + span * i as f32 * 0.37;
    let (x, head) = if i == 1 { (span - (way + p.v.walk * 0.6).rem_euclid(span), -1.0) } else { ((way - p.v.walk * 0.4).rem_euclid(span), 1.0) };
    let (cx, cy, long) = (p.s(x - 30.0), p.s(y), 19.0 * u);
    let (skin, edge, red, shade) = (if night { p.c.ink } else { p.c.paper }, if night { p.c.pale } else { p.c.ink }, p.c.red, p.c.pale);
    // the line of its back, from the nose (0) to the root of the tail (1) and on
    let back = |q: f32| cy + (t * (2.0 + 4.0 * beat) - q * 3.6 + i as f32).sin() * (0.25 + 1.7 * q * q) * (0.7 + 0.6 * beat) * u;
    let half = |q: f32| if q < 0.22 { 2.6 * (q / 0.22).powf(0.5) } else { 2.6 - 2.0 * ((q - 0.22) / 0.78).powf(1.3) } * u;
    let at = |q: f32| cx + head * long * (0.5 - q * 0.80);
    p.f.plane = plane::GROUND + plane::THING;
    for j in 0..(long * 0.8) as i32 {
        let q = j as f32 / (long * 0.8);
        for v in -(half(q) as i32)..=half(q) as i32 {
            if (j + v) & 1 == 0 {
                p.f.dot(at(q) as i32, (back(q) + 3.0 * u) as i32 + v, shade);
            }
        }
    }
    let paddle = (t * 2.2 + i as f32).sin() * 0.6;
    for side in [-1.0_f32, 1.0] {
        // a fin at the shoulder
        for j in 0..(2.6 * u) as i32 {
            let j = j as f32;
            p.f.block(at(0.28) - head * j * (1.1 + 0.4 * paddle), back(0.28) + side * (half(0.28) + j * 0.7), 2.0, 1.0, edge);
        }
    }
    // the tail, a fan with a notch in it
    let n = (4.6 * u).max(2.0) as i32;
    for j in 0..n {
        let k = j as f32 / n as f32;
        let (q, open) = (1.0 + k * 0.30, ((0.4 + 2.6 * k) * u).round() as i32);
        for v in -open..=open {
            if k < 0.7 || v.abs() * 2 > open {
                p.f.dot(at(q) as i32, back(q) as i32 + v, if k < 0.35 { red } else if v.abs() == open { edge } else { skin });
            }
        }
    }
    for j in 0..(long * 0.8) as i32 {
        let q = j as f32 / (long * 0.8);
        let h = half(q).round() as i32;
        for v in -h..=h {
            // red on the brow, over the shoulders and before the tail
            let patch = [(0.12, 0.09, 1.0), (0.42, 0.16, 0.6), (0.80, 0.10, 0.9)].iter().any(|&(m, r, w)| { let s = v as f32 / h.max(1) as f32; ((q - m - 0.05 * a * s) / r).hypot(s * (1.0 - w * 0.4)) < 1.0 });
            p.f.dot(at(q) as i32, back(q) as i32 + v, if patch { red } else if v.abs() == h { edge } else { skin });
        }
    }
}

/// Boards out into the lake on short legs, reeds at their end, and the heron that fishes from them.
fn jetty(p: &mut Press) {
    let (t, u) = (p.v.t, p.u);
    for (i, x) in p.stand(JETTY, 0.30, 90.0) {
        let x = x + p.s(150.0);
        let (ink, paper, y) = (p.c.ink, p.c.paper, p.s(DECK) as i32);
        p.f.plane = plane::GROUND + plane::THING;
        let (a, n) = (x as i32, p.s(74.0) as i32);
        for leg in 0..5 {
            let lx = a + p.s(4.0 + 16.0 * leg as f32) as i32;
            p.f.rect(lx, y, 2, p.s(6.0) as i32, ink);
            // its legs stand in the water broken
            for j in 0..p.s(8.0) as i32 {
                if hash(leg, j + (t * 2.0) as i32, 249) < 0.6 {
                    let off = ((t * 1.6 + j as f32 * 0.9).sin() * 1.2) as i32;
                    p.f.rect(lx + off, y + p.s(6.5) as i32 + j, 2, 1, p.c.pale);
                }
            }
        }
        p.f.rect(a, y - 2, n, 3, paper);
        p.f.rect(a, y - 2, n, 1, ink);
        p.f.rect(a, y, n, 1, ink);
        for j in (0..n).step_by(5) {
            p.f.rect(a + j, y - 2, 1, 3, ink);
        }
        reeds(p, x + p.s(88.0), i);
        // it stands for a long time, takes a step or two, and strikes
        let beat = t * 0.11 + i as f32 * 0.37;
        let (now, round) = (beat.fract(), beat.floor() as i32);
        let pose = if (0.60..0.63).contains(&now) || (0.67..0.70).contains(&now) { 1 } else if (0.78..0.90).contains(&now) { 2 } else if (0.90..0.94).contains(&now) { 3 } else { 0 };
        let at = |r: i32| 10.0 + 9.0 * hash(r, i, 251);
        let go = if now < 0.60 { at(round) } else { lerp(at(round), at(round + 1), ((now - 0.60) / 0.10).min(1.0)) };
        let flip = at(round + 1) < at(round);
        let beak = p.c.red;
        p.figure(HERON[pose], x + go * u, y as f32 - 1.0, plane::GROUND + plane::THING, flip, &[(b'b', beak), (b'w', if p.v.night { ink } else { paper })]);
    }
}

/// A stand of reeds in the shallows, bending together.
fn reeds(p: &mut Press, x: f32, seed: i32) {
    let (t, u) = (p.v.t, p.u);
    let (green, ink): (Ink, Ink) = (p.c.green, p.c.ink);
    p.f.plane = plane::GROUND + plane::THING;
    for i in 0..13 {
        let (a, b, c) = (hash(i, seed, 253), hash(i, seed, 254), hash(i, seed, 255));
        let (x, y) = (x + p.s(2.4 * (i as f32 + a)), p.s(DECK + 4.0 + 5.0 * b));
        let tall = p.s(12.0 + 16.0 * c);
        for j in 0..tall as i32 {
            let k = j as f32 / tall;
            let bend = ((t * 0.9 + a * 1.4).sin() * 0.6 + 1.2 + (c - 0.5) * 6.0) * k * k * 1.8 * u;
            // some carry a club
            let club = i % 3 == 0 && (0.74..0.92).contains(&k);
            p.f.rect((x + bend) as i32 - i32::from(club), (y - j as f32) as i32, if club { 2 } else { 1 }, 1, if club { ink } else { green });
        }
    }
}
