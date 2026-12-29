//! 卸載: a pier. Programs are listed at the harbour office; the one that is picked is set down on the planks with everything that
//! belongs to it, a plank for each piece, and the ship takes away what is ticked.

use super::field::tail;
use super::store::keep_box;
use crate::art::*;
use crate::props::{back, button, icon, lantern, list, plank, search, wood};
use crate::told::bytes;
use crate::{Now, Wear};
use meowpuut_vista::cats::{Act, Hat, Hold};
use meowpuut_vista::dots::{bayer, hash};
use zijing_kit::stage::{Kind, Stage};
use zijing_kit::{mix, Rect, Sheet};

pub fn paint(s: &mut Stage, now: &mut Now) {
    let (w, h) = (s.p.w, s.p.h);
    let told = now.told;
    let pier = &told.pier;
    let office = Rect::new(0, 0, 344, h);
    let sea = 150;
    let deck = Rect::new(office.w + 30, 286, w - office.w - 60, h - 286);
    let a = air(now.night);

    sky(&mut s.p, &a, sea, now.night);
    let sun = w - 220;
    disc(&mut s.p, sun, 74, 24, now.night, false);
    cloud(&mut s.p, office.w + 60, 70, 110, 4, a.cloud);
    cloud(&mut s.p, w - 380, 104, 80, 9, a.cloud);
    range(&mut s.p, office.w, w, sea, sun, a.far, a.mark, 21, |x| sea - 12 - ((x as f32 * 0.012).sin() * 12.0 + (x as f32 * 0.031).sin() * 7.0) as i32);
    water(&mut s.p, Rect::new(office.w, sea, w - office.w, h - sea), now.night, sun, now.t);
    keep_box(&mut s.p, Rect::new(office.w, 0, w - office.w, h));
    lighthouse(&mut s.p, w - 56, sea + 26);

    // the ship lies behind the pier; it is low in the water when there is much to take
    let on: Vec<_> = pier.cargo.iter().filter(|c| c.on).collect();
    let ship = (office.w + 96, sea + 96 + ((now.t * 1.1).sin() * 1.6) as i32 / 2 * 2);
    let long = (deck.w - 150).clamp(280, 460);
    vessel(&mut s.p, ship, long, on.len().min(9) as i32);

    // the pier: legs, then planks across
    for x in (deck.x + 6..deck.x + deck.w).step_by(120) { p_leg(&mut s.p, x, deck.y - 6); }
    boards(&mut s.p, deck, 46, false, OAK);
    s.p.slab(Rect::new(deck.x - 6, deck.y - 10, deck.w + 12, 12), OAK);
    for x in [deck.x - 14, deck.x + deck.w + 2] {
        s.p.slab(Rect::new(x, deck.y - 34, 14, h - deck.y + 40), WALNUT);
        s.p.slab(Rect::new(x - 2, deck.y - 38, 18, 8), WALNUT);
    }
    // the office
    boards(&mut s.p, office, 16, false, [0x8F_B0_B4, 0xB0_CC_CC, 0x74_96_9E, 0x4C_68_74]);
    s.p.slab(Rect::new(office.w - 12, -4, 16, h + 8), [0xF4_EC_DA, 0xFF_FB_F0, 0xD4_C8_AE, 0x6E_60_50]);
    if pier.picked.is_none() {
        shadow(&mut s.p, deck.x + deck.w / 2 + 6, deck.y + 206, 30, 6);
        cat(&mut s.p, MIMI, Act::Sit, (deck.x + deck.w / 2, deck.y + 206), now.t, false, Wear { hold: Some(Hold::Rod), hat: Some(Hat::Straw), ..Wear::default() }, now.night);
        ring(&mut s.p, deck.x + 70, deck.y + 190);
    }
    cat(&mut s.p, MOMO, if pier.scanning { Act::Push } else { Act::Sit }, (ship.0 + long - 70, ship.1 - 24), now.t + 0.5, true, Wear { hat: Some(Hat::Cap), ..Wear::default() }, now.night);

    let lamps = [Lamp { flat: 1.0, ..Lamp::new(170, 110, 300) }, Lamp { flat: 1.2, power: 0.9, ..Lamp::new(deck.x - 6, deck.y - 40, 170) }, Lamp { flat: 1.2, power: 0.9, ..Lamp::new(deck.x + deck.w + 8, deck.y - 40, 170) }, Lamp { flat: 0.9, power: 0.75, ..Lamp::new(deck.x + deck.w / 2, h, 420) }, Lamp { flat: 1.0, power: 0.6, ..Lamp::new(170, h - 60, 320) }];
    night(&mut s.p, now.night, &lamps);
    for x in [deck.x - 13, deck.x + deck.w + 3] { lantern(&mut s.p, x, deck.y - 58, now.night); }
    if now.night { s.p.rect(w - 64, sea - 74, 18, 12, 0xFF_E8_A8); }

    // the list at the office
    let c = wood(s.c.night);
    let b = Rect::new(24, 42, 92, 40);
    plank(s, b);
    s.say("卸載", b.x + 20, b.y + 7, c.ink, 2);
    let land = if s.c.night { 0xF6_EC_DA } else { 0x1E_1C_1A };
    s.say(&if pier.apps.is_empty() && pier.loading { "清點中".into() } else { format!("{} 個程式", pier.apps.len()) }, b.x + b.w + 14, b.y + 13, land, 1);
    button(s, "again:apps", Rect::new(office.w - 100, 46, 72, 30), "重查", false);
    search(s, "find:apps", Rect::new(24, 92, 176, 30), "程式名稱");
    for (i, word) in (0..).zip(["名稱", "大小"]) {
        let q = Rect::new(210 + i * 53, 92, 53, 30);
        let on = pier.by_size == (i == 1);
        let t = s.spot(format!("apps:{i}"), Kind::Button, q, format!("依{word}排"), if on { "1" } else { "" });
        s.p.plate(q, if on { s.c.ink } else { s.c.card }, s.c.line);
        s.say_in(word, q, if on { s.c.card } else if t.over { s.c.red_pen } else { s.c.ink }, 1);
    }
    let at = Rect::new(24, 134, office.w - 66, h - 134 - 28);
    let k = s.c;
    s.p.plate(Rect::new(at.x - 4, at.y - 4, at.w + 8, at.h + 8), k.card, k.line);
    let picked = pier.picked.as_ref().map(|p| p.id.as_str());
    list(s, now, "apps", at, 44, pier.apps.len(), |s, now, i, at| {
        let (a, k) = (&pier.apps[i], s.c);
        let on = picked == Some(a.id.as_str());
        let t = s.spot(format!("app:{}", a.id), Kind::Button, at, a.name.clone(), bytes(a.size));
        if on { s.p.rect(at.x, at.y, at.w, at.h, k.ink); } else if i > 0 { s.p.rule(at.x + 8, at.y, at.w - 16, k.shade); }
        icon(s, now, &a.id, &a.name, at.x + 8, at.y + 6, 2);
        let (one, two) = if on { (k.card, k.card) } else { (if t.over { k.red_pen } else { k.ink }, k.mute) };
        let x = s.t.write_to(&mut s.p, &if a.size > 0 { bytes(a.size) } else { "…".into() }, at.x + at.w - 10, at.y + 15, two, 1);
        let name = s.fit(&a.name, x - at.x - 58, 1);
        s.say(&name, at.x + 48, at.y + if a.version.is_empty() { 15 } else { 7 }, one, 1);
        let v = s.fit(&a.version, x - at.x - 58, 1);
        s.say(&v, at.x + 48, at.y + 24, two, 1);
    });
    back(s, w - 108, sea + 112);

    let Some(app) = &pier.picked else {
        s.say_in("先選一個程式", Rect::new(deck.x, deck.y + 60, deck.w, 40), land, 2);
        if pier.blind { blind(s, deck); }
        return;
    };
    // what is on the planks
    s.p.slab(Rect::new(deck.x, deck.y, deck.w, 88), c.c);
    for y in [deck.y + 6, deck.y + 80] { for x in [deck.x + 6, deck.x + deck.w - 8] { s.p.rect(x, y, 2, 2, c.c[3]); } }
    let land = c.ink;
    icon(s, now, &app.id, &app.name, deck.x + 20, deck.y + 14, 4);
    let name = s.fit(&app.name, deck.w - 300, 2);
    s.say(&name, deck.x + 100, deck.y + 18, land, 2);
    let about = tail(s, &pier.about, deck.w - 300);
    s.say(&about, deck.x + 100, deck.y + 48, land, 1);
    let sum: u64 = on.iter().map(|c| c.size).sum();
    s.say(&if pier.scanning { "正在找它留下的東西".into() } else { format!("選了 {} / {} 件，{}", on.len(), pier.cargo.len(), bytes(sum)) }, deck.x + 100, deck.y + 66, c.red, 1);
    if !pier.scanning && !on.is_empty() {
        button(s, "pier:ship", Rect::new(deck.x + deck.w - 164, deck.y + 24, 144, 44), &format!("運走 {}", bytes(sum)), true);
    }
    let at = Rect::new(deck.x + 10, deck.y + 94, deck.w - 38, h - deck.y - 94 - if pier.blind { 44 } else { 14 });
    list(s, now, "cargo", at, 46, pier.cargo.len(), |s, _, i, at| {
        let (g, k) = (&pier.cargo[i], s.c);
        let t = s.spot(format!("tick:{}", g.id), Kind::Switch, Rect { w: at.w - 60, ..at }, g.name.clone(), if g.on { "1" } else { "0" });
        let c = wood(s.c.night);
        let row = Rect::new(at.x, at.y + 1, at.w, at.h - 2);
        s.p.slab(row, c.c);
        for x in [row.x + 4, row.x + row.w - 6] { for y in [row.y + 8, row.y + 32] { s.p.rect(x, y, 2, 2, c.c[3]); } }
        // whether it goes, and the crate, roped once it does
        let (x, y) = (at.x + 44, at.y + 7);
        s.p.plate(Rect::new(at.x + 14, at.y + 14, 18, 18), if s.c.night { 0x26_33_5E } else { 0xFF_FD_F6 }, k.line);
        if g.on { s.p.sprite(&["......a", ".....aa", "a...aa.", "aa.aa..", ".aaa...", "..a...."], at.x + 17, at.y + 12, 2, &[(b'a', if t.over { k.red_low } else { k.red })]); }
        let col = if g.main { SLATE } else { WALNUT };
        let col = if s.c.night { col.map(|c| mix(c, 0x26_20_38, 0.45)) } else { col };
        s.p.slab(Rect::new(x, y, 34, 30), col);
        s.p.rect(x + 2, y + 10, 30, 2, col[2]);
        s.p.rect(x + 2, y + 20, 30, 2, col[2]);
        if g.on { for r in [Rect::new(x + 8, y, 2, 30), Rect::new(x + 24, y, 2, 30), Rect::new(x, y + 14, 34, 2)] { s.p.rect(r.x, r.y, r.w, r.h, if s.c.night { 0xC0_A8_80 } else { 0xF6_E6_C4 }); } }
        let (land, at) = (c.ink, Rect { x: at.x + 38, w: at.w - 38, ..at });
        let x2 = s.t.write_to(&mut s.p, &bytes(g.size), at.x + at.w - 70, at.y + 15, land, 1);
        let kind = s.t.width(&g.kind, 1);
        let name = s.fit(&g.name, x2 - at.x - 72 - kind, 1);
        let e = s.say(&name, at.x + 52, at.y + 7, if t.over { c.red } else { land }, 1);
        s.say(&g.kind, e + 10, at.y + 7, c.small, 1);
        let path = tail(s, &g.path, x2 - at.x - 64);
        s.say(&path, at.x + 52, at.y + 24, land, 1);
        button(s, &format!("show:{}", g.id), Rect::new(at.x + at.w - 56, at.y + 8, 46, 28), "看", false);
    });
    if pier.blind { blind(s, deck); }
}

/// Without the permission some of it is not seen.
fn blind(s: &mut Stage, deck: Rect) {
    let k = s.c;
    let r = Rect::new(deck.x + 10, s.p.h - 40, deck.w - 20, 32);
    s.p.plate(r, k.card, k.line);
    s.p.rect(r.x + 10, r.y + 9, 4, 14, k.red);
    s.say("沒有完整磁碟權限，有些東西找不到", r.x + 22, r.y + 9, k.ink, 1);
    button(s, "allow:disk", Rect::new(r.x + r.w - 84, r.y + 2, 80, 28), "去打開", false);
}

/// Open water to the horizon, the light of sun or moon on it.
pub fn water(p: &mut Sheet, r: Rect, dark: bool, sun: i32, t: f32) {
    let c = if dark { [0x26_3A_70, 0x6E_8C_CC, 0x1E_2E_5C, 0x18_24_4A] } else { WATER };
    let shine = if dark { 0xF0_E6_CC } else { 0xF8_E6_CC };
    p.dots(r.x, r.y, r.x + r.w, r.y + r.h, |x, y| {
        let d = y - r.y;
        let k = part(d, r.h);
        let long = 8 + d / 5;
        let n = hash((x + (t * (3.0 + d as f32 * 0.05)) as i32) / long, y / 2, (t * 1.1 + (y % 7) as f32 * 0.14) as i32);
        let near = 1.0 - (x - sun).abs() as f32 / (18.0 + d as f32 * 0.6);
        Some(if d < 2 { mix(c[0], c[1], 0.5) } else if near > 0.0 && n < near * 0.62 { shine } else if n > 0.955 { c[1] } else if bayer(x >> 1, y >> 1) < k * 1.5 - 0.5 { c[3] } else if bayer(x >> 1, y >> 1) < k * 1.7 { c[2] } else { c[0] })
    });
}

fn p_leg(p: &mut Sheet, x: i32, y: i32) {
    p.rect(x, y - 14, 10, 30, WALNUT[3]);
    p.rect(x + 2, y - 14, 4, 30, WALNUT[0]);
}

/// A steamer, a crate on deck for every piece it takes.
fn vessel(p: &mut Sheet, (x, y): (i32, i32), long: i32, crates: i32) {
    let hull = |i: i32, k: i32| i >= k * 5 / 6 && i < long - k / 3;
    // cabin and funnel
    let cx = x + long - 132;
    p.slab(Rect::new(cx + 30, y - 92, 24, 44), TILE);
    p.rect(cx + 32, y - 80, 20, 8, 0xFB_F3_DF);
    p.rect(cx + 28, y - 94, 28, 4, 0x2A_26_2C);
    p.slab(Rect::new(cx, y - 56, 92, 34), [0xF6_EE_DC, 0xFF_FB_F2, 0xD8_CC_B4, 0x6E_60_50]);
    p.rect(cx - 4, y - 60, 100, 6, TILE[0]);
    p.rect(cx - 4, y - 60, 100, 2, TILE[1]);
    for i in 0..4 { p.rect(cx + 10 + i * 20, y - 48, 12, 12, 0x3E_58_70); p.rect(cx + 12 + i * 20, y - 46, 8, 8, 0xA9_D2_E0); }
    for i in 0..crates {
        let (a, b) = (i % 5, i / 5);
        p.slab(Rect::new(x + 40 + a * 24 + b * 12, y - 44 - b * 22, 22, 22), if (a + b) % 2 == 0 { OAK } else { WALNUT });
        p.rect(x + 50 + a * 24 + b * 12, y - 42 - b * 22, 2, 18, RED);
    }
    // a derrick
    p.rect(x + 24, y - 96, 4, 76, 0x3A_36_3C);
    p.seg((x + 26, y - 92), (x + 92, y - 74), 2, 0x3A_36_3C);
    p.rect(x + 92, y - 74, 1, 18, 0x3A_36_3C);
    p.dots(x, y - 24, x + long, y + 26, |i, j| {
        let k = j - (y - 24);
        hull(i - x, k).then(|| {
            let edge = !hull(i - x - 2, k) || !hull(i - x + 2, k) || k < 2;
            if edge { 0x2A_26_30 } else if k < 8 { 0xFB_F3_DF } else if k < 10 { 0x2A_26_30 } else if k > 38 { if (k / 2) % 2 == 0 { TILE[2] } else { TILE[0] } } else if (i - x) % 46 < 2 { 0x2C_46_62 } else if k < 16 { 0x52_78_9A } else { 0x3C_5E_80 }
        })
    });
    for i in 0..(long - 190) / 34 { p.oval(x + 56 + i * 34, y + 2, 6, 6, |_, _, d| Some(if d > 0.6 { 0xFB_F3_DF } else { 0x1E_2E_40 })); }
    // foam
    for i in (0..long).step_by(10) { if hash(i, 4, 1) < 0.7 { p.rect(x + 34 + i * 9 / 10, y + 26, 6, 2, 0xE8_F2_F2); } }
}

fn lighthouse(p: &mut Sheet, x: i32, foot: i32) {
    p.oval(x, foot, 44, 16, |i, j, d| (j < foot + 2).then(|| if d > 0.86 { STONE[3] } else if hash(i / 6, j / 4, 3) < 0.4 { STONE[2] } else { STONE[0] }));
    p.dots(x - 16, foot - 84, x + 16, foot - 8, |i, j| {
        let k = j - (foot - 84);
        let (half, d) = (9 + k / 14, i + 1 - x);
        (d.abs() <= half).then(|| if d.abs() > half - 2 { LINE } else if (k / 16) % 2 == 0 { if d > 4 { 0xD8_CC_B4 } else { 0xFB_F3_DF } } else if d > 4 { TILE[2] } else { TILE[0] })
    });
    p.slab(Rect::new(x - 12, foot - 104, 24, 20), [0xF6_D8_8A, 0xFF_F0_C0, GOLD, 0x3A_36_3C]);
    p.rect(x - 16, foot - 86, 32, 4, 0x3A_36_3C);
    p.dots(x - 16, foot - 118, x + 16, foot - 102, |i, j| ((i + 1 - x).abs() <= 3 + (j - foot + 118)).then_some(TILE[if i > x + 2 { 2 } else { 0 }]));
}

fn ring(p: &mut Sheet, x: i32, y: i32) {
    p.oval(x, y, 20, 20, |i, j, d| if d < 0.46 { None } else { Some(if d > 0.92 || d < 0.54 { LINE } else if ((i - x) * (j - y) > 0) == ((i - x).abs() > (j - y).abs()) { RED } else { 0xFB_F3_DF }) });
}
