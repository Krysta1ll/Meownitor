//! 櫻花: old cherry trees along the water. What falls from them lies on it and drifts in rafts.

use super::land::hills;
use crate::dots::{bayer, hash, mix, noise, noise2, plane, smooth, Ink};
use crate::press::{figure, Press};
use crate::set::Pool;

/// The foot of the trees, and where the water begins.
const BANK: f32 = 41.0;
const SHORE: f32 = 45.0;
/// How far the trees stand apart.
const EACH: f32 = 76.0;

const LAMP: &[&str] = &["..#..", ".###.", "#ggg#", "#ggg#", "#ggg#", "#ggg#", ".###.", "..#.."];
const BRIDGE: &[&str] = &[
    "...........#.......#.......#...........", ".......#...#.......#.......#...#.......", ".......####################.####.......", "...#...#...#.......#.......#...#...#...", "...#####...#################...#####...", "...#...#########################...#...",
    "...#.######...............######.#.....", "...#####.....................#####.....", "..####.........................####....", ".###.............................###...", "###...............................###..",
];
const BOAT: &[&str] = &["....##...........", "....#gg..........", "....#gg..........", "....#............", "#...#..........##", "##..#.........##.", ".###############.", "..#############..", "...###########..."];

pub fn print(p: &mut Press) {
    p.sheet(SHORE);
    p.stars(40, 26.0, 217);
    let sun = p.one(148.0);
    p.disc(sun, 17.0, 10.0, BANK);
    p.birds(3, 7.0, 219);
    let (pink, deep, pale) = (p.high.pink, mix(p.high.pink, p.high.red, 0.45), if p.v.night { mix(p.high.pink, p.high.blue, 0.42) } else { mix(p.high.pink, p.c.paper, 0.45) });
    // a hill that only shows its top over the mist, and woods in flower at its foot
    let blue = p.c.blue;
    let _ = hills(p, plane::FAR, 221, 40.0, 27.0, 92.0, BANK, sun, 0.34, Pool::Pinyin, blue);
    p.mist(24.0, BANK, 1.0);
    for (i, x) in p.stand(15.0, 0.14, 12.0) {
        let (r, x) = (6.0 + 4.0 * hash(i, 1, 223), x + p.s(8.0 * hash(i, 2, 223)));
        p.f.plane = plane::MID + plane::THING;
        let y = p.s(BANK - r * 0.7);
        puff(p, x, y, r * 1.3, r * 0.8, i + 700, 0.62, [pale, mix(pink, p.c.paper, 0.25)]);
    }
    for (i, x) in p.stand(EACH * 3.0, 0.30, 30.0) {
        let x = x + p.s(EACH * 1.55);
        p.figure(BRIDGE, x, p.s(BANK) + 1.0, plane::NEAR + plane::THING, i % 2 == 0, &[]);
    }
    for (i, x) in p.stand(EACH, 0.30, 44.0) {
        cherry(p, x + p.s(9.0 * hash(i, 1, 225)), i, [pink, deep, pale]);
    }
    p.verge(BANK, 0.30, plane::NEAR, 227, false);
    let (w, y0, y1, paper) = (p.f.w, p.s(BANK) as i32 + 1, p.s(SHORE) as i32, p.c.paper);
    p.f.plane = plane::NEAR;
    p.f.rect(0, y0, w, y1 - y0, paper);
    p.sea(SHORE, p.foot, None);
    let (lamp, light, night) = (p.high.gold, p.c.gold, p.v.night);
    let (low, low_deep) = (p.c.pink, mix(p.c.pink, p.c.red, 0.45));
    p.mirror(SHORE, 34.0, 1.0, 0.34, |seen| {
        let c = seen & 0xff_ffff;
        figure(seen).then_some(if c == pink || c == pale { low } else { low_deep }).filter(|_| c == pink || c == pale || c == deep)
    });
    if night {
        p.mirror(SHORE, 90.0, 0.35, 1.2, |seen| (seen & 0xff_ffff == lamp).then_some(light));
    }
    rafts(p, [low, low_deep, mix(low, p.c.paper, 0.35)]);
    let x = p.wide + 20.0 - (p.v.t * 0.8 + p.v.walk * 0.24 + 96.0).rem_euclid(p.wide + 50.0);
    let y = p.s(110.0) + ((p.v.t * 0.9).sin() * 1.1).round();
    let x = p.s(x);
    p.figure(BOAT, x, y, plane::GROUND + plane::THING, false, &[(b'g', if night { light } else { low })]);
    if night {
        p.glow(x - 2.0, y - 6.0, 13.0, light, 0.8);
    }
    petals(p, 44, [low, low_deep]);
}

/// A cloud of blossom: close-set in its heart, open towards its edge, so that the paper shows through; lit from above.
#[allow(clippy::too_many_arguments)]
fn puff(p: &mut Press, cx: f32, cy: f32, rx: f32, ry: f32, seed: i32, thick: f32, [light, dark]: [Ink; 2]) {
    let u = p.u;
    p.f.oval(cx, cy, rx * u, ry * u, |x, y, d| {
        let (a, b) = ((x as f32 - cx) / u, (y as f32 - cy) / u);
        let clump = noise2(a * 0.45 + 60.0, b * 0.55 + 60.0, seed);
        if hash(x, y, seed) > thick * 1.7 * (1.0 - d * d) + (clump - 0.5) * 1.5 {
            return None;
        }
        let l = -b / ry * 0.8 - a / rx * 0.3 + (clump - 0.5) * 1.4 + (bayer(x, y) - 0.5) * 0.5;
        Some(if l > -0.25 { light } else { dark })
    });
}

/// An old tree: a trunk that leans and forks, its crown in clouds, twigs of flowers hanging from it; a lamp in it.
fn cherry(p: &mut Press, x: f32, i: i32, [pink, deep, pale]: [Ink; 3]) {
    let (u, t, ink) = (p.u, p.v.t, p.high.ink);
    let lean = if hash(i, 2, 225) < 0.5 { -1.0 } else { 1.0 };
    let sway = (t * 0.7 + i as f32 * 1.7).sin() * 0.8;
    let foot = p.s(BANK) + 1.0;
    // from the foot to the fork it bends one way, then the other
    let trunk = |k: f32| (x + lean * (9.0 * k * k - 4.0 * k) * u, foot - 23.0 * k * u);
    let fork = trunk(1.0);
    let clouds: [(f32, f32, f32, f32); 6] = [(-17.0, 5.0, 13.0, 7.0), (15.0, 3.0, 14.0, 7.5), (-7.0, -5.0, 15.0, 8.0), (9.0, -8.0, 14.0, 8.0), (0.0, 1.0, 14.0, 8.0), (25.0, 9.0, 8.0, 4.5)];
    let places = clouds.map(|(a, b, ..)| (fork.0 + a * lean * u + sway * (1.0 + b.abs() * 0.05), fork.1 + b * u));
    p.f.plane = plane::NEAR + plane::THING;
    let n = p.s(23.0) as i32;
    for j in 0..=n {
        let k = j as f32 / n as f32;
        let (a, b) = trunk(k);
        let wide = ((3.6 - 2.0 * k + 2.6 * (1.0 - k).powi(6) + 0.8 * noise(k * 7.0, i)) * u).max(1.0);
        p.f.block(a - wide / 2.0, b, wide, 1.0, ink);
        // bark
        if hash(j, i, 229) < 0.4 {
            let c = mix(ink, p.c.paper, 0.35);
            p.f.dot((a - wide * 0.2) as i32, b as i32, c);
        }
    }
    for (a, b) in places {
        p.f.line(fork.0, fork.1, a, b, u.round().max(1.0) as i32, ink);
    }
    for (n, ((_, _, rx, ry), (a, b))) in clouds.into_iter().zip(places).enumerate() {
        puff(p, a, b, rx, ry, i * 7 + n as i32, 0.80, [if n == 2 || n == 3 { pale } else { pink }, if n < 2 || n == 4 { deep } else { pink }]);
        // twigs
        for q in 0..5 {
            let h = hash(i * 9 + n as i32, q, 231);
            let tx = a + p.s(rx * (q as f32 / 2.0 - 1.0) * 0.8);
            let long = p.s(2.0 + 5.0 * h) as i32;
            for j in 0..long {
                let off = ((t * 1.1 + h * 6.0).sin() * 1.6 * j as f32 / long as f32).round();
                if j % 3 != 2 {
                    p.f.dot((tx + off) as i32, (b + p.s(ry * 0.6)) as i32 + j, if j % 3 == 0 { pink } else { deep });
                }
            }
        }
    }
    let (lx, ly) = (places[1].0 + (t * 1.3 + i as f32).sin(), places[1].1 + p.s(17.0));
    let (gold, night, paper) = (p.high.gold, p.v.night, p.c.paper);
    p.f.plane = plane::NEAR + plane::THING;
    p.f.block(lx, ly - p.s(12.0), 1.0, p.s(5.0), ink);
    p.figure(LAMP, lx, ly, plane::NEAR + plane::THING, false, &[(b'g', if night { gold } else { paper })]);
    if night {
        p.glow(lx, ly - 4.0, 15.0, gold, 0.9);
    }
}

/// Petals on the water: they gather in long rafts that the stream draws out, and pass quicker the nearer they are.
fn rafts(p: &mut Press, inks: [Ink; 3]) {
    let (u, w, t) = (p.u, p.f.w, p.v.t);
    p.f.plane = plane::GROUND + plane::THING;
    let mut y = SHORE + 3.0;
    let mut row = 0;
    while y < p.foot {
        let k = (y - SHORE) / (p.foot - SHORE);
        let cell = (2.0 + 1.4 * k) * u;
        let gone = (p.v.walk * (0.10 + 0.90 * k) + t * (0.7 + 1.5 * k)) * u;
        for i in (gone / cell) as i32 - 1..=((gone + w as f32) / cell) as i32 {
            let raft = noise2(i as f32 * cell / u * 0.014, y * 0.125 + (i as f32 * cell / u * 0.017).sin() * 1.1, 233);
            if hash(i, row, 235) < smooth((raft - 0.60) * 7.0) * 0.72 + 0.006 {
                let x = i as f32 * cell - gone.floor() + hash(i, row, 236) * cell;
                let lift = p.swell(x / u, y - SHORE) * 1.2;
                let (x, y) = (x.floor() as i32, ((y + 2.0 * hash(i, row, 237)) * u - lift) as i32);
                let c = inks[match hash(i, row, 238) { h if h < 0.16 => 1, h if h < 0.62 => 0, _ => 2 }];
                p.f.rect(x, y, if k > 0.25 && hash(i, row, 239) < 0.6 { 2 } else { 1 }, 1, c);
            }
        }
        y += 1.9 + 1.3 * k;
        row += 1;
    }
}

/// Petals in the air: one or two dots that turn over as they come down, until each reaches its place on the water.
fn petals(p: &mut Press, n: i32, inks: [Ink; 2]) {
    let (u, t) = (p.u, p.v.t);
    p.f.plane = plane::FRONT;
    for i in 0..p.many(n) {
        let (a, b, c) = (hash(i, 1, 241), hash(i, 2, 241), hash(i, 3, 241));
        let down = 60.0 + 88.0 * b;
        let fall = (t * (0.07 + 0.05 * c) + a).fract();
        let span = p.wide + 24.0;
        let x = (a * 7.3 * span - t * (3.0 + 3.0 * c) - p.v.walk * (0.3 + 0.6 * b) + (t * (0.9 + c) + i as f32).sin() * 4.0).rem_euclid(span) - 12.0;
        let (x, y) = ((x * u) as i32, ((8.0 + (down - 8.0) * fall) * u) as i32);
        let ink = inks[i as usize & 1];
        match (t * (1.5 + 2.0 * c) + i as f32) as i32 & 3 {
            0 => p.f.rect(x, y, 2, 1, ink),
            1 => { p.f.dot(x, y, ink); p.f.dot(x + 1, y + 1, ink); }
            2 => p.f.rect(x, y, 1, 2, ink),
            _ => { p.f.dot(x + 1, y, ink); p.f.dot(x, y + 1, ink); }
        }
    }
}
