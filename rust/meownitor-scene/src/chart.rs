//! Figures, to be read at once: a course over time with its scale and its hours, columns side by side, bars in order, a whole and
//! its parts. Exact to the dot; nothing of the scenery is in them. What a colour says is also written or laid in another pattern.

use crate::art::{even, Art};
use zijing_kit::stage::{Kind, Stage};
use zijing_kit::{mix, Ink, Rect};

/// A course over time.
pub struct Plot<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub of: &'a [Option<f32>],
    /// The top and the foot of the scale.
    pub most: f32,
    pub least: f32,
    pub ink: Ink,
    pub say: &'a dyn Fn(f32) -> String,
    /// Seconds from one value to the next.
    pub step: i32,
    /// From where on somebody is told.
    pub limits: &'a [f32],
    /// Whether the hours are written under it.
    pub hours: bool,
}

/// Room for the figures of the scale at the right.
const SCALE: i32 = 40;

fn ago(s: i32) -> String {
    if s <= 0 { "現在".into() } else if s % 3600 == 0 { format!("{} 小時前", s / 3600) } else if s > 3600 { format!("{}:{:02} 前", s / 3600, s % 3600 / 60) } else if s % 60 == 0 { format!("{} 分前", s / 60) } else { format!("{s} 秒前") }
}

/// The highest that was measured.
#[must_use]
pub fn peak(of: &[Option<f32>]) -> Option<f32> {
    of.iter().flatten().copied().reduce(f32::max)
}

pub fn course(s: &mut Stage, r: Rect, p: &Plot) {
    let c = s.c;
    let wide = s.t.width(&(p.say)(p.most), 1).max(SCALE - 8) + 8;
    let g = Rect::new(r.x, r.y, even(r.w - wide), even(r.h - if p.hours { 18 } else { 2 }));
    let n = p.of.len().max(1) as i32;
    let x_of = |i: i32| even(g.x + g.w * i / n);
    let high = |v: f32| even(((v - p.least) / (p.most - p.least).max(0.001)).clamp(0.0, 1.0).mul_add(g.h as f32, 0.5) as i32);
    let foot = g.y + g.h;
    let now = p.of.last().copied().flatten().map_or("沒有資料".into(), |v| (p.say)(v));
    s.spot(p.id, Kind::Chart, g, p.name, format!("現在 {now}，最高 {}", peak(p.of).map_or("沒有資料".into(), |v| (p.say)(v))));
    // the scale
    let lines: &[i32] = if g.h >= 56 { &[0, 1, 2] } else { &[0, 2] };
    for k in lines {
        let y = g.y + g.h * k / 2;
        if *k < 2 { s.p.rule(g.x, y, g.w, c.shade); }
        s.say(&(p.say)(p.most - (p.most - p.least) * *k as f32 / 2.0), g.x + g.w + 6, (y - 7).clamp(g.y - 4, foot - 11), c.mute, 1);
    }
    // the values: a tone under a firm edge
    let mut last: Option<i32> = None;
    for (i, v) in (0..).zip(p.of) {
        let Some(v) = *v else { last = None; continue };
        let (x0, x1, y) = (x_of(i), x_of(i + 1), foot - high(v));
        s.p.dots(x0, y, x1, foot, |x, j| ((x >> 1) + (j >> 1) & 1 == 0).then_some(mix(c.card, p.ink, 0.62)));
        s.p.rect(x0, y.min(foot - 2), x1 - x0, 2, p.ink);
        if let Some(q) = last { s.p.rect(x0, y.min(q), 2, (y - q).abs() + 2, p.ink); }
        last = Some(y.min(foot - 2));
    }
    for l in p.limits.iter().filter(|l| **l > p.least && **l < p.most) {
        let y = foot - high(*l);
        (0..g.w / 12).for_each(|i| s.p.rect(g.x + i * 12, y, 6, 2, c.red));
        if y - 7 >= g.y + 8 { s.say(&(p.say)(*l), g.x + g.w + 6, y - 7, c.red_pen, 1); }
    }
    s.p.rect(g.x, foot, g.w, 2, c.line);
    // the hours, a mark for each
    if p.hours {
        let all = (p.step * n).max(1);
        // four or so marks at round times
        let every = [30, 60, 150, 300, 900, 1800, 3600, 21600].into_iter().find(|e| all / e <= 4).unwrap_or(all / 4).max(1);
        // as many of them in words as have room
        let room = g.w * every / all.max(1);
        let words = if room >= 66 { 1 } else if room >= 33 { 2 } else { 4 };
        for (i, t) in (0..).zip((0..=all).step_by(every as usize)) {
            let x = even(g.x + g.w - g.w * t / all);
            s.p.rect((x - 1).clamp(g.x, g.x + g.w - 2), foot + 2, 2, 4, c.line);
            if i % words == 0 {
                let word = ago(t);
                let w = s.t.width(&word, 1);
                s.say(&word, (x - w / 2).clamp(g.x, (g.x + g.w - w).max(g.x)), foot + 6, c.mute, 1);
            }
        }
    }
    // what is under the pointer
    if let Some((x, _)) = s.pointer.filter(|(x, y)| g.has(*x, *y)) {
        let i = ((x - g.x) * n / g.w).clamp(0, n - 1);
        let v = p.of.get(i as usize).copied().flatten();
        let (x0, x1) = (x_of(i), x_of(i + 1));
        s.p.rect(even((x0 + x1) / 2), g.y, 2, g.h, c.ink);
        if let Some(v) = v { s.p.rect(even((x0 + x1) / 2) - 2, foot - high(v) - 2, 6, 6, c.red); }
        let word = v.map_or("沒有資料".into(), |v| (p.say)(v));
        flag(s, g, x0, &format!("{}  {word}", ago((n - 1 - i) * p.step)));
    }
}

/// A figure read off, at the top of a chart beside the pointer.
pub fn flag(s: &mut Stage, at: Rect, x: i32, word: &str) {
    let c = s.c;
    let w = even(s.t.width(word, 1) + 16);
    let x = if x + 10 + w <= at.x + at.w { x + 10 } else { x - w - 6 }.max(at.x);
    s.p.plate(Rect::new(even(x), at.y + 2, w, 20), c.ink, c.ink);
    s.say(word, even(x) + 8, at.y + 5, c.card, 1);
}

/// Columns side by side, 0 to 100, numbered from 1; `groups` are named under the ones they hold. Where there are more than fit side
/// by side, they stand closer.
pub fn columns(s: &mut Stage, r: Rect, id: &str, name: &str, of: &[f32], groups: &[(String, usize)]) {
    let c = s.c;
    let named = groups.len() > 1;
    let g = Rect::new(r.x, r.y, r.w - 38, even(r.h - if named { 32 } else { 18 }));
    let n = of.len().max(1) as i32;
    let each = if g.w / n >= 4 { (g.w / n).min(26) & !1 } else { (g.w / n).max(1) };
    let bar = if each >= 4 { each - 2 } else { each };
    let foot = g.y + g.h;
    let wide = each * n;
    s.spot(id, Kind::Chart, Rect { w: wide, ..g }, name, of.iter().map(|v| format!("{v:.0}")).collect::<Vec<_>>().join(" "));
    for (k, word) in [(0, "100%"), (1, "50%"), (2, "0%")] {
        if k < 2 { s.p.rule(g.x, g.y + g.h * k / 2, wide, c.shade); }
        if g.h > 44 || k != 1 { s.say(word, g.x + wide + 4, g.y + g.h * k / 2 - if k == 2 { 10 } else { 6 }, c.mute, 1); }
    }
    for (i, v) in (0..).zip(of) {
        let (x, h) = (g.x + i * each, even((v.clamp(0.0, 100.0) / 100.0).mul_add(g.h as f32, 0.5) as i32));
        s.p.rect(x, foot - h, bar, h, if *v > 80.0 { c.red } else { c.blue });
    }
    s.p.rect(g.x, foot, wide, 2, c.line);
    // numbered as closely as there is room
    let by = [1, 2, 4, 5, 8, 10, 16, 20, 32, 50, 64].into_iter().find(|b| b * each >= 20).unwrap_or(100);
    for i in (0..n).filter(|i| *i == 0 || (i + 1) % by == 0) {
        s.say_in(&(i + 1).to_string(), Rect::new(g.x + i * each - 10, foot + 5, bar + 20, 12), c.mute, 1);
    }
    if named {
        let mut i = 0;
        for (word, count) in groups {
            let (x, w) = (g.x + i * each, *count as i32 * each);
            s.p.rect(x, foot + 18, w - 2, 1, c.mute);
            s.say_in(word, Rect::new(x, foot + 20, w, 12), c.mute, 1);
            i += *count as i32;
        }
    }
    if let Some((x, _)) = s.pointer.filter(|(x, y)| g.has(*x, *y) && *x < g.x + wide) {
        let i = ((x - g.x) / each).min(n - 1);
        s.p.rect(g.x + i * each - 2, g.y, 2, g.h, c.ink);
        if let Some(v) = of.get(i as usize) { flag(s, Rect { w: wide.max(90), ..g }, g.x + i * each, &format!("{} 號  {v:.0}%", i + 1)); }
    }
}

/// A part of a whole: how much of it, and its colour.
pub type Piece = (f32, Ink);

/// A whole and its parts in one bar, each part in a pattern of its own.
pub fn split(s: &mut Stage, r: Rect, of: &[Piece]) {
    let c = s.c;
    s.p.plate(r, mix(c.card, c.shade, 0.4), c.line);
    let (x0, wide) = (r.x + 2, r.w - 4);
    let mut sum = 0.0;
    for (i, (k, ink)) in of.iter().enumerate() {
        let a = x0 + even((sum * wide as f32) as i32);
        sum = (sum + k).min(1.0);
        let b = x0 + even((sum * wide as f32) as i32);
        pattern(s, Rect::new(a, r.y + 2, b - a, r.h - 4), i, *ink);
        if i > 0 && b > a { s.p.rect(a, r.y + 2, 2, r.h - 4, c.card); }
    }
}

/// The mark of a part, as it is laid in the bar.
pub fn pattern(s: &mut Stage, r: Rect, i: usize, ink: Ink) {
    let light = mix(ink, s.c.card, 0.55);
    s.p.dots(r.x, r.y, r.x + r.w, r.y + r.h, |x, y| Some(match i {
        1 => if (x + y) >> 1 & 3 == 0 { light } else { ink },
        2 => if (x >> 1) + (y >> 1) & 1 == 0 { light } else { ink },
        _ => ink,
    }));
}

/// Bars in order, the longest as wide as there is room: name, bar, figure.
pub fn bars(s: &mut Stage, r: Rect, name_wide: i32, each: i32, of: &[(String, f32, String)], hot: f32) {
    let c = s.c;
    let top = of.iter().fold(0.001_f32, |m, v| m.max(v.1));
    let figure = of.iter().map(|v| s.t.width(&v.2, 1)).max().unwrap_or(0) + 10;
    for (i, (name, v, said)) in (0..).zip(of) {
        let y = r.y + i * each;
        let ty = y + (each - 12) / 2 - 1;
        let short = s.fit(name, name_wide - 10, 1);
        s.say(&short, r.x, ty, c.ink, 1);
        let room = r.w - name_wide - figure;
        let w = even((v / top * room as f32).round() as i32).max(2);
        s.p.rect(r.x + name_wide, y + each / 2 - 5, w, 10, if *v >= hot { c.red } else { c.blue });
        s.t.write_to(&mut s.p, said, r.x + r.w, ty, if *v >= hot { c.red_pen } else { c.ink }, 1);
    }
}
