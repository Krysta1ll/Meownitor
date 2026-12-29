//! 選單列: a roof with washing on it. Every program of the menu bar hangs on a line; a red peg holds the ones that come first, and
//! what is not to be seen lies in the basket. On the wall stands what Meownitor itself writes up there and elsewhere.

use super::store::keep_box;
use crate::art::*;
use crate::props::{back, button, icon, list, plank, toggle, wood};
use crate::told::Cloth;
use crate::{Now, Wear};
use meowpuut_vista::cats::Act;
use meowpuut_vista::dots::hash;
use zijing_kit::stage::{Kind, Stage};
use zijing_kit::{mix, Ink, Rect, Sheet};

const HANG: i32 = 122;
pub const DYE: [[Ink; 3]; 6] = [[0xFB_F3_DF, 0xE2_D4_B8, 0x8A_76_5C], [0xBC_DA_E6, 0x98_BE_D0, 0x4A_6E_84], [0xF4_D2_C4, 0xDE_B0_A0, 0x8E_56_48], [0xD6_E6_C0, 0xB6_CC_9A, 0x5E_7A_4C], [0xF8_E2_A8, 0xE0_C4_7C, 0x8A_6A_2C], [0xE0_D4_EA, 0xC2_B2_D2, 0x6C_5A_80]];

pub fn paint(s: &mut Stage, now: &mut Now) {
    let (w, h) = (s.p.w, s.p.h);
    let told = now.told;
    let l = &told.washing;
    let wall = h - (h * 36 / 100).clamp(268, 540);
    let a = air(now.night);
    sky(&mut s.p, &a, wall + 20, now.night);
    let sun = w * 78 / 100;
    disc(&mut s.p, sun, 116, 26, now.night, false);
    for (i, x, y, long) in [(2, 12, 120, 130), (4, 40, 74, 90), (7, 60, 190, 120)] { cloud(&mut s.p, w * x / 100, y, long, i, a.cloud); }
    // roofs of the town below
    for i in 0..w / 74 + 1 {
        let (x, high) = (i * 74 - 10, 26 + (hash(i, 5, 2) * 66.0) as i32);
        let c = [a.hill[0], a.near[0], a.hill[1]][i as usize % 3];
        s.p.rect(x, wall - high, 66, high + 20, c);
        s.p.dots(x - 6, wall - high - 20, x + 72, wall - high, |u, v| ((u - x - 32).abs() < 4 + (v - wall + high + 20) * 2).then_some(mix(c, a.mark, 0.30)));
        for k in 0..6 { let lit = now.night && hash(i, k, 7) < 0.4; s.p.rect(x + 10 + k % 3 * 18, wall - high + 10 + k / 3 * 20, 8, 10, if lit { 0xF6_D0_80 } else { mix(c, a.mark, 0.24) }); }
    }
    keep_box(&mut s.p, Rect::new(0, 0, w, wall));
    // the wall round the roof, its tiles
    s.p.dots(0, wall + 12, w, h - 44, |x, y| { let n = hash(x >> 2, y >> 1, 5); Some(if n < 0.05 { 0xD8_CA_B0 } else if n > 0.97 { 0xFB_F4_E4 } else { 0xEC_E0_C8 }) });
    s.p.slab(Rect::new(-4, wall, w + 8, 14), [0xD0_7A_5E, 0xE4_98_7C, 0xB0_60_48, 0x6E_38_2C]);
    s.p.dots(0, h - 44, w, h, |x, y| { let (i, j) = (x / 28, (y - h + 44) / 14); Some(if x % 28 < 2 || (y - h + 44) % 14 < 2 { 0xA8_5F_4A } else if (i + j) % 2 == 0 { 0xD8_90_74 } else { 0xCC_82_66 }) });

    let lines = Rect::new(92, 98, w - 92 - 196, (wall - 98 - 6).div_euclid(HANG).max(1) * HANG);
    for x in [lines.x - 24, lines.x + lines.w + 22] { pole(&mut s.p, x, 78, wall + 60); }
    basket(&mut s.p, w - 128, wall + 6, l.hidden);
    pots(&mut s.p, w - 40, wall);
    cat(&mut s.p, MIMI, if l.hidden > 0 { Act::Gaze } else { Act::Loaf }, (w - 214, wall + 2), now.t, false, Wear::default(), now.night);
    cat(&mut s.p, MOMO, Act::Stretch, (44, h - 12), now.t * 0.4, false, Wear::default(), now.night);
    let lamps = [Lamp { flat: 1.0, power: 0.9, ..Lamp::new(lines.x + lines.w + 26, 110, 200) }, Lamp { flat: 1.6, power: 0.8, ..Lamp::new(w / 2, h - 40, 520) }];
    night(&mut s.p, now.night, &lamps);

    let across = (lines.w / 104).max(1);
    let each = lines.w / across;
    let (n, t) = (l.cloths.len(), now.t);
    for row in 0..lines.h / HANG {
        // the lines that carry nothing
        if row * across >= n as i32 { rope(s, lines, lines.y + row * HANG); }
    }
    list(s, now, "cloths", lines, HANG, (n as i32 + across - 1).div_euclid(across) as usize, |s, now, row, at| {
        rope(s, lines, at.y);
        for i in 0..across {
            let k = row * across as usize + i as usize;
            let Some(c) = l.cloths.get(k) else { break };
            cloth(s, now, c, k as i32, Rect::new(at.x + i * each, at.y, each, HANG), t);
        }
    });
    if n == 0 { s.say_in("沒有別的程式", lines, if s.c.night { 0xF6_EC_DA } else { 0x1E_1C_1A }, 2); }

    let c = wood(s.c.night);
    let b = Rect::new(36, 38, 114, 42);
    plank(s, b);
    s.say("選單列", b.x + 18, b.y + 8, c.ink, 2);
    button(s, "again:cloths", Rect::new(b.x + b.w + 14, 44, 76, 30), "重查", false);
    button(s, "island:open", Rect::new(b.x + b.w + 98, 44, 132, 30), "打開懸浮列 ⌥\\", true);
    if l.hidden > 0 {
        let word = format!("拿回 {} 個", l.hidden);
        let wide = even(s.t.width(&word, 1) + 28);
        button(s, "cloth:all", Rect::new(w - 142, wall - 72, wide, 28), &word, false);
    }
    back(s, w - 104, 170);

    // on the wall: the bar as it is, and which measurement is shown where
    let k = s.c;
    let q = Rect::new(116, wall + 24, w - 148, h - wall - 24 - if l.access { 14 } else { 48 });
    plank(s, q);
    let bar = Rect::new(q.x + 12, q.y + 10, q.w - 24, 26);
    s.p.plate(bar, if k.night { 0x1E_26_48 } else { 0xFF_FD_F6 }, k.line);
    s.say("現在寫著", bar.x + 12, bar.y + 7, k.mute, 1);
    let word = s.fit(&l.preview, bar.w - 120, 1);
    let x = s.t.write_to(&mut s.p, &word, bar.x + bar.w - 12, bar.y + 7, k.ink, 1);
    s.p.sprite(&MARK, x - 22, bar.y + 5, 2, &[(b'a', k.ink)]);
    let at = Rect::new(q.x + 12, q.y + 60, q.w - 130, q.h - 70);
    let cols = [("bar", "選單列"), ("clock", "小窗"), ("island", "懸浮列")];
    for (i, (_, word)) in (0..).zip(cols) { s.say_in(word, Rect::new(at.x + at.w - 176 + i * 58, q.y + 42, 58, 14), c.small, 1); }
    s.say("要看什麼", at.x, q.y + 42, c.small, 1);
    list(s, now, "shown", at, 28, l.shown.len(), |s, _, i, r| {
        let m = &l.shown[i];
        let name = s.fit(&m.name, r.w / 2 - 100, 1);
        s.say(&name, r.x, r.y + 7, c.ink, 1);
        let said = s.fit(&m.said, r.w / 2 - 100, 1);
        s.say(&said, r.x + r.w / 2 - 90, r.y + 7, c.small, 1);
        for (j, (id, word)) in (0..).zip(cols) {
            let on = [m.bar, m.clock, m.island][j as usize];
            toggle(s, &format!("shown:{id}:{}", m.id), r.x + r.w - 176 + j * 58 + 11, r.y + 4, on, &format!("{}在{word}", m.name));
        }
    });
    let x = q.x + q.w - 88;
    button(s, "bar:right", Rect::new(x, q.y + 44, 76, 30), "靠右擺", false);
    button(s, "bar:system", Rect::new(x, q.y + 80, 76, 30), "系統設定", false);
    button(s, "bar:tuck", Rect::new(x, q.y + 116, 76, 30), "收起圖示", false);
    if !l.access {
        let r = Rect::new(116, h - 38, 366, 30);
        s.p.plate(r, k.card, k.line);
        s.p.rect(r.x + 8, r.y + 8, 4, 14, k.red);
        s.say("還少一個權限，⌥\\ 按了不會有反應", r.x + 20, r.y + 8, k.ink, 1);
        button(s, "allow:access", Rect::new(r.x + r.w - 72, r.y + 1, 70, 28), "去打開", false);
    }
}

/// The mark of Meownitor in the bar: two ears over a hill.
pub const MARK: [&str; 8] = ["a.....a.", "aa...aa.", "aaaaaaa.", "a.aaa.a.", "aaaaaaa.", "aa.a.aa.", ".aaaaa..", "........"];

fn rope(s: &mut Stage, r: Rect, y: i32) {
    let c = if s.c.night { 0xAD_BA_E6 } else { 0x5B_40_38 };
    for x in (r.x - 22..r.x + r.w + 24).step_by(2) { s.p.rect(x, sag(r, y, x), 2, 2, c); }
}

fn sag(r: Rect, y: i32, x: i32) -> i32 {
    let k = part(x - r.x + 22, r.w + 46) * 2.0 - 1.0;
    even(y + 8 + ((1.0 - k * k) * 8.0) as i32)
}

fn cloth(s: &mut Stage, now: &Now, c: &Cloth, k: i32, at: Rect, t: f32) {
    let whole = Rect::new(92, 0, s.p.w - 92 - 196, 0);
    let touch = s.spot(format!("cloth:{}", c.id), Kind::Button, Rect::new(at.x + 4, at.y + 4, at.w - 8, at.h - 8), c.name.clone(), if c.pinned { "排在前面" } else if c.quiet { "只在選單列" } else { "" });
    let over = touch.over || s.over == format!("peg:{}", c.id);
    let (x, w) = (even(at.x + at.w / 2 - 38), 76);
    let y = sag(whole, at.y, x + 38) + 2;
    let mut dye = DYE[c.name.bytes().fold(5_usize, |h, b| (h * 31 + b as usize) % 997) % 6];
    if s.c.night { dye = dye.map(|c| mix(c, 0x22_2C_5C, 0.66)); }
    let sway = if over { 0.0 } else { (t * 1.3 + k as f32 * 0.8).sin() * 1.4 };
    let high = 74;
    s.p.dots(x - 4, y, x + w + 4, y + high + 6, |i, j| {
        let d = j - y;
        let off = (sway * part(d, high) * 2.0).round() as i32 * 2;
        let u = i - x - off;
        let hem = high + if (u / 8) % 2 == 0 { 2 } else { 0 };
        if !(0..w).contains(&u) || d >= hem { return None; }
        Some(if u < 2 || u >= w - 2 || d < 2 || d >= hem - 2 { dye[2] } else if u > w - 10 || (d > 48 && (u / 6) % 4 == 0) { dye[1] } else { dye[0] })
    });
    icon(s, now, &c.id, &c.name, x + 22, y + 12, 2);
    let ink = if s.c.night { 0xF6_EC_DA } else { 0x1E_1C_1A };
    let name = s.fit(&c.name, 70, 1);
    s.say_in(&name, Rect::new(x + 3, y + 50, 70, 16), if over && !s.c.night { s.c.red_pen } else { ink }, 1);
    // the pegs: red ones hold what comes first
    let peg = Rect::new(x + 4, y - 16, 68, 24);
    let q = s.spot(format!("peg:{}", c.id), Kind::Switch, peg, format!("把 {} 排在前面", c.name), if c.pinned { "1" } else { "0" });
    for dx in [8, w - 14] {
        let col = if c.pinned || q.over { [s.c.red, s.c.red_low] } else { [0xE2_BE_8A, 0x8A_5E_3E] };
        s.p.rect(x + dx, y - 10, 6, 18, col[1]);
        s.p.rect(x + dx, y - 10, 4, 16, col[0]);
        s.p.rect(x + dx, y - 2, 6, 2, col[1]);
    }
}

fn pole(p: &mut Sheet, x: i32, y: i32, foot: i32) {
    p.rect(x, y, 8, foot - y, WALNUT[3]);
    p.rect(x + 2, y, 2, foot - y, WALNUT[1]);
    p.rect(x + 4, y, 2, foot - y, WALNUT[0]);
    p.slab(Rect::new(x - 4, y - 8, 16, 10), WALNUT);
}

fn basket(p: &mut Sheet, x: i32, foot: i32, n: usize) {
    for i in 0..n.min(5) as i32 {
        let c = DYE[(i as usize + 1) % 6];
        crown(p, x + 14 + i * 12, foot - 34 - i % 2 * 4, 13, 10, i, [c[0], 0xFF_FF_FF, c[1], c[2]]);
    }
    p.dots(x, foot - 34, x + 76, foot, |i, j| {
        let k = j - (foot - 34);
        (i >= x + k / 5 && i < x + 76 - k / 5).then(|| if k < 4 { OAK[1] } else if k < 6 || k > 31 { OAK[3] } else if ((i - x) / 6 + k / 6) % 2 == 0 { OAK[0] } else { OAK[2] })
    });
}

fn pots(p: &mut Sheet, x: i32, foot: i32) {
    crown(p, x, foot - 44, 20, 22, 3, LEAF);
    for (dx, dy, c) in [(-8, -50, RED), (6, -58, 0xE9_A3_B4), (10, -42, GOLD), (-2, -38, RED)] { p.rect(x + dx, foot + dy, 4, 4, c); }
    p.dots(x - 16, foot - 28, x + 16, foot, |i, j| { let k = j - foot + 28; ((i + 1 - x).abs() < 16 - k / 5).then(|| if k < 6 { TILE[1] } else if i > x + 6 { TILE[2] } else { TILE[0] }) });
}
