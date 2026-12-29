//! Dock: a small station. What is pinned to the Dock stands on the rails, a wagon for each, in its order; the levers of the signal
//! box set how the Dock behaves, and the train leaves when it is all set.

use super::field::tail;
use super::store::keep_box;
use super::things::wheel;
use crate::art::*;
use crate::props::{back_hung, button, icon, lantern, plank, slider, slip, wood};
use crate::told::Wagon;
use crate::{Now, Wear};
use meowpuut_vista::cats::{Act, Hat, Hold};
use meowpuut_vista::dots::hash;
use zijing_kit::stage::{Kind, Stage};
use zijing_kit::{Ink, Rect, Sheet};

const LONG: i32 = 82;

pub fn paint(s: &mut Stage, now: &mut Now) {
    let (w, h) = (s.p.w, s.p.h);
    let told = now.told;
    let d = &told.station;
    let rail = even((h * 47 / 100).max(h - 430));
    let edge = rail + 26;
    let a = air(now.night);
    sky(&mut s.p, &a, rail, now.night);
    let sun = w * 3 / 10;
    disc(&mut s.p, sun, 122, 22, now.night, false);
    for (i, x, y, long) in [(3, 8, 140, 90), (5, 44, 118, 130), (6, 78, 150, 100)] { cloud(&mut s.p, w * x / 100, y, long, i, a.cloud); }
    range(&mut s.p, 0, w, rail - 40, sun, a.far, a.mark, 31, |x| rail - 104 - ((x as f32 * 0.008).sin() * 34.0 + (x as f32 * 0.023).sin() * 14.0) as i32);
    range(&mut s.p, 0, w, rail - 12, sun, a.near, a.mark, 32, |x| rail - 64 - ((x as f32 * 0.013 + 2.0).sin() * 16.0) as i32);
    keep_box(&mut s.p, Rect::new(0, 0, w, rail - 12));
    lawn(&mut s.p, Rect::new(0, rail - 14, w, 44), 9);
    for i in 0..w / 90 + 1 { bush(&mut s.p, i * 90 + (hash(i, 2, 2) * 50.0) as i32, rail - 8, 12 + i % 3 * 3, if i % 2 == 0 { PINE } else { LEAF }); }
    // ballast, sleepers, the rail
    s.p.dots(0, rail + 2, w, edge, |x, y| Some(match (hash(x >> 1, y >> 1, 4) * 5.0) as i32 { 0 => 0x7E_76_70, 1 => 0xAA_A2_98, 2 => 0x9A_90_86, _ => 0x8C_82_7A }));
    for x in (0..w).step_by(22) { s.p.rect(x, rail + 4, 12, 8, WALNUT[2]); s.p.rect(x, rail + 4, 12, 2, WALNUT[0]); }
    s.p.rect(0, rail, w, 4, 0x5C_58_60);
    s.p.rect(0, rail, w, 2, 0xC4_C0_C8);
    // the platform
    boards_stone(&mut s.p, Rect::new(0, edge, w, h - edge));

    // the train
    let at = Rect::new(0, rail - 96, w, 100);
    let n = d.wagons.len() as i32;
    let long = 150 + n * LONG + 40;
    let most = (long - w).max(0);
    let gone = now.desk.scroll.get("wagons").copied().unwrap_or(0).clamp(0, most) & !1;
    now.desk.scroll.insert("wagons".into(), gone);
    engine(&mut s.p, 26 - gone, rail, now.t);
    let first = ((gone - 150) / LONG).max(0);
    for i in first..(first + w / LONG + 3).min(n) {
        let g = &d.wagons[i as usize];
        flat(&mut s.p, 150 + i * LONG - gone, rail, g, i);
    }
    // the roof over the platform, on iron posts
    for x in (70..w).step_by(250) { post(&mut s.p, x, 84, edge + 12); }
    canopy(&mut s.p, w);
    let deep = (h - edge - 78).min(206);
    let box_ = Rect::new(36, h - deep - 22, w - 72, deep);
    cat(&mut s.p, MOMO, if d.changed { Act::Wave } else { Act::Stand }, (w - 70, box_.y), now.t, true, Wear { hat: Some(Hat::Cap), hold: Some(Hold::Flag), ..Wear::default() }, now.night);
    if box_.y - edge > 120 { bench(&mut s.p, w / 2 - 44, box_.y - 16); }
    cat(&mut s.p, MIMI, Act::Loaf, if box_.y - edge > 120 { (w / 2, box_.y - 36) } else { (92, box_.y) }, now.t + 0.7, false, Wear::default(), now.night);
    let lamps: Vec<Lamp> = (0..).map(|i| 195 + i * 250).take_while(|x| *x < w + 60).map(|x| Lamp { flat: 0.95, power: 0.9, ..Lamp::new(x, 110, 330) }).collect();
    night(&mut s.p, now.night, &lamps);
    for l in lamps.iter().filter(|l| l.x < w - 200) { lantern(&mut s.p, l.x - 6, 88, now.night); }

    // what the wagons carry
    s.spot("over:wagons", Kind::Scroll, at, "", format!("{gone}/{most}"));
    for i in first..(first + w / LONG + 3).min(n) {
        let (g, x) = (&d.wagons[i as usize], 150 + i * LONG - gone);
        let q = Rect::new(x, rail - 96, LONG - 4, 100);
        let t = s.spot(format!("wagon:{}", g.id), Kind::Button, q, g.name.clone(), if g.broken { "找不到" } else { "" });
        if g.spacer { continue; }
        let up = if t.over || d.picked == g.id { 6 } else { 0 };
        if g.broken {
            s.p.plate(Rect::new(x + 20, rail - 60 - up, 32, 32), s.c.red, s.c.line);
            s.say_in("?", Rect::new(x + 20, rail - 60 - up, 32, 32), s.c.on_red, 2);
        } else {
            icon(s, now, &g.path, &g.name, x + 20, rail - 60 - up, 2);
        }
    }
    for i in first..(first + w / LONG + 3).min(n) {
        let (g, x) = (&d.wagons[i as usize], 150 + i * LONG - gone);
        if g.spacer { continue; }
        let on = d.picked == g.id;
        let c = s.c;
        let r = Rect::new(x - 1, edge + 4, LONG - 4, 20);
        s.p.plate(r, if on { c.ink } else { c.card }, c.line);
        s.say_in(&g.name, r.inset(3), if on { c.card } else if g.broken { c.red_pen } else { c.ink }, 1);
    }
    if most > 0 {
        let r = Rect::new(150, edge + 32, w - 300, 14);
        let c = s.c;
        let t = s.spot("roll:wagons", Kind::Slider, r, "捲動", format!("{:.2}", gone as f32 / most as f32));
        let thumb = (r.w * w / long).max(40);
        (0..r.w / 8).for_each(|i| s.p.rect(r.x + i * 8, r.y + 6, 4, 2, c.line));
        s.p.plate(Rect::new(even(r.x + (r.w - thumb) * gone / most), r.y + 1, even(thumb), 12), if t.over { c.red } else { c.card }, c.line);
    }

    let c = wood(s.c.night);
    let b = Rect::new(36, 78, 96, 44);
    for x in [b.x + 16, b.x + b.w - 18] { s.p.rect(x, 58, 2, 22, c.c[3]); }
    plank(s, b);
    s.say("Dock", b.x + 18, b.y + 9, c.ink, 2);
    back_hung(s, w - 176, 84, 60);
    levers(s, now, box_);
    let lost = d.wagons.iter().filter(|g| g.broken).count();
    if lost > 0 {
        let word = format!("清掉失效 {lost} 個");
        let wide = even(s.t.width(&word, 1) + 32);
        button(s, "dock:broken", Rect::new(b.x + b.w + 16, 84, wide, 32), &word, false);
    }
    if let Some(g) = d.wagons.iter().find(|g| g.id == d.picked) {
        let i = d.wagons.iter().position(|q| q.id == g.id).unwrap_or(0) as i32;
        let path = tail(s, &g.path, 300);
        let r = slip(s, (150 + i * LONG - gone - 60, rail - 236), &g.name, &[(path, String::new(), None)], 0);
        // the slip has said it is shut by a stroke beside it; here that puts the wagon back in line
        if let Some(q) = s.spots.iter_mut().rev().find(|q| q.id == "shut") { q.id = "wagon:".into(); }
        s.spot("paper", Kind::Text, r, g.name.clone(), g.path.clone());
        button(s, "dock:out", Rect::new(r.x + r.w - 112, r.y + 6, 98, 24), "移出 Dock", true);
    }
}

/// The signal box: a lever for each thing that is on or off, a course for what has a size, and the word to go.
fn levers(s: &mut Stage, now: &Now, r: Rect) {
    let (d, c, k) = (&now.told.station, wood(s.c.night), s.c);
    s.p.slab(r, c.c);
    s.p.rect(r.x + 6, r.y + 6, r.w - 12, 2, c.c[2]);
    let frame = Rect::new(r.x + 20, r.y + 22, r.w - 346, 118.min(r.h - 40));
    let all: Vec<_> = d.options.iter().filter(|o| o.kind == "switch").collect();
    let each = (frame.w / all.len().max(1) as i32).min(96);
    s.p.plate(Rect::new(frame.x, frame.y + 62, frame.w, 18), if s.c.night { 0x2A_2A_44 } else { 0x5C_58_60 }, k.line);
    for (i, o) in (0..).zip(&all) {
        let x = frame.x + i * each + each / 2;
        let on = o.at == 1;
        let t = s.spot(format!("flip:{}", o.id), Kind::Switch, Rect::new(x - each / 2, frame.y, each, frame.h), o.name.clone(), if on { "1" } else { "0" });
        let lean = if t.down { 0 } else if on { 14 } else { -14 };
        s.p.rect(x - 8, frame.y + 66, 18, 10, 0x1E_1C_24);
        s.p.seg((x, frame.y + 70), (x + lean, frame.y + 22), 4, if o.off { 0x9A_94_9C } else { 0xD4_D0_D8 });
        s.p.seg((x + 2, frame.y + 70), (x + lean + 2, frame.y + 22), 2, 0x7A_76_7E);
        s.p.plate(Rect::new(even(x + lean) - 6, frame.y + 6, 16, 20), if on && !o.off { k.red } else { k.card }, k.line);
        s.say_in(&o.name, Rect::new(x - each / 2, frame.y + 88, each, 18), if o.off { c.small } else if t.over { c.red } else { c.ink }, 1);
        s.say_in(if on { "開" } else { "關" }, Rect::new(x - each / 2, frame.y + 106, each, 18), if on && !o.off { c.red } else { c.small }, 1);
    }
    let y = r.y + r.h - 44;
    let ways: Vec<_> = d.options.iter().filter(|o| o.kind == "slide" && !o.off).collect();
    let wide = frame.w / ways.len().max(2) as i32;
    for (i, o) in (0..).zip(&ways) {
        let x = r.x + 20 + i * wide;
        let e = s.say(&o.name, x, y + 5, c.ink, 1);
        s.t.write_to(&mut s.p, &o.value, x + wide - 16, y + 5, c.red, 1);
        slider(s, &format!("slide:{}", o.id), Rect::new(e + 10, y - 1, x + wide - 48 - e - 10, 24), o.part, &o.name);
    }
    // tickets
    let x = r.x + r.w - 286;
    for (i, o) in (0..2).zip(&d.presets) {
        let q = Rect::new(x + i * 136, r.y + 22, 128, 54);
        let t = s.spot(format!("dock:set:{}", o.id), Kind::Button, q, o.name.clone(), "");
        let q = if t.down { Rect { y: q.y + 2, ..q } } else { q };
        s.p.plate(q, k.card, k.line);
        s.p.rect(q.x + 2, q.y + 2, 14, q.h - 4, [0x3E_78_A8, 0x4E_8B_57][i as usize]);
        for j in 0..6 { s.p.rect(q.x + 18, q.y + 6 + j * 8, 2, 4, k.shade); }
        for y in [q.y + 22, q.y + 30] { s.p.rect(q.x + q.w - 4, y, 4, 4, c.c[0]); }
        s.say_in(&o.name, Rect { x: q.x + 18, w: q.w - 20, ..q }, if t.over { k.red_pen } else { k.ink }, 1);
    }
    button(s, "dock:gap", Rect::new(x, r.y + 88, 128, 32), "加一格空白", false);
    if d.saved { button(s, "dock:undo", Rect::new(x + 136, r.y + 88, 128, 32), "還原成原本", false); }
    button(s, "dock:apply", Rect::new(x, r.y + r.h - 58, 264, 40), "套用", d.changed);
}

fn boards_stone(p: &mut Sheet, r: Rect) {
    p.dots(r.x, r.y, r.x + r.w, r.y + r.h, |x, y| {
        let d = y - r.y;
        if d < 4 { return Some(0xF0_E8_D8); }
        if d < 10 { return Some(if x % 40 < 2 { STONE[3] } else { STONE[2] }); }
        if (14..20).contains(&d) { return Some(if x % 24 < 20 { GOLD } else { 0xD8_CE_BC }); }
        let row = (d - 10) / 30;
        let u = x + row * 37;
        Some(if (d - 10) % 30 < 2 || u % 74 < 2 { 0xB4_AA_98 } else if hash(u / 74, row, 4) < 0.3 { 0xCE_C4_B2 } else if hash(x >> 1, y >> 1, 6) < 0.03 { 0xC4_BA_A8 } else { 0xD8_CE_BC })
    });
}

fn canopy(p: &mut Sheet, w: i32) {
    p.dots(0, 0, w, 64, |x, y| {
        let k = x % 24;
        let drop = if (6..18).contains(&k) { 62 } else if (2..22).contains(&k) { 58 } else { 54 };
        if y >= drop { return None; }
        Some(if y < 34 { if x % 40 < 2 { SLATE[3] } else if x % 40 < 6 { SLATE[1] } else if y % 34 < 3 { SLATE[2] } else { SLATE[0] } } else if y < 38 { LINE } else if y >= drop - 3 { LINE } else if y < 41 { 0xFF_FB_F0 } else { 0xF0_E4_CC })
    });
}

fn post(p: &mut Sheet, x: i32, y0: i32, y1: i32) {
    let c: [Ink; 4] = [0x3E_6A_62, 0x5E_8E_82, 0x2C_4E_4A, 0x1C_34_34];
    p.rect(x, y0 - 24, 8, y1 - y0 + 24, c[3]);
    p.rect(x + 2, y0 - 24, 4, y1 - y0 + 24, c[0]);
    p.rect(x + 2, y0 - 24, 2, y1 - y0 + 24, c[1]);
    p.rect(x - 4, y1 - 8, 16, 8, c[3]);
    for i in 0..9 { let k = i * 3; p.rect(x - 2 - k & !1, y0 - 24 + (9 - i) * 3 - 10 & !1, 4, 4, c[3]); p.rect(x + 6 + k & !1, y0 - 24 + (9 - i) * 3 - 10 & !1, 4, 4, c[3]); }
}

fn engine(p: &mut Sheet, x: i32, rail: i32, t: f32) {
    let k = [0x34_32_3A, 0x5E_5A_66, 0x24_22_2A, 0x16_14_1C];
    for i in 0..5 {
        let q = (t * 0.22 + i as f32 * 0.2).fract();
        let r = 5.0 + q * 15.0;
        p.oval(x + 22 + (q * 46.0) as i32, rail - 92 - (q * 58.0) as i32, r as i32 + 1, r as i32, |a, b, d| (meowpuut_vista::dots::bayer(a >> 1, b >> 1) < (1.0 - q) * (1.3 - d * 0.7)).then_some(if b > rail - 90 - (q * 58.0) as i32 { 0xD0_D4_DA } else { 0xF6_F4_EE }));
    }
    p.slab(Rect::new(x + 6, rail - 52, 74, 36), k);
    for i in 0..3 { p.rect(x + 24 + i * 18, rail - 50, 2, 32, k[2]); }
    p.slab(Rect::new(x + 14, rail - 82, 18, 32), k);
    p.slab(Rect::new(x + 10, rail - 88, 26, 8), TILE);
    p.slab(Rect::new(x + 44, rail - 62, 16, 12), [GOLD, 0xFB_E2_94, 0xC0_8A_2C, 0x7A_54_20]);
    p.slab(Rect::new(x + 76, rail - 78, 40, 62), TILE);
    p.rect(x + 70, rail - 84, 52, 8, TILE[3]);
    p.rect(x + 72, rail - 84, 48, 2, TILE[1]);
    p.rect(x + 84, rail - 68, 24, 20, LINE);
    p.rect(x + 86, rail - 66, 20, 16, 0xA9_D2_E0);
    p.rect(x, rail - 20, 118, 8, TILE[3]);
    p.dots(x - 12, rail - 20, x + 4, rail, |i, j| (i - x + 12 >= (rail - j) * 3 / 4 - 2).then_some(if (i + j) % 6 < 2 { k[1] } else { TILE[2] }));
    p.slab(Rect::new(x + 2, rail - 44, 8, 10), [0xFF_E8_A8, 0xFF_F8_DC, GOLD, LINE]);
    for (cx, r) in [(22, 9), (50, 13), (80, 13), (104, 9)] { big_wheel(p, x + cx, rail - r, r); }
    p.rect(x + 48, rail - 15, 36, 4, 0xC4_C0_C8);
}

fn big_wheel(p: &mut Sheet, x: i32, y: i32, r: i32) {
    p.oval(x, y, r, r, |i, j, d| Some(if d > 0.78 { 0x24_22_2A } else if d < 0.28 { 0xC4_C0_C8 } else if (i - x).abs() < 2 || (j - y).abs() < 2 { TILE[1] } else { TILE[2] }));
}

fn flat(p: &mut Sheet, x: i32, rail: i32, g: &Wagon, i: i32) {
    let c = if g.broken { [0x8C_84_84, 0xA8_A0_A0, 0x70_68_6A, 0x44_3C_40] } else { [[0x3E_78_A8, 0x6F_A2_C8, 0x2C_5A_84, 0x1E_3A_58], [0x4E_8B_57, 0x7C_B0_80, 0x38_6C_44, 0x24_48_30], [0xD2_9A_22, 0xF0_C4_5E, 0xA8_76_18, 0x6E_4C_12], TILE][i as usize % 4] };
    p.rect(x - 8, rail - 14, 10, 4, 0x3A_36_3C);
    if g.spacer {
        p.rect(x, rail - 14, LONG - 8, 4, 0x3A_36_3C);
        for k in [10, LONG - 26] { wheel(p, x + k, rail); }
        return;
    }
    p.slab(Rect::new(x, rail - 26, LONG - 8, 16), c);
    for k in [14, 34, 54] { p.rect(x + k, rail - 24, 2, 12, c[2]); }
    for k in [2, LONG - 14] { p.rect(x + k, rail - 40, 4, 16, c[3]); }
    for k in [12, LONG - 30] { big_wheel(p, x + k + 4, rail - 7, 7); }
}

fn bench(p: &mut Sheet, x: i32, foot: i32) {
    shadow(p, x + 44, foot, 52, 6);
    for k in [6, 74] { p.rect(x + k, foot - 40, 6, 40, 0x3A_36_3C); }
    for y in [foot - 40, foot - 32] { p.slab(Rect::new(x, y, 88, 8), OAK); }
    p.slab(Rect::new(x - 4, foot - 20, 96, 8), OAK);
}
