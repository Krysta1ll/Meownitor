//! What stands in more than one place: boards with words on them, slips of paper, the signpost, the bar of a long list.

use crate::art::{even, Art, OAK};
use crate::told::{self, Place, Question};
use crate::Now;
use meowpuut_vista::dots::hash;
use zijing_kit::stage::{Kind, Stage, Touch};
use zijing_kit::ui::Ui;
use zijing_kit::{mix, Ink, Rect};

/// A board and the inks that can be read on it.
#[derive(Clone, Copy)]
pub struct Wood {
    pub c: [Ink; 4],
    pub ink: Ink,
    pub small: Ink,
    pub red: Ink,
}

#[must_use]
pub const fn wood(night: bool) -> Wood {
    if night {
        Wood { c: [0x54_44_4C, 0x7C_64_66, 0x3C_31_3C, 0x24_1D_2C], ink: 0xF6_EC_DA, small: 0xE8_C8_98, red: 0xFF_AE_96 }
    } else {
        Wood { c: OAK, ink: 0x1E_1C_1A, small: 0x6B_3A_28, red: 0x9A_24_14 }
    }
}

/// A board with its grain and a nail in each corner.
pub fn plank(s: &mut Stage, r: Rect) -> Wood {
    let w = wood(s.c.night);
    s.p.slab(r, w.c);
    // grain along the edges only: no line runs through a word
    if r.h > 40 {
        let mid = mix(w.c[0], w.c[2], 0.5);
        for i in 0..(r.w / 40).clamp(2, 14) {
            let long = 12 + (hash(i, 3, r.x) * 30.0) as i32;
            let y = if i % 2 == 0 { r.y + 5 + i % 3 } else { r.y + r.h - 7 - i % 3 };
            s.p.rect(r.x + 10 + (hash(i, r.x, 0) * (r.w - long - 20).max(1) as f32) as i32, y, long.min(r.w - 20), 1, mid);
        }
    }
    if r.w > 40 && r.h > 20 {
        for (x, y) in [(r.x + 4, r.y + 4), (r.x + r.w - 6, r.y + 4), (r.x + 4, r.y + r.h - 6), (r.x + r.w - 6, r.y + r.h - 6)] {
            s.p.rect(x, y, 2, 2, if s.c.night { 0xB8_8A_4A } else { 0xC0_8A_2C });
        }
    }
    w
}

/// The post a board stands on.
pub fn stake(s: &mut Stage, x: i32, y: i32, high: i32) {
    let w = wood(s.c.night).c;
    s.p.rect(x, y, 6, high, w[3]);
    s.p.rect(x + 2, y, 2, high, w[2]);
}

/// The same on a stake of its own.
pub fn way_post(s: &mut Stage, id: &str, x: i32, y: i32, word: &str, more: Option<&str>) -> Rect {
    stake(s, even(x) + 12, y + 20, 16);
    way(s, id, x, y, word, more)
}

/// The name of a place on a small board that points the way; it leads there.
pub fn way(s: &mut Stage, id: &str, x: i32, y: i32, word: &str, more: Option<&str>) -> Rect {
    let wide = s.t.width(word, 1);
    let tail = more.map_or(0, |m| s.t.width(m, 1) + 12);
    let r = Rect::new(even(x), even(y), even(wide + tail + 25), 22);
    let touch = s.spot(id, Kind::Button, Rect::new(r.x, r.y - 2, r.w + 8, r.h + 4), word, more.unwrap_or(""));
    let w = wood(s.c.night);
    let r = Rect { x: r.x + if touch.over { 2 } else { 0 }, y: r.y + if touch.down { 2 } else { 0 }, ..r };
    s.p.slab(r, w.c);
    for j in (0..r.h).step_by(2) {
        let long = 10 - (j + 1 - r.h / 2).abs() * 10 / (r.h / 2) + 2;
        s.p.rect(r.x + r.w - 2, r.y + j, even(long), 2, w.c[3]);
        if j > 0 && j < r.h - 2 {
            s.p.rect(r.x + r.w - 2, r.y + j, even(long - 2).max(2), 2, w.c[0]);
        }
    }
    s.say(word, r.x + 9, r.y + 4, if touch.over { w.red } else { w.ink }, 1);
    if let Some(m) = more {
        let c = s.c;
        let at = r.x + 9 + wide + 6;
        s.p.rect(at, r.y + 4, tail - 2, 14, c.red);
        s.say(m, at + 5, r.y + 4, c.on_red, 1);
    }
    r
}

/// A slip of paper with facts on it: names, and what they stand at.
pub fn slip(s: &mut Stage, at: (i32, i32), title: &str, rows: &[(String, String, Option<Ink>)], extra: i32) -> Rect {
    let c = s.c;
    let wide = rows.iter().map(|(a, b, _)| s.t.width(a, 1) + s.t.width(b, 1) + 66).max().unwrap_or(0).max(s.t.width(title, 1) + 60).max(168);
    let high = 38 + rows.len() as i32 * 20 + extra + 8;
    let r = Rect::new(even(at.0.clamp(12, (s.p.w - wide - 12).max(12))), even(at.1.clamp(32, (s.p.h - high - 12).max(32))), even(wide), even(high));
    s.spot("shut", Kind::Button, Rect::new(0, 0, s.p.w, s.p.h), "關閉", "");
    let mut u = Ui { p: &mut s.p, t: s.t, c };
    u.card(r);
    s.say(title, r.x + 14, r.y + 11, c.ink, 1);
    s.p.rule(r.x + 14, r.y + 30, r.w - 28, c.shade);
    for (i, (name, value, key)) in (0..).zip(rows) {
        let y = r.y + 38 + extra + i * 20;
        let x = if let Some(k) = key { s.p.rect(r.x + 14, y + 4, 8, 8, *k); r.x + 28 } else { r.x + 14 };
        s.say(name, x, y, c.mute, 1);
        s.t.write_to(&mut s.p, value, r.x + r.w - 14, y, c.ink, 1);
    }
    r
}

/// A button on paper or on wood.
pub fn button(s: &mut Stage, id: &str, r: Rect, word: &str, main: bool) -> Touch {
    let t = s.spot(id, Kind::Button, r, word, "");
    let c = s.c;
    Ui { p: &mut s.p, t: s.t, c }.button(r, word, main, t.down);
    if t.over && !t.down && !main {
        s.p.rect(r.x + 4, r.y + 4, 2, r.h - 12, c.red);
    }
    t
}

/// Words that lie on the land itself.
#[must_use]
pub const fn on_land(s: &Stage) -> Ink {
    if s.c.night { 0xF6_EC_DA } else { 0x1E_1C_1A }
}

/// Where somebody writes: a hollow in paper, the host's own field over it.
pub fn field(s: &mut Stage, id: &str, r: Rect, name: &str, hint: &str) {
    let c = s.c;
    s.p.plate(r, if c.night { 0x26_33_5E } else { 0xFF_FD_F6 }, c.line);
    s.spot(id, Kind::Field, Rect::new(r.x + 8, r.y + (r.h - 16) / 2, r.w - 16, 16), name, hint);
}

const LENS: [&str; 7] = [".aaa...", "a...a..", "a...a..", "a...a..", ".aaaa..", "....aa.", ".....aa"];

/// The same, to look for something.
pub fn search(s: &mut Stage, id: &str, r: Rect, name: &str) {
    let c = s.c;
    s.p.plate(r, if c.night { 0x26_33_5E } else { 0xFF_FD_F6 }, c.line);
    s.p.sprite(&LENS, r.x + 8, r.y + (r.h - 14) / 2, 2, &[(b'a', c.mute)]);
    s.spot(id, Kind::Field, Rect::new(r.x + 28, r.y + (r.h - 16) / 2, r.w - 36, 16), name, name);
}

/// A list as long as it is, in a box: what runs under its edges is cut off there. `row` paints one into its place. Gives back
/// whether there was more than fits.
pub fn list(s: &mut Stage, now: &mut Now, id: &str, at: Rect, each: i32, n: usize, mut row: impl FnMut(&mut Stage, &mut Now, usize, Rect)) -> bool {
    let long = each * n as i32;
    let most = (long - at.h).max(0);
    let gone = now.desk.scroll.get(id).copied().unwrap_or(0).clamp(0, most) & !1;
    now.desk.scroll.insert(id.to_owned(), gone);
    s.spot(format!("over:{id}"), Kind::Scroll, at, "", format!("{gone}/{most}"));
    let (from, w) = (s.spots.len(), s.p.w as usize);
    // the strips above and below are put back as they were
    let strips = [((at.y - each).max(0), at.y.max(0)), ((at.y + at.h).min(s.p.h), (at.y + at.h + each).min(s.p.h))];
    let kept = strips.map(|(a, b)| s.p.px[a as usize * w..b as usize * w].to_vec());
    for i in gone / each..((gone + at.h + each - 1) / each).min(n as i32) {
        row(s, now, i as usize, Rect::new(at.x, at.y + i * each - gone, at.w, each));
    }
    for ((a, _), k) in strips.iter().zip(&kept) {
        s.p.px[*a as usize * w..*a as usize * w + k.len()].copy_from_slice(k);
    }
    s.clip(from, at);
    if most > 0 {
        let r = Rect::new(at.x + at.w + 4, at.y, 10, at.h);
        let t = s.spot(format!("roll:{id}"), Kind::Slider, r, "捲動", format!("{:.2}", gone as f32 / most as f32));
        let c = s.c;
        let thumb = (at.h * at.h / long).max(28);
        let y = at.y + (at.h - thumb) * gone / most;
        (0..at.h / 8).for_each(|i| s.p.rect(r.x + 4, r.y + i * 8, 2, 4, mix(c.line, c.paper, 0.4)));
        s.p.plate(Rect::new(r.x, even(y), 10, even(thumb)), if t.over || t.down { c.red } else { c.card }, c.line);
    }
    most > 0
}

/// The way back to the lookout, on a stake; the lower board unfolds the ways to everywhere else.
pub fn back(s: &mut Stage, x: i32, foot: i32) {
    let w = wood(s.c.night);
    let (x, y) = (even(x), even(foot) - 84);
    stake(s, x + 34, y - 6, 90);
    for (i, (id, word)) in [("go:view", "總覽"), ("slip:ways", "別處")].into_iter().enumerate() {
        let r = Rect::new(x + if i == 0 { 0 } else { 12 }, y + i as i32 * 28, 62, 22);
        arm(s, id, r, word, i == 0, false);
    }
    s.p.rect(x + 32, y - 10, 10, 4, w.c[3]);
}

/// The same, hung from above on strings.
pub fn back_hung(s: &mut Stage, x: i32, y: i32, from: i32) {
    let line = wood(s.c.night).c[3];
    for (id, word, x, left) in [("go:view", "總覽", x + 8, true), ("slip:ways", "別處", x + 82, false)] {
        for k in [8, 50] { s.p.rect(even(x + k), from, 2, y - from + 2, line); }
        arm(s, id, Rect::new(even(x), y, 60, 22), word, left, false);
    }
}

/// On or off, half as large as the kit's own, for a row of a list. A step for each state: the host redraws in between.
pub fn toggle(s: &mut Stage, id: &str, x: i32, y: i32, on: bool, name: &str) {
    let c = s.c;
    let t = s.spot(id, Kind::Switch, Rect::new(x - 4, y - 4, 44, 28), name, if on { "1" } else { "0" });
    s.p.plate(Rect::new(x, y, 36, 20), if on { c.red } else { c.card }, c.line);
    let k = if t.down { 12 } else if on { 20 } else { 4 };
    s.p.rect(x + k, y + 4, 12, 12, if on { c.on_red } else { c.ink });
}

/// A course from least to most with a peg on it.
pub fn slider(s: &mut Stage, id: &str, r: Rect, k: f32, name: &str) {
    let c = s.c;
    let t = s.spot(id, Kind::Slider, r, name, format!("{k:.3}"));
    let y = r.y + r.h / 2;
    let at = r.x + ((r.w - 12) as f32 * k.clamp(0.0, 1.0)) as i32;
    (0..r.w / 8).for_each(|i| s.p.rect(r.x + i * 8, y - 3, 6, 6, if r.x + i * 8 < at + 6 { c.ink } else { mix(c.card, c.shade, 0.75) }));
    s.p.plate(Rect::new(even(at), y - 9, 12, 18), if t.over || t.down { c.red } else { c.card }, c.line);
}

/// One of the rows of a form, by its description: a field, a choice, a number to step, a way to slide, a switch, a button.
pub fn option(s: &mut Stage, f: &told::Row, at: Rect, label: i32) {
    let c = s.c;
    let (x, y, w) = (at.x + label, at.y, at.w - label);
    if f.kind == "words" {
        s.spot(format!("words:{}", f.id), Kind::Text, Rect::new(at.x, y, at.w, 28), f.name.clone(), "");
        let words = s.fit(&f.name, at.w, 1);
        s.say(&words, at.x, y + 10, c.ink, 1);
        return;
    }
    if f.kind == "switch" {
        // name and switch belong together: either can be struck
        s.spot(format!("flip:{}", f.id), Kind::Switch, Rect::new(at.x, y, at.w, 28), f.name.clone(), if f.at == 1 { "1" } else { "0" });
        let name = s.fit(&f.name, at.w - 46, 1);
        s.say(&name, at.x, y + 8, if f.off { c.mute } else { c.ink }, 1);
        toggle(s, &format!("flip:{}", f.id), at.x + at.w - 38, y + 4, f.at == 1, &f.name);
        return;
    }
    let name = s.fit(&f.name, label - 8, 1);
    s.say(&name, at.x, y + 8, c.mute, 1);
    match f.kind.as_str() {
        "pick" => {
            let n = f.words.len().max(1) as i32;
            s.p.plate(Rect::new(x, y, w, 28), c.card, c.line);
            let each = (w - 4) / n;
            for (k, word) in (0..).zip(&f.words) {
                let r = Rect::new(x + 2 + k * each, y + 2, each, 24);
                let on = k == f.at as i32;
                let t = s.spot(format!("pick:{}:{k}", f.id), Kind::Button, r, format!("{} {word}", f.name), if on { "1" } else { "" });
                if on { s.p.rect(r.x + 2, r.y + 2, r.w - 4, r.h - 4, c.ink); }
                s.say_in(word, Rect { y: r.y + 1, ..r }, if on { c.card } else if t.over { c.red_pen } else { c.ink }, 1);
            }
        }
        "choose" | "step" => {
            let wide = if f.kind == "choose" { w } else { 144.min(w) };
            for (id, mark, x) in [("-1", "‹", x), ("1", "›", x + wide - 30)] {
                let mark = if f.kind == "choose" { mark } else if id == "1" { "+" } else { "-" };
                button(s, &format!("step:{}:{id}", f.id), Rect::new(x, y, 30, 28), mark, false);
            }
            let word = if f.kind == "choose" { f.words.get(f.at).cloned().unwrap_or_default() } else { f.value.clone() };
            let r = Rect::new(x + 32, y, wide - 64, 28);
            if f.kind == "choose" {
                s.p.plate(r, c.card, c.line);
                let t = s.spot(format!("menu:{}", f.id), Kind::Button, r, f.name.clone(), word.clone());
                s.say_in(&word, Rect { y: y + 1, ..r }, if t.over { c.red_pen } else { c.ink }, 1);
            } else {
                s.say_in(&word, Rect { y: y + 1, ..r }, c.ink, 1);
            }
        }
        "slide" => {
            s.t.write_to(&mut s.p, &f.value, at.x + at.w, y + 8, c.red_pen, 1);
            slider(s, &format!("slide:{}", f.id), Rect::new(x, y + 2, w - 64, 24), f.part, &f.name);
        }
        "act" => {
            let wide = (s.t.width(&f.value, 1) + 32).min(w);
            button(s, &format!("do:{}", f.id), Rect::new(x, y, wide, 28), &f.value, false);
        }
        _ => field(s, &format!("text:{}", f.id), Rect::new(x, y, w, 28), &f.name, &f.hint),
    }
}

pub fn form(s: &mut Stage, rows: &[told::Row], at: Rect, label: i32) {
    for (i, f) in (0..).zip(rows) { option(s, f, Rect::new(at.x, at.y + i * 36, at.w, 28), label); }
}

/// A sheet to be filled in, over everything; it scrolls where the window is too low for all of it.
pub fn sheet(s: &mut Stage, now: &mut Now) {
    let f = &now.told.form;
    if f.title.is_empty() { return; }
    let c = s.c;
    s.spots.clear();
    s.spot("no", Kind::Button, Rect::new(0, 0, s.p.w, s.p.h), "取消", "");
    veil(s);
    let n = f.rows.len() as i32;
    let show = n.min((s.p.h - 180) / 36);
    let high = 136 + show * 36;
    let r = Rect::new(even((s.p.w - 540) / 2), even((s.p.h - high) / 2), 540, high);
    s.spot("paper", Kind::Text, r, f.title.clone(), f.note.clone());
    Ui { p: &mut s.p, t: s.t, c }.card(r);
    s.say(&f.title, r.x + 24, r.y + 18, c.ink, 2);
    let left = r.w - 60 - s.t.width(&f.title, 2);
    let note = s.fit(&f.note, left, 1);
    s.t.write_to(&mut s.p, &note, r.x + r.w - 24, r.y + 30, if f.bad { c.red_pen } else { c.mute }, 1);
    s.p.rule(r.x + 24, r.y + 52, r.w - 48, c.shade);
    list(s, now, "form", Rect::new(r.x + 24, r.y + 66, r.w - 52, show * 36), 36, n as usize, |s, now, i, at| option(s, &now.told.form.rows[i], Rect { h: 28, w: at.w - 4, ..at }, 116));
    let y = r.y + r.h - 50;
    if f.instant {
        button(s, "no", Rect::new(r.x + r.w - 116, y, 92, 34), "好了", true);
    } else {
        button(s, "yes:form", Rect::new(r.x + r.w - 116, y, 92, 34), "儲存", true);
        button(s, "no", Rect::new(r.x + r.w - 206, y, 80, 34), "取消", false);
    }
    if !f.drop.is_empty() { button(s, &f.drop, Rect::new(r.x + 24, y, 80, 34), "刪除", false); }
}

/// A board with a point at one end.
fn arm(s: &mut Stage, id: &str, r: Rect, word: &str, left: bool, here: bool) {
    let w = wood(s.c.night);
    let t = s.spot(id, Kind::Button, Rect::new(r.x - 8, r.y - 2, r.w + 16, r.h + 4), word, "");
    let r = Rect { x: r.x + if t.over { if left { -2 } else { 2 } } else { 0 }, y: r.y + if t.down { 2 } else { 0 }, ..r };
    s.p.slab(r, w.c);
    for j in (0..r.h).step_by(2) {
        let long = even(10 - (j + 1 - r.h / 2).abs() * 10 / (r.h / 2) + 2);
        let (x, inner) = if left { (r.x + 2 - long, r.x + 4 - long) } else { (r.x + r.w - 2, r.x + r.w - 2) };
        s.p.rect(x, r.y + j, long, 2, w.c[3]);
        if j > 0 && j < r.h - 2 { s.p.rect(inner, r.y + j, (long - 2).max(2), 2, w.c[0]); }
    }
    let c = if here || t.over { w.red } else { w.ink };
    s.say_in(word, r, c, 1);
}

/// Every way, on one tall post before the scene.
pub fn ways(s: &mut Stage, here: &str) {
    s.spots.clear();
    s.spot("shut", Kind::Button, Rect::new(0, 0, s.p.w, s.p.h), "關閉", "");
    veil(s);
    let n = Place::WALK.len() as i32;
    let (x, y) = (even(s.p.w / 2), even(s.p.h / 2 - n * 19));
    let w = wood(s.c.night).c;
    s.p.rect(x - 5, y - 20, 10, s.p.h - y + 20, w[3]);
    s.p.rect(x - 3, y - 20, 4, s.p.h - y + 20, w[0]);
    s.p.rect(x - 9, y - 26, 18, 6, w[3]);
    for (i, (_, id, word)) in (0..).zip(Place::WALK) {
        let left = i % 2 == 1;
        let r = Rect::new(if left { x - 118 } else { x - 14 }, y + i * 38, 132, 30);
        arm(s, &format!("go:{id}"), r, word, left, *id == *here);
        let c = wood(s.c.night);
        let k = format!("\u{2318}{}", i + 1);
        if left { s.say(&k, r.x + 8, r.y + 8, c.small, 1); } else { s.t.write_to(&mut s.p, &k, r.x + r.w - 8, r.y + 8, c.small, 1); }
    }
}

/// The light goes down on the scene behind what is laid over it.
pub fn veil(s: &mut Stage) {
    let [r, g, b] = if s.c.night { [118, 124, 140] } else { [128, 126, 132] };
    for c in &mut s.p.px {
        let f = |s: u32, k: u32| ((*c >> s & 255) * k >> 8) << s;
        *c = *c & 0xff00_0000 | f(0, r) | f(8, g) | f(16, b);
    }
}

/// Something the host wants said, on a strip of paper; it can be put away.
pub fn note(s: &mut Stage, word: &str, bad: bool, undo: bool) {
    if word.is_empty() { return; }
    let c = s.c;
    let more = if undo { 76 } else { 0 };
    let word = s.fit(word, s.p.w - 160 - more, 1);
    let r = Rect::new(even((s.p.w - s.t.width(&word, 1) - 60 - more) / 2), 36, even(s.t.width(&word, 1) + 60 + more), 30);
    s.spot("hush", Kind::Button, r, "知道了", word.clone());
    Ui { p: &mut s.p, t: s.t, c }.card(r);
    s.p.rect(r.x + 8, r.y + 9, 4, 12, if bad { c.red } else { c.green });
    s.say(&word, r.x + 20, r.y + 8, c.ink, 1);
    s.p.sprite(&CROSS, r.x + r.w - 20, r.y + 10, 2, &[(b'a', c.mute)]);
    if undo { button(s, "undo", Rect::new(r.x + r.w - 98, r.y + 3, 66, 24), "放回去", false); }
}

pub const CROSS: [&str; 5] = ["a...a", ".a.a.", "..a..", ".a.a.", "a...a"];

/// A question before something that cannot simply be taken back.
pub fn question(s: &mut Stage, q: &Question) {
    if q.title.is_empty() { return; }
    let c = s.c;
    s.spots.clear();
    s.spot("no", Kind::Button, Rect::new(0, 0, s.p.w, s.p.h), "取消", "");
    veil(s);
    let wide = even((s.t.width(&q.title, 2) + 56).max(q.lines.iter().map(|l| s.t.width(l, 1)).max().unwrap_or(0) + 56).max(340).min(620).min(s.p.w - 40));
    let high = 116 + q.lines.len() as i32 * 20;
    let r = Rect::new(even((s.p.w - wide) / 2), even((s.p.h - high) / 2), wide, even(high));
    s.spot("paper", Kind::Text, r, q.title.clone(), q.lines.join("，"));
    // paper held by a nail
    Ui { p: &mut s.p, t: s.t, c }.card(r);
    s.p.rect(r.x + r.w / 2 - 4, r.y - 4, 8, 8, c.line);
    s.p.rect(r.x + r.w / 2 - 2, r.y - 2, 4, 4, c.red);
    let title = s.fit(&q.title, r.w - 48, 2);
    s.say(&title, r.x + 26, r.y + 20, c.ink, 2);
    for (i, l) in (0..).zip(&q.lines) {
        let l = s.fit(l, r.w - 52, 1);
        s.say(&l, r.x + 26, r.y + 56 + i * 20, c.mute, 1);
    }
    let mut x = r.x + r.w - 22;
    for (i, a) in q.answers.iter().enumerate() {
        let w = even(s.t.width(&a.word, 1) + 36);
        x -= w;
        button(s, &a.id, Rect::new(x, r.y + r.h - 50, w, 34), &a.word, i == 0);
        x -= 10;
    }
}

/// A lantern that hangs or stands.
pub fn lantern(p: &mut zijing_kit::Sheet, x: i32, y: i32, lit: bool) {
    p.rect(x + 4, y - 4, 4, 4, 0x3A_36_3C);
    p.rect(x, y, 12, 16, 0x3A_36_3C);
    p.rect(x + 2, y + 3, 8, 10, if lit { 0xFF_DD_8E } else { 0xDD_E8_E4 });
    if lit { p.rect(x + 4, y + 6, 4, 6, 0xFF_F6_D8); }
}

/// The icon of a program in dots, 32 points a side (or 16 dots of `k`); a plain tile with its first letter where there is none.
pub fn icon(s: &mut Stage, now: &Now, key: &str, name: &str, x: i32, y: i32, k: i32) {
    if let Some(px) = now.desk.icons.get(key) {
        for (i, c) in (0..).zip(px).filter(|(_, c)| **c >> 24 > 110) {
            s.p.rect(x + i % 16 * k, y + i / 16 * k, k, k, *c >> 16 & 255 | *c & 0xff00 | (*c & 255) << 16);
        }
        return;
    }
    let c = [0x5E_96_C2, 0xC4_40_2A, 0x7F_A9_6F, 0xB8_7A_2A, 0x7C_5A_8E][name.bytes().fold(3_usize, |h, b| h * 31 % 9973 + b as usize) % 5];
    s.p.plate(Rect::new(x + k, y + k, 14 * k, 14 * k), c, mix(c, 0, 0.5));
    let first: String = name.chars().next().into_iter().collect();
    s.say_in(&first, Rect::new(x, y + 1, 16 * k, 16 * k), 0xFB_F3_DF, if k > 2 { 2 } else { 1 });
}

/// A text in lines that `fits`. A word in Latin letters stays whole, and no line begins with what closes the one before.
pub fn lines(text: &str, mut fits: impl FnMut(&str) -> bool) -> Vec<&str> {
    let word = |c: char| c.is_ascii_graphic() && !"()[]".contains(c);
    let closes = |c: char| "，。、；：！？」』）】》…·".contains(c);
    let mut out = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let ends = rest.char_indices().skip(1).map(|(i, _)| i).chain([rest.len()]);
        let most = ends.take_while(|&n| fits(&rest[..n])).last().unwrap_or_else(|| rest.chars().next().map_or(0, char::len_utf8));
        let good = |n: usize| {
            let (before, after) = (rest[..n].chars().next_back(), rest[n..].chars().next());
            match (before, after) { (Some(a), Some(b)) => !(word(a) && word(b)) && !closes(b), _ => true }
        };
        // a word longer than a line is cut after all
        let n = rest[..most].char_indices().map(|(i, _)| i).chain([most]).rev().find(|&n| n > 0 && good(n)).unwrap_or(most);
        out.push(rest[..n].trim_end());
        rest = rest[n..].trim_start();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::lines;

    #[test]
    fn a_word_stays_whole_and_no_line_begins_with_a_closing_mark() {
        let wide = |n: usize| move |t: &str| t.chars().map(|c| if c.is_ascii() { 1 } else { 2 }).sum::<usize>() <= n;
        assert_eq!(lines("先打開「匯出至 BigQuery」。", wide(18)), ["先打開「匯出至", "BigQuery」。"]);
        assert_eq!(lines("一二三四。五", wide(8)), ["一二三", "四。五"]);
        assert_eq!(lines("abcdefghij", wide(4)), ["abcd", "efgh", "ij"]);
        assert!(lines("", wide(4)).is_empty());
    }
}
