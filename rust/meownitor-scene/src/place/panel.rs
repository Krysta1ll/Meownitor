//! A measurement on the notice board: its name, its figure, and the chart that suits it. How many there are, in which order and how
//! large is the person's choice; nothing here knows what is being measured.

use crate::art::even;
use crate::chart::{bars, columns, course, pattern, split, Piece, Plot};
use crate::props::button;
use crate::told::{Overview, Panel};
use crate::unit::{self, round_top, say};
use crate::Now;
use zijing_kit::stage::{Kind, Stage};
use zijing_kit::{mix, Rect};

/// The least a panel needs across and down.
const WIDE: i32 = 250;
const HIGH: i32 = 114;

/// Lays panels into a grid of `cols`, each into the first gap it fits; gives back where, and how many rows it takes.
#[must_use]
pub fn pack(sizes: &[(i32, i32)], cols: i32) -> (Vec<(i32, i32, i32, i32)>, i32) {
    let mut full: Vec<Vec<bool>> = Vec::new();
    let mut at = Vec::new();
    for &(w, h) in sizes {
        let (w, h) = (w.clamp(1, cols), h.clamp(1, 4));
        let mut y = 0;
        'found: loop {
            for x in 0..=cols - w {
                let free = (y..y + h).all(|j| (x..x + w).all(|i| !full.get(j as usize).is_some_and(|r| r[i as usize])));
                if free {
                    while full.len() < (y + h) as usize { full.push(vec![false; cols as usize]); }
                    for j in y..y + h { for i in x..x + w { full[j as usize][i as usize] = true; } }
                    at.push((x, y, w, h));
                    break 'found;
                }
            }
            y += 1;
        }
    }
    (at, full.len() as i32)
}

pub fn board(s: &mut Stage, now: &mut Now, b: Rect) {
    let o = &now.told.overview;
    let k = s.c;
    // what machine, which stretch of time
    let bar = Rect::new(b.x + 16, b.y + 10, b.w - 32, 26);
    let mut x = bar.x + bar.w;
    x -= 58;
    button(s, "tiles:edit", Rect::new(x, bar.y, 58, 26), if o.editing { "好了" } else { "排列" }, o.editing);
    x -= 12;
    for (i, word) in o.spans.iter().enumerate().rev() {
        let w = even(s.t.width(word, 1) + 20);
        x -= w - 2;
        let r = Rect::new(x, bar.y, w, 26);
        let on = i == o.span;
        let t = s.spot(format!("span:{i}"), Kind::Button, r, word.clone(), if on { "1" } else { "" });
        s.p.plate(r, if on { k.ink } else { k.card }, k.line);
        s.say_in(word, r, if on { k.card } else if t.over { k.red_pen } else { k.ink }, 1);
    }
    let about = s.fit(&o.about, x - bar.x - 16, 1);
    s.say(&about, bar.x, bar.y + 6, k.mute, 1);

    let foot = if o.editing { 74 } else { 0 };
    let area = Rect::new(b.x + 8, bar.y + 34, b.w - 28, b.h - 52 - foot);
    if o.editing { shelf(s, o, Rect::new(b.x + 16, b.y + b.h - foot - 2, b.w - 32, foot)); }
    if o.panels.is_empty() {
        s.say_in("這裡還沒有東西", area, k.mute, 2);
        return;
    }
    let cols = (area.w / WIDE).max(1);
    let sizes: Vec<(i32, i32)> = o.panels.iter().map(|p| (p.wide, p.high)).collect();
    let (at, rows) = pack(&sizes, cols);
    let each = (area.h / rows).clamp(HIGH, 320) & !1;
    let wide = area.w / cols;
    // one long row that is moved as a whole
    crate::props::list(s, now, "tiles", area, each * rows, 1, |s, now, _, r| {
        let o = &now.told.overview;
        for (p, (x, y, w, h)) in o.panels.iter().zip(&at) {
            let q = Rect::new(even(r.x + x * wide), even(r.y + y * each), even(w * wide), h * each);
            if q.y + q.h <= area.y || q.y >= area.y + area.h { continue; }
            if *y > 0 { s.p.rect(q.x + 8, q.y - 1, q.w - 16, 2, mix(k.card, k.shade, 0.7)); }
            if *x > 0 { s.p.rect(q.x - 1, q.y + 8, 2, q.h - 16, mix(k.card, k.shade, 0.7)); }
            panel(s, o, p, Rect::new(q.x + 12, q.y + 10, q.w - 24, q.h - 18));
        }
    });
}

/// What is not on the board, and the way to add one's own.
fn shelf(s: &mut Stage, o: &Overview, r: Rect) {
    let k = s.c;
    s.p.rect(r.x, r.y, r.w, 2, k.line);
    let (mut x, mut y) = (r.x + s.t.width("加上", 1) + 14, r.y + 10);
    s.say("加上", r.x, y + 6, k.mute, 1);
    for m in &o.others {
        let w = even(s.t.width(&m.name, 1) + 22);
        if x + w > r.x + r.w - 320 && y > r.y + 10 { break; }
        if x + w > r.x + r.w { x = r.x + s.t.width("加上", 1) + 14; y += 30; }
        let q = Rect::new(x, y, w, 24);
        let t = s.spot(format!("tile:add:{}", m.id), Kind::Button, q, format!("加上{}", m.name), "");
        s.p.plate(q, k.card, k.line);
        s.say_in(&m.name, q, if t.over { k.red_pen } else { k.ink }, 1);
        x += w + 6;
    }
    let y = r.y + 38;
    let x = r.x + r.w;
    button(s, "tiles:own", Rect::new(x - 306, y, 104, 28), "自己加一個", false);
    button(s, "tiles:options", Rect::new(x - 196, y, 86, 28), "設定", false);
    button(s, "tiles:reset", Rect::new(x - 104, y, 104, 28), "回到原本", false);
}

/// A figure and its unit, `room` points at most; gives back where it ends.
fn figure(s: &mut Stage, p: &Panel, o: &Overview, x: i32, y: i32, big: i32, room: i32, ink: u32) -> i32 {
    let Some(v) = p.value else { return s.say("—", x, y, s.c.mute, big.min(2)) };
    let (a, b) = unit::split(&p.unit, v, o.taste);
    let mut k = big;
    while k > 1 && s.t.width(&a, k) + s.t.width(&b, (k / 2).max(1)) + 6 > room { k -= 1; }
    let end = s.say(&a, x, y + (big - k) * 10, ink, k);
    let small = (k / 2).max(1);
    s.say(&b, end + 4, y + (big - k) * 10 + (k - small) * 11, s.c.mute, small)
}

fn panel(s: &mut Stage, o: &Overview, p: &Panel, r: Rect) {
    let k = s.c;
    let ink = if p.alarm { k.red_pen } else { k.ink };
    let tall = r.h > 180;
    let opens = !p.opens.is_empty() && !o.editing;
    let wide = s.t.width(&p.name, 1);
    let t = if opens { s.spot(p.opens.as_str(), Kind::Button, Rect::new(r.x - 4, r.y - 8, wide + 24, 26), p.name.clone(), String::new()) } else { zijing_kit::stage::Touch::default() };
    let mut e = s.say(&p.name, r.x, r.y, if t.over { k.red_pen } else { k.ink }, 1);
    if opens {
        s.p.sprite(&["a..", "aa.", "aaa", "aa.", "a.."], e + 6, r.y + 2, 2, &[(b'a', if t.over { k.red } else { k.mute })]);
        e += 14;
    }
    if o.editing {
        tools(s, p, r);
    } else {
        let note = s.fit(&p.note, r.x + r.w - e - 12, 1);
        s.t.write_to(&mut s.p, &note, r.x + r.w, r.y, k.mute, 1);
    }
    let taste = o.taste;
    let tell = |v: f32| say(&p.unit, v, taste);
    match p.shape.as_str() {
        "bars" => {
            let n = ((r.h - 20) / 24).max(2) as usize;
            let rows: Vec<_> = p.rows.iter().take(n).map(|v| (v.name.clone(), v.value, tell(v.value))).collect();
            if rows.is_empty() { s.say("還沒有資料", r.x, r.y + 28, k.mute, 1); }
            bars(s, Rect::new(r.x, r.y + 20, r.w, 0), (r.w * 2 / 5).min(150), 24, &rows, p.limits.first().copied().unwrap_or(f32::MAX));
            for (i, v) in (0..).zip(p.rows.iter().take(n)).filter(|(_, v)| !v.said.is_empty()) {
                let q = Rect::new(r.x - 6, r.y + 20 + i * 24, r.w + 12, 24);
                let t = s.spot(v.said.as_str(), Kind::Button, q, v.name.clone(), tell(v.value));
                if t.over { for x in [q.x, q.x + q.w - 2] { s.p.rect(x, q.y + 2, 2, q.h - 4, k.red); } for y in [q.y + 2, q.y + q.h - 2] { s.p.rule(q.x, y, q.w, k.red); } }
            }
        }
        "columns" => {
            let groups: Vec<(String, usize)> = p.groups.iter().map(|g| (g.name.clone(), g.value as usize)).collect();
            columns(s, Rect::new(r.x, r.y + 24, r.w, r.h - 24), &format!("plot:{}", p.id), &p.name, &p.values, &groups);
        }
        shape => {
            let end = figure(s, p, o, r.x, r.y + if tall { 14 } else { 12 }, if tall { 4 } else { 2 }, r.w, ink);
            let mut y = r.y + if tall { 70 } else { 42 };
            if let Some(high) = crate::chart::peak(&p.course).filter(|_| shape == "course" && p.parts.is_empty() && r.x + r.w - end > 150) {
                s.t.write_to(&mut s.p, &format!("最高 {}", tell(high)), r.x + r.w - 52, y - 18, k.mute, 1);
            }
            if !p.parts.is_empty() && p.whole > 0.0 { y = parts(s, p, &tell, r, y, end + 16, shape == "split"); }
            if !p.more.is_empty() && p.parts.is_empty() && r.y + r.h - y >= 18 {
                let more = s.fit(&p.more, r.w, 1);
                s.say(&more, r.x, y, k.ink, 1);
                y += 20;
            }
            let left = r.y + r.h - y;
            if shape == "course" && left >= 26 {
                let least = p.least.unwrap_or(0.0);
                let peak = p.course.iter().flatten().copied().fold(least, f32::max).max(p.limits.first().copied().unwrap_or(least));
                let most = p.most.unwrap_or_else(|| round_top(&p.unit, peak, taste));
                course(s, Rect::new(r.x, y, r.w, left), &Plot { id: &format!("plot:{}", p.id), name: &p.name, of: &p.course, most, least, ink: tint(s, p), say: &tell, step: o.step, limits: &p.limits, hours: left >= 56 });
            }
        }
    }
}

/// One of three inks, the same for the same measurement.
fn tint(s: &Stage, p: &Panel) -> u32 {
    let c = s.c;
    match p.ink.as_str() { "green" => c.green, "red" => c.red, "gold" => if c.night { c.gold } else { 0xB0_7A_1E }, _ => c.blue }
}

/// The parts of a whole: one bar, and each by name. Gives back where it ends.
fn parts(s: &mut Stage, p: &Panel, tell: &dyn Fn(f32) -> String, r: Rect, y: i32, from: i32, alone: bool) -> i32 {
    let k = s.c;
    let inks = [k.blue, k.ink, if k.night { k.gold } else { 0xB0_7A_1E }, k.green];
    let of: Vec<Piece> = p.parts.iter().enumerate().map(|(i, v)| (v.value / p.whole, inks[i % 4])).collect();
    // beside the figure where there is room for it, else below
    let beside = !alone && r.w - (from - r.x) > 210;
    let at = if beside { Rect::new(even(from + 14), r.y + 18, even(r.x + r.w - from - 14), 14) } else { Rect::new(r.x, y, even(r.w), 14) };
    split(s, at, &of);
    let each = if at.w >= 348 { at.w / 3 } else { (at.w / 2).max(116).min(at.w) };
    let across = (at.w / each).max(1);
    let mut names: Vec<(Option<usize>, &str, String)> = if p.parts.len() > 1 { p.parts.iter().enumerate().map(|(i, v)| (Some(i), v.name.as_str(), tell(v.value))).collect() } else { Vec::new() };
    names.extend(p.facts.iter().map(|f| (None, f.name.as_str(), f.said.clone())));
    let room = if beside { ((r.h - 60) / 16).clamp(1, 4) * across } else { ((r.y + r.h - at.y - 20) / 16).clamp(0, 5) * across };
    let mut foot = at.y + at.h + 4;
    for (i, (key, name, v)) in (0..room).zip(&names) {
        let (x, y) = (at.x + i % across * each, at.y + at.h + 4 + i / across * 16);
        if let Some(j) = key { pattern(s, Rect::new(even(x), even(y + 3), 8, 8), *j, inks[*j % 4]); }
        let e = s.say(name, x + 12, y, k.mute, 1);
        let v = s.fit(v, each - (e - x) - 8, 1);
        s.say(&v, e + 5, y, k.ink, 1);
        foot = y + 18;
    }
    foot.max(y)
}

/// Earlier, later, larger, away.
fn tools(s: &mut Stage, p: &Panel, r: Rect) {
    let k = s.c;
    let marks: [(&str, &str, &[&str]); 4] = [
        ("left", "往前", &["..a..", ".aa..", "aaaaa", ".aa..", "..a.."]),
        ("right", "往後", &["..a..", "..aa.", "aaaaa", "..aa.", "..a.."]),
        ("size", "換大小", &["aaa..", "a....", "a.a.a", "....a", "..aaa"]),
        ("drop", "拿掉", &crate::props::CROSS),
    ];
    for (i, (id, name, rows)) in (0..).zip(marks) {
        let q = Rect::new(r.x + r.w - 104 + i * 27, r.y - 7, 25, 24);
        let t = s.spot(format!("tile:{id}:{}", p.id), Kind::Button, q, format!("{}{name}", p.name), "");
        s.p.plate(q, if t.over { k.red } else { k.card }, k.line);
        s.p.sprite(rows, q.x + 7, q.y + 6, 2, &[(b'a', if t.over { k.on_red } else { k.ink })]);
    }
}

#[cfg(test)]
mod tests {
    use super::pack;

    #[test]
    fn panels_never_overlap_and_none_is_lost() {
        let sizes = [(2, 2), (1, 2), (1, 1), (9, 1), (2, 1), (1, 1), (1, 3), (2, 2)];
        for cols in 1..9 {
            let (at, rows) = pack(&sizes, cols);
            assert_eq!(at.len(), sizes.len());
            let mut seen = std::collections::HashSet::new();
            for (x, y, w, h) in at {
                assert!(x + w <= cols && y + h <= rows);
                for i in x..x + w { for j in y..y + h { assert!(seen.insert((i, j)), "two at {i},{j} of {cols}"); } }
            }
        }
    }
}
