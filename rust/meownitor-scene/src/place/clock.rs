//! Under the menu bar: a weather house on the wall. In its window hangs one course, chosen by the person; one cat comes out while it
//! is calm, the other with an umbrella when it is not. Below, whatever else they want to see, by name and figure.

use crate::art::*;
use crate::chart::{course, peak, split, Plot};
use crate::props::{button, lantern, plank, wood};
use crate::told::Told;
use crate::unit::{round_top, say};
use crate::{Now, Wear};
use meowpuut_vista::cats::{Act, Hat, Hold};
use meowpuut_vista::dots::hash;
use zijing_kit::stage::{Kind, Stage};
use zijing_kit::{mix, Rect};

pub const WIDE: i32 = 336;
/// The foot of the house.
const LEDGE: i32 = 294;

/// At most this many of the things the person chose.
const FACTS: usize = 8;

/// How high they stand together: one that has more to say has a second line.
fn facts(told: &Told) -> i32 {
    told.clock.facts.iter().take(FACTS).map(|f| if f.more.is_empty() { 24 } else { 42 }).sum()
}

pub fn size(told: &Told) -> (i32, i32) {
    let top = if told.mood.alarm.is_some() { 34 } else { 0 };
    let n = told.programs.rows.len().min(5) as i32;
    (WIDE, top + LEDGE + 30 + facts(told) + 10 + if n > 0 { n * 24 + 22 } else { 0 } + 54)
}

pub fn paint(s: &mut Stage, now: &mut Now) {
    let (w, h) = (s.p.w, s.p.h);
    let told = now.told;
    let (m, c0) = (&told.mood, &told.clock.course);
    let hot = m.alarm.is_some() || m.busy > 0.85;
    let top = if m.alarm.is_some() { 34 } else { 0 };
    // the wall of a room, its paper with a small figure
    s.p.dots(0, 0, w, h, |x, y| {
        let (i, j) = (x.rem_euclid(28), (y + x / 28 * 14).rem_euclid(28));
        Some(if x % 56 < 2 { 0xE4_D8_BE } else if (i == 14 && (10..18).contains(&j)) || (j == 14 && (10..18).contains(&i)) { 0xD8_C4_A2 } else { 0xF0_E7_D3 })
    });
    let r = Rect::new(26, top + 74, w - 52, LEDGE - 68);
    s.p.screen(Rect::new(r.x + 8, r.y + 8, r.w + 4, r.h + 4), 0x9A_86_6C, |_, _| 0.5);
    boards(&mut s.p, r, 14, true, WALNUT);
    // the roof
    s.p.dots(4, top + 10, w - 4, top + 96, |x, y| {
        let k = y - top - 10;
        let d = (x + 1 - w / 2).abs();
        let (out, inn) = (14 + k * 2, k * 2 - 34);
        if d > out || (d < inn && k > 16) { return None; }
        let row = (k + d / 2) / 8;
        Some(if d > out - 3 || d < inn + 3 && k > 16 { TILE[3] } else if (k + d / 2) % 8 < 2 || (d + row * 6) % 14 < 2 { TILE[2] } else if hash((d + row * 6) / 14, row, 5) < 0.25 { TILE[1] } else { TILE[0] })
    });
    s.p.dots(r.x, top + 44, r.x + r.w, top + 76, |x, y| { let k = y - top - 10; ((x + 1 - w / 2).abs() < k * 2 - 34).then(|| if (x - r.x) % 14 < 2 { WALNUT[3] } else if (x - r.x) % 14 < 4 { WALNUT[1] } else { WALNUT[0] }) });
    s.p.slab(Rect::new(w / 2 - 6, top + 2, 12, 16), [GOLD, 0xFB_E2_94, 0xC0_8A_2C, 0x7A_54_20]);
    // the window
    let g = Rect::new(r.x + 14, top + 108, r.w - 28, 104);
    s.p.slab(Rect::new(g.x - 6, g.y - 6, g.w + 12, g.h + 12), [0xF0_E4_CC, 0xFF_FA_EC, 0xD2_C2_A2, LINE]);
    // two doors, a balcony before them
    let ledge = top + LEDGE;
    for (x, open) in [(r.x + 44, !hot), (r.x + r.w - 44, hot)] {
        s.p.oval(x, ledge - 34, 25, 25, |_, j, d| (j < ledge - 32).then_some(if d > 0.86 { WALNUT[3] } else { 0x3A_2A_2A }));
        s.p.rect(x - 25, ledge - 34, 50, 34, WALNUT[3]);
        s.p.rect(x - 22, ledge - 34, 44, 34, 0x3A_2A_2A);
        if !open { s.p.dots(x - 22, ledge - 58, x + 22, ledge, |i, j| (((i + 1 - x) as f32 / 22.0).powi(2) + ((j - ledge + 34).min(0) as f32 / 22.0).powi(2) < 1.0).then(|| if (i - x) % 10 == 0 { SLATE[2] } else { SLATE[0] })); s.p.rect(x + 12, ledge - 28, 4, 4, GOLD); }
    }
    s.p.slab(Rect::new(r.x - 12, ledge, r.w + 24, 12), OAK);
    for x in (r.x - 6..r.x + r.w + 8).step_by(18) { s.p.rect(x, ledge + 12, 6, 6, OAK[3]); s.p.rect(x + 2, ledge + 12, 2, 4, OAK[0]); }
    if hot {
        cat(&mut s.p, MIMI, Act::Stand, (r.x + r.w - 46, ledge), now.t, true, Wear { hold: Some(Hold::Umbrella), ..Wear::default() }, false);
    } else {
        cat(&mut s.p, MOMO, if m.busy < 0.12 { Act::Sleep } else { Act::Sit }, (r.x + 46, ledge), now.t, false, Wear { hat: Some(Hat::Straw), ..Wear::default() }, false);
    }
    night(&mut s.p, now.night, &[Lamp { flat: 0.8, ..Lamp::new(w / 2, top + 210, 250) }]);
    for x in [r.x + 2, r.x + r.w - 14] { lantern(&mut s.p, x, top + 236, now.night); }

    let (c, k, taste) = (wood(s.c.night), s.c, told.clock.taste);
    // the figure in the gable, its course in the window
    let word = c0.value.map_or("—".into(), |v| say(&c0.unit, v, taste));
    let b = Rect::new(w / 2 - 62, top + 50, 124, 46);
    let t = s.spot("go:view", Kind::Button, b, c0.name.clone(), word.clone());
    plank(s, b);
    let big = (1..=3).rev().find(|n| s.t.width(&word, *n) <= b.w - 14).unwrap_or(1);
    s.say_in(&word, Rect { y: b.y - 2, ..b }, if c0.alarm || t.over { c.red } else { c.ink }, big);
    s.p.rect(g.x, g.y, g.w, g.h, k.card);
    let e = s.say(&c0.name, g.x + 8, g.y + 6, k.ink, 1);
    let tell = |v: f32| say(&c0.unit, v, taste);
    s.say(&peak(&c0.course).map_or(String::new(), |v| format!("最高 {}", tell(v))), e + 10, g.y + 6, k.mute, 1);
    let least = c0.least.unwrap_or(0.0);
    let most = c0.most.unwrap_or_else(|| round_top(&c0.unit, c0.course.iter().flatten().copied().fold(least, f32::max), taste));
    course(s, Rect::new(g.x + 8, g.y + 24, g.w - 12, g.h - 30), &Plot { id: "plot:clock", name: &c0.name, of: &c0.course, most, least, ink: k.blue, say: &tell, step: told.clock.step, limits: &c0.limits, hours: true });
    let b = Rect::new(w / 2 - 44, ledge - 46, 88, 32);
    let t = s.spot("go:line", Kind::Button, b, "選要看什麼", "");
    plank(s, b);
    s.say_in("自己選", b, if t.over { c.red } else { c.ink }, 1);

    let mut y = ledge + 22;
    let paper = |s: &mut Stage, y: i32, high: i32| {
        let r = Rect::new(18, y, w - 36, high);
        s.p.rect(r.x + 2, r.y + r.h, r.w, 2, mix(k.paper, k.shade, 0.8));
        s.p.plate(r, k.card, k.line);
        r
    };
    if facts(told) > 0 {
        let r = paper(s, y, facts(told) + 10);
        y = r.y + 10;
        for f in told.clock.facts.iter().take(FACTS) {
            let figure = f.value.map_or("—".into(), |v| say(&f.unit, v, taste));
            let said = if f.note.is_empty() { figure.clone() } else { format!("{figure} {}", f.note) };
            s.spot(format!("fact:{}", f.id), Kind::Text, Rect::new(r.x, y - 5, r.w, if f.more.is_empty() { 24 } else { 42 }), f.name.clone(), format!("{said} {}", f.more).trim_end().to_owned());
            let name = s.fit(&f.name, 88, 1);
            s.say(&name, r.x + 12, y, k.ink, 1);
            let ink = if f.alarm { k.red } else { k.blue };
            // a share or a scale with two ends has a bar, the rest is told by its figure
            let part = if f.whole > 0.0 { Some(f.parts.iter().map(|p| p.value).sum::<f32>() / f.whole) } else { f.most.zip(f.value).filter(|_| f.unit == "percent").map(|(m, v)| v / m) };
            if let Some(p) = part { split(s, Rect::new(r.x + 106, y - 1, 84, 16), &[(p, ink)]); }
            let room = if part.is_some() { r.w - 204 } else { r.w - 118 };
            let said = if s.t.width(&said, 1) > room { s.fit(&figure, room, 1) } else { said };
            s.t.write_to(&mut s.p, &said, r.x + r.w - 12, y, if f.alarm { k.red_pen } else { k.ink }, 1);
            if !f.more.is_empty() {
                let more = s.fit(&f.more, r.w - 24, 1);
                s.t.write_to(&mut s.p, &more, r.x + r.w - 12, y + 18, k.mute, 1);
                y += 18;
            }
            y += 24;
        }
        y = r.y + r.h + 10;
    }
    let n = told.programs.rows.len().min(5) as i32;
    if n > 0 {
        let r = paper(s, y, n * 24 + 12);
        let top = told.programs.rows.iter().fold(1.0_f32, |m, g| m.max(g.cpu));
        for (i, g) in (0..n).zip(&told.programs.rows) {
            let q = Rect::new(r.x + 2, r.y + 6 + i * 24, r.w - 4, 24);
            let t = s.spot(format!("kill:{}", g.id), Kind::Button, q, format!("結束 {}", g.name), format!("{:.0}%", g.cpu));
            let y = q.y + 5;
            if i > 0 { s.p.rule(r.x + 12, q.y - 1, r.w - 24, k.shade); }
            let word = if t.over { "結束".into() } else { format!("{:.0}%", g.cpu) };
            s.t.write_to(&mut s.p, &word, r.x + r.w - 12, y, if t.over || g.cpu >= 50.0 { k.red_pen } else { k.ink }, 1);
            let name = s.fit(&g.name, 146, 1);
            s.say(&name, r.x + 12, y, if t.over { k.red_pen } else { k.ink }, 1);
            s.p.rect(r.x + 166, y + 2, even((g.cpu / top * 74.0) as i32).max(2), 8, k.blue);
        }
        y = r.y + r.h + 10;
    }
    button(s, "go:view", Rect::new(18, y, 116, 36), "打開", true);
    button(s, "island:open", Rect::new(142, y, 88, 36), "懸浮列", false);
    button(s, "quit", Rect::new(238, y, w - 256, 36), "結束", false);

    if let Some(a) = &m.alarm {
        let r = Rect::new(8, 6, w - 16, 28);
        s.p.plate(r, k.red, k.line);
        let word = s.fit(&a.title, r.w - 40, 1);
        s.say(&word, r.x + 12, r.y + 7, k.on_red, 1);
        s.spot("hush:alarm", Kind::Button, r, "知道了", a.title.clone());
        s.p.sprite(&crate::props::CROSS, r.x + r.w - 20, r.y + 9, 2, &[(b'a', k.on_red)]);
    }
    now.desk.beat = 250;
}
