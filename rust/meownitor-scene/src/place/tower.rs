//! 提醒: inside the bell tower. Every rule is a bell; its rope comes down to a gauge, and the ring on that says how far it may go
//! before the bell is rung. Keys on the rack are what the system has allowed.

use super::store::keep_box;
use crate::art::*;
use crate::props::{back_hung, button, list, plank, toggle, wood};
use crate::told::Watch;
use crate::{Now, Wear};
use meowpuut_vista::cats::{Act, Hat};
use zijing_kit::stage::{Kind, Stage};
use zijing_kit::{Ink, Rect, Sheet};

pub fn paint(s: &mut Stage, now: &mut Now) {
    let (w, h) = (s.p.w, s.p.h);
    let told = now.told;
    let tw = &told.tower;
    let floor = h - 58;
    let side = (w * 30 / 100).clamp(292, 380);
    let bay = Rect::new(36, 60, w - side - 72, floor - 60);
    // as many bells side by side as have room; the others by turning
    let across = (bay.w / 204).max(1) as usize;
    let pages = tw.rules.len().div_ceil(across).max(1);
    let page = now.desk.page.min(pages - 1);
    let rules: Vec<_> = tw.rules.iter().skip(page * across).take(across).collect();
    let each = bay.w / across as i32;
    stones(&mut s.p, Rect::new(0, 0, w, floor), 22, [0xC8_BC_A6, 0xD8_CE_BA, 0xB6_A9_92, 0xA2_94_7E]);
    s.p.screen(Rect::new(0, 0, w, 120), 0x7E_70_62, |_, y| 0.5 - part(y, 200));
    boards(&mut s.p, Rect::new(0, floor, w, h - floor), 20, false, [0xB8_8C_66, 0xCE_A6_7E, 0x9E_74_52, 0x6A_4A_38]);
    s.p.rect(0, floor - 4, w, 4, WALNUT[3]);
    // a tall window behind each bell, the land beyond
    let a = air(now.night);
    for i in 0..across as i32 {
        let r = Rect::new(even(bay.x + i * each + each / 2 - 62), 118, 124, 196.min(floor - 370));
        arch(&mut s.p, r, &a, now.night, i);
        keep_box(&mut s.p, Rect::new(r.x, r.y - 40, r.w, r.h + 40));
        arch_frame(&mut s.p, r);
    }
    // the beam, what hangs from it, and the ropes
    s.p.slab(Rect::new(-4, 62, w - side + 4, 20), WALNUT);
    for x in (20..w - side).step_by(120) { s.p.rect(x, 66, 4, 12, 0x3A_36_3C); }
    let ringing = rules.iter().position(|r| r.ringing);
    for (i, g) in (0..).zip(&rules) {
        let x = even(bay.x + i * each + each / 2);
        let swing = if g.ringing { (now.t * 6.0).sin() } else { 0.0 };
        bell(&mut s.p, x, 82, 1.0, swing, g.on);
        let (y0, y1) = (210, floor - 222);
        for y in (y0..y1).step_by(2) {
            let u = x + even((swing * 8.0 * (1.0 - part(y - y0, y1 - y0))) as i32);
            s.p.rect(u - 2, y, 4, 2, if (y / 2) % 3 == 0 { 0x9A_7A_50 } else { 0xE8_D0_A4 });
        }
    }
    let at = (bay.x + ringing.map_or(each - 26, |i| i as i32 * each + each / 2 + 46), floor + 34);
    shadow(&mut s.p, at.0 + 4, at.1, 28, 6);
    cat(&mut s.p, MIMI, if ringing.is_some() { Act::Pull } else { Act::Sit }, at, now.t, ringing.is_some(), Wear::default(), now.night);
    // the keeper's side
    boards(&mut s.p, Rect::new(w - side, 0, side, floor), 18, true, WALNUT);
    s.p.slab(Rect::new(w - side - 6, -4, 12, floor + 6), WALNUT);
    cat(&mut s.p, MOMO, if tw.alarms.is_empty() { Act::Sleep } else { Act::Read }, (w - 84, floor + 34), now.t + 0.8, true, Wear { hat: Some(Hat::Night), ..Wear::default() }, now.night);
    let mut lamps: Vec<Lamp> = (0..across as i32).map(|i| Lamp { flat: 0.8, power: 0.7, ..Lamp::new(bay.x + i * each + each / 2, floor - 90, 220) }).collect();
    lamps.push(Lamp { flat: 0.8, ..Lamp::new(w - side / 2, 210, 380) });
    night(&mut s.p, now.night, &lamps);

    for (i, g) in (0..).zip(&rules) { rule(s, g, tw.taste, Rect::new(even(bay.x + i * each + 10), floor - 226, each - 20, 210)); }
    if rules.is_empty() {
        let r = Rect::new(even(bay.x + bay.w / 2 - 100), floor - 160, 200, 60);
        let c = plank(s, r);
        s.say_in("還沒有提醒", r, c.ink, 2);
    }
    let c = wood(s.c.night);
    let b = Rect::new(84, 12, 74, 42);
    plank(s, b);
    s.say("提醒", b.x + 12, b.y + 8, c.ink, 2);
    button(s, "rule:new", Rect::new(172, 17, 104, 32), "新的提醒", true);
    if pages > 1 {
        for (to, x, word) in [(page + pages - 1, 288, "‹"), (page + 1, 366, "›")] { button(s, &format!("page:{}", to % pages), Rect::new(x, 17, 32, 32), word, false); }
        s.say_in(&format!("{} / {pages}", page + 1), Rect::new(320, 18, 46, 30), 0x1E_1C_1A, 1);
    }
    keeper(s, now, Rect::new(w - side + 20, 60, side - 40, floor - 60));
    back_hung(s, w - 176, 16, 0);
}

/// One rule on its board: what it watches, how that stands now, and the ring on the gauge that says how far it may go.
fn rule(s: &mut Stage, g: &Watch, taste: crate::unit::Taste, r: Rect) {
    let (c, k) = (wood(s.c.night), s.c);
    let tell = |v: f32| crate::unit::say(&g.unit, v, taste);
    plank(s, r);
    let said = g.value.map_or("—".into(), tell);
    s.spot(format!("gauge:{}", g.id), Kind::Text, r, g.name.clone(), said.clone());
    let name = s.fit(&g.name, r.w - 62, 1);
    s.say(&name, r.x + 14, r.y + 14, c.small, 1);
    let k2 = if s.t.width(&said, 2) > r.w - 70 { 1 } else { 2 };
    s.say(&said, r.x + 14, r.y + 30, if g.ringing { c.red } else { c.ink }, k2);
    // the gauge stands on the board, the ring slides beside it
    let tube = Rect::new(r.x + r.w - 46, r.y + 16, 14, r.h - 32);
    s.p.plate(tube.inset(-2), k.card, k.line);
    let of = |v: f32| ((v - g.least) / (g.most - g.least).max(0.001)).clamp(0.0, 1.0);
    let n = tube.h / 6;
    let full = (g.value.map_or(0.0, of) * n as f32).round() as i32;
    for j in 0..n { s.p.rect(tube.x + 2, tube.y + tube.h - 5 - j * 6, 10, 4, if j < full { if g.ringing { k.red } else { k.ink } } else { zijing_kit::mix(k.card, k.shade, 0.6) }); }
    let y = even(tube.y + tube.h - (of(g.limit) * tube.h as f32) as i32);
    let t = s.spot(format!("limit:{}", g.id), Kind::Slider, Rect::new(tube.x - 24, tube.y, 62, tube.h), format!("{}到多少才提醒", g.name), format!("{:.3}", 1.0 - of(g.limit)));
    let red = if t.over || t.down { k.red_low } else { k.red };
    s.p.rect(tube.x - 6, y - 1, tube.w + 12, 2, red);
    s.p.dots(tube.x + tube.w + 2, y - 8, tube.x + tube.w + 16, y + 8, |i, j| ((j + 1 - y).abs() <= i - tube.x - tube.w - 2).then_some(red));
    s.p.rect(tube.x + tube.w + 14, y - 8, 6, 16, red);
    let x = r.x + 14;
    let e = s.say(if g.over { "超過" } else { "低於" }, x, r.y + 72, c.small, 1);
    s.say(&tell(g.limit), e + 6, r.y + 72, c.red, 1);
    if g.seconds > 0 { s.say(&format!("連續 {} 秒", g.seconds), x, r.y + 90, c.small, 1); }
    s.say(&g.does, x, r.y + 108, c.small, 1);
    toggle(s, &format!("rule:on:{}", g.id), x, r.y + r.h - 70, g.on, &format!("{}提醒", g.name));
    button(s, &format!("rule:edit:{}", g.id), Rect::new(x, r.y + r.h - 40, 62, 28), "編輯", false);
}

/// The keeper's corner: the day-book, the rack of keys, and the shutter for the light.
fn keeper(s: &mut Stage, now: &mut Now, r: Rect) {
    let (tw, k) = (&now.told.tower, s.c);
    let keys = tw.keys.len() as i32 * 36 + 8;
    let look = Rect::new(r.x, r.y + r.h - 12 - tw.options.len() as i32 * 34, r.w, tw.options.len() as i32 * 34);
    let rack = Rect::new(r.x, look.y - keys - 14, r.w, keys);
    let book = Rect::new(r.x, r.y, r.w, rack.y - r.y - 16);
    s.p.plate(book, k.card, k.line);
    s.p.rect(book.x + 2, book.y + 2, book.w - 4, 26, k.ink);
    s.say("敲過的鐘", book.x + 14, book.y + 9, k.card, 1);
    if !tw.alarms.is_empty() {
        let t = s.spot("tower:clear", Kind::Button, Rect::new(book.x + book.w - 50, book.y + 2, 46, 26), "清掉紀錄", "");
        s.say("清掉", book.x + book.w - 40, book.y + 9, if t.over { 0xFF_AE_96 } else { k.card }, 1);
        if k.night && t.over { s.say("清掉", book.x + book.w - 40, book.y + 9, k.red, 1); }
    }
    let at = Rect::new(book.x + 12, book.y + 32, book.w - 34, book.h - 38);
    if tw.alarms.is_empty() { s.say_in("都很安靜", Rect { h: at.h.min(80), ..at }, k.mute, 1); }
    list(s, now, "alarms", at, 46, tw.alarms.len(), |s, now, i, at| {
        let a = &now.told.tower.alarms[i];
        s.spot(format!("alarm:{i}"), Kind::Text, at, a.title.clone(), a.message.clone());
        if i > 0 { s.p.rule(at.x, at.y, at.w, k.shade); }
        s.p.rect(at.x, at.y + 10, 4, 28, if a.grave { k.red } else { k.gold });
        let x = s.t.write_to(&mut s.p, &a.at, at.x + at.w - 4, at.y + 8, k.mute, 1);
        let name = s.fit(&a.title, x - at.x - 20, 1);
        s.say(&name, at.x + 12, at.y + 8, k.ink, 1);
        let word = s.fit(&a.message, at.w - 18, 1);
        s.say(&word, at.x + 12, at.y + 26, k.mute, 1);
    });
    // keys
    let c = plank(s, rack);
    for (i, o) in (0..).zip(&tw.keys) {
        let y = rack.y + 6 + i * 36;
        s.p.rect(rack.x + 22, y + 6, 4, 4, 0x3A_36_3C);
        if o.at == 1 { key(&mut s.p, rack.x + 16, y + 8, if o.off { [0xB4_B0_B8, 0x6A_64_6C] } else { [GOLD, 0x9A_6B_24] }); }
        s.say(&o.name, rack.x + 50, y + 12, c.ink, 1);
        if o.at == 1 && !o.off {
            s.t.write_to(&mut s.p, "有了", rack.x + rack.w - 26, y + 12, c.small, 1);
        } else {
            button(s, &format!("allow:{}", o.id), Rect::new(rack.x + rack.w - 76, y + 4, 62, 28), "去打開", o.at == 0);
        }
    }
    for (i, o) in (0..).zip(&tw.options) { crate::props::option(s, o, Rect::new(look.x, look.y + i * 34, look.w, 28), 0); }
}

fn key(p: &mut Sheet, x: i32, y: i32, [c, d]: [Ink; 2]) {
    p.sprite(&[".aaaaa.", "aa...aa", "a.....a", "aa...aa", ".aabaa.", "...a...", "...a...", "...aab.", "...a...", "...aab."], x, y, 2, &[(b'a', c), (b'b', d)]);
}

/// A bell with a band and a clapper, hung from its yoke.
fn bell(p: &mut Sheet, x: i32, y: i32, k: f32, swing: f32, on: bool) {
    let f = |v: i32| even((v as f32 * k) as i32);
    let dx = |d: i32| even((swing * d as f32 * 0.22) as i32);
    p.slab(Rect::new(x - 26, y - 4, 52, 14), WALNUT);
    p.rect(x - 4, y + 10, 8, 10, 0x3A_36_3C);
    let high = f(92);
    p.dots(x - f(60), y + 18, x + f(60), y + 18 + high, |i, j| {
        let d = j - y - 18;
        let q = part(d, high);
        let half = if q < 0.12 { 14.0 + q * 90.0 } else if q < 0.72 { 25.0 + (q - 0.12) * 14.0 } else { 33.4 + (q - 0.72) * (q - 0.72) * 260.0 } * k;
        let u = (i + 1 - x - dx(d)) as f32;
        if u.abs() > half { return None; }
        let v = u / half;
        let band = (0.30..0.36).contains(&q) || (0.74..0.79).contains(&q);
        // one that is switched off is wrapped in cloth
        if !on { return Some(if u.abs() > half - 2.0 { 0x5E_5A_60 } else if (u + d as f32) as i32 / 6 % 3 == 0 { 0xB8_B2_A8 } else { 0xD6_D0_C4 }); }
        Some(if u.abs() > half - 2.0 || q > 0.965 { 0x7A_4C_18 } else if band { 0xB0_78_24 } else if v < -0.62 { 0xD8_9C_34 } else if v < -0.28 { 0xFB_E6_A4 } else if v > 0.62 { 0xA8_70_22 } else if v > 0.28 { 0xCC_90_2E } else { GOLD })
    });
    let foot = y + 18 + high;
    p.rect(x + dx(high + 20) - 5, foot, 10, 8, 0x3A_36_3C);
}

fn arch(p: &mut Sheet, r: Rect, a: &Air, dark: bool, i: i32) {
    let inside = |x: i32, y: i32| y >= r.y || ((x + 1 - r.x - r.w / 2) as f32 / (r.w / 2) as f32).powi(2) + ((r.y - y) as f32 / 40.0).powi(2) <= 1.0;
    p.dots(r.x, r.y - 40, r.x + r.w, r.y + r.h, |x, y| inside(x, y).then(|| {
        let k = part(y - r.y + 40, r.h + 40);
        let far = r.y + 124 - ((x as f32 * 0.016).sin() * 26.0 + (x as f32 * 0.041).sin() * 9.0) as i32;
        let near = r.y + 152 - ((x as f32 * 0.021 + 1.0).sin() * 14.0) as i32;
        let by = meowpuut_vista::dots::bayer(x >> 1, y >> 1);
        if y >= near { if by < 0.6 { a.near[0] } else { a.near[1] } } else if y >= far { if by < 0.5 { a.far[0] } else { a.far[1] } } else if 0.9 - k * 1.7 > by { a.top } else { a.mid }
    }));
    if i == 2 { disc_small(p, r.x + 88, r.y + 24, 14, dark); }
}

fn disc_small(p: &mut Sheet, x: i32, y: i32, r: i32, dark: bool) {
    p.oval(x, y, r, r, |_, _, _| Some(if dark { 0xF4_EC_D8 } else { 0xD9_5B_3C }));
}

fn arch_frame(p: &mut Sheet, r: Rect) {
    let c = [0xE8_DE_CC, 0xF8_F0_E0, 0xC8_BA_A2, 0x6E_60_52];
    for x in [r.x - 12, r.x + r.w] { p.slab(Rect::new(x, r.y, 12, r.h), c); }
    p.dots(r.x - 14, r.y - 54, r.x + r.w + 14, r.y, |x, y| {
        let (u, v) = ((x + 1 - r.x - r.w / 2) as f32, (r.y - y) as f32);
        let (inn, out) = ((u / (r.w / 2) as f32).powi(2) + (v / 40.0).powi(2), (u / (r.w / 2 + 12) as f32).powi(2) + (v / 52.0).powi(2));
        (inn > 1.0 && out <= 1.0).then(|| if out > 0.93 || inn < 1.05 { c[3] } else if ((v.atan2(u) * 5.0) as i32) % 2 == 0 { c[0] } else { c[2] })
    });
    p.slab(Rect::new(r.x - 18, r.y + r.h, r.w + 36, 10), c);
}
