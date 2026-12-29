//! Finder: a house front. Every folder that is open is a window in it; the front one is lit and somebody sits in it. Downstairs
//! are three doors, for what is done to all of them at once.

use super::field::tail;
use super::store::keep_box;
use super::things::GRAIN;
use crate::art::*;
use crate::props::{back, button, lantern, list, plank, search, stake, wood};
use crate::told::Pane;
use crate::{Now, Wear};
use meowpuut_vista::cats::Act;
use meowpuut_vista::dots::hash;
use zijing_kit::stage::{Kind, Stage};
use zijing_kit::{mix, Ink, Rect, Sheet};

const BRICK: [Ink; 4] = [0xD0_8C_70, 0xDE_A2_86, 0xBC_76_5C, 0xAA_68_52];
const FLOOR: i32 = 168;

pub fn paint(s: &mut Stage, now: &mut Now) {
    let (w, h) = (s.p.w, s.p.h);
    let told = now.told;
    let f = &told.house;
    let street = h - 56;
    let wall = Rect::new(40, 100, w - 40 - 292, street - 100);
    let ground = street - 118;
    let a = air(now.night);
    sky(&mut s.p, &a, street, now.night);
    let sun = w - 96;
    disc(&mut s.p, sun, 84, 24, now.night, false);
    cloud(&mut s.p, w - 270, 150, 110, 4, a.cloud);
    // the town behind
    for i in 0..5 {
        let (x, high) = (w - 296 + i * 66, 110 + (hash(i, 3, 9) * 120.0) as i32);
        let (c, d) = (a.hill[(i % 2) as usize], a.far[0]);
        s.p.rect(x, street - high, 58, high, c);
        for (k, y) in (0..).zip((street - high + 14..street - 90).step_by(22)) {
            for j in 0..3 { s.p.rect(x + 10 + j * 14, y, 8, 10, if now.night && hash(i * 9 + j, k, 4) < 0.4 { 0xF6_D0_80 } else { mix(c, d, 0.6) }); }
        }
        s.p.dots(x - 4, street - high - 18, x + 62, street - high, |u, v| ((u - x - 28).abs() < 6 + (v - street + high + 18) * 3 / 2).then_some(mix(c, a.mark, 0.35)));
    }
    keep_box(&mut s.p, Rect::new(0, 0, w, street));

    // the house: brick above, stone below, a cornice
    courses(&mut s.p, wall, 20, 10, BRICK, |_, _| true);
    s.p.rect(wall.x, wall.y, 2, wall.h, LINE);
    s.p.rect(wall.x + wall.w - 2, wall.y, 2, wall.h, LINE);
    s.p.dots(wall.x - 24, 46, wall.x + wall.w + 24, 90, |x, y| {
        let k = 90 - y;
        if x < wall.x - 22 + k * 3 / 4 || x >= wall.x + wall.w + 22 - k * 3 / 4 { return None; }
        let (row, u) = (k / 10, x + k / 10 % 2 * 8);
        Some(if k < 3 || k > 40 { SLATE[3] } else if k % 10 == 0 || u % 16 < 2 { SLATE[2] } else if hash(u / 16, row, 4) < 0.25 { SLATE[1] } else { SLATE[0] })
    });
    s.p.slab(Rect::new(wall.x - 26, 88, wall.w + 52, 14), [0xF0_E4_CC, 0xFF_FA_EC, 0xD2_C2_A2, LINE]);
    stones(&mut s.p, Rect::new(wall.x, ground, wall.w, street - ground), 16, STONE);
    s.p.slab(Rect::new(wall.x - 8, ground - 10, wall.w + 16, 12), [0xF0_E4_CC, 0xFF_FA_EC, 0xD2_C2_A2, LINE]);
    // the street
    s.p.dots(0, street, w, h, |x, y| {
        let k = (y - street) / 8;
        let u = x + k * 13;
        Some(if y < street + 4 { STONE[3] } else if (y - street) % 8 < 2 || u % 26 < 2 { STONE[2] } else if hash(u / 26, k, 3) < 0.3 { STONE[1] } else { 0xC8_C2_B6 })
    });
    tree(&mut s.p, w - 62, street + 8, 150, LEAF);

    // three doors
    let doors = [("panes:merge", "合成分頁", TILE), ("panes:tile", "左右並排", SLATE), ("panes:dedup", "關掉重複", LEAF)];
    let gap = wall.w / 3;
    let twice = f.panes.iter().filter(|p| p.twice).count();
    for (i, (id, _, c)) in (0..).zip(doors) {
        let x = even(wall.x + gap * i + gap / 2);
        door(&mut s.p, x, street, c, s.over == id);
    }
    lamp_post(&mut s.p, w - 262, street + 14, now.night);
    let two = f.panes.len();
    shadow(&mut s.p, wall.x + gap + 10, h - 12, 28, 6);
    cat(&mut s.p, MOMO, if twice > 0 { Act::Point } else { Act::Sit }, (wall.x + gap, h - 12), now.t, false, Wear::default(), now.night);

    let mut lamps = vec![Lamp { flat: 1.1, ..Lamp::new(w - 262, street - 96, 190) }];
    for i in 0..3 { lamps.push(Lamp { flat: 1.1, power: 0.85, ..Lamp::new(wall.x + gap * i + gap / 2, ground + 26, 120) }); }
    lamps.push(Lamp { flat: 1.4, power: 0.55, ..Lamp::new(wall.x + wall.w / 2, 210, 460) });
    night(&mut s.p, now.night, &lamps);
    if now.night { s.p.rect(w - 270, street - 108, 18, 22, 0xFF_DD_8E); }

    // the windows
    let at = Rect::new(wall.x + 14, 142, wall.w - 42, (ground - 14 - 142).max(FLOOR));
    let across = (at.w / 196).max(1);
    let each = at.w / across;
    // where no window is open the shutters are closed
    for row in (two as i32 + across - 1).div_euclid(across)..at.h / FLOOR {
        for i in 0..across { pane(s, now, None, Rect::new(at.x + i * each, at.y + row * FLOOR, each, FLOOR)); }
    }
    list(s, now, "panes", at, FLOOR, (two as i32 + across - 1).div_euclid(across) as usize, |s, now, row, r| {
        for i in 0..across {
            pane(s, now, f.panes.get(row * across as usize + i as usize), Rect::new(r.x + i * each, r.y, each, FLOOR));
        }
    });

    // names
    let c = wood(s.c.night);
    let b = Rect::new(wall.x + 14, 50, 108, 44);
    plank(s, b);
    s.say("Finder", b.x + 16, b.y + 9, c.ink, 2);
    search(s, "find:panes", Rect::new(b.x + b.w + 14, 106, 220.min(wall.w - 380), 30), "資料夾");
    s.say(&if two == 0 { "沒有開著的視窗".into() } else { format!("{two} 個視窗") }, wall.x + 18, 114, if s.c.night { c.ink } else { 0x1E_1C_1A }, 1);
    button(s, "again:panes", Rect::new(wall.x + wall.w - 90, 106, 76, 30), "重查", false);
    for (i, (id, word, _)) in (0..).zip(doors) {
        let r = Rect::new(even(wall.x + gap * i + gap / 2 - 50), ground - 4, 100, 26);
        let t = s.spot(id, Kind::Button, Rect::new(r.x, r.y, r.w, street - r.y), word, "");
        plank(s, Rect { y: r.y + if t.down { 2 } else { 0 }, ..r });
        s.say_in(word, r, if t.over { c.red } else { c.ink }, 1);
        if i == 2 && twice > 0 {
            s.p.rect(r.x + r.w - 10, r.y - 8, 20, 18, s.c.red);
            s.say_in(&twice.to_string(), Rect::new(r.x + r.w - 10, r.y - 7, 20, 18), s.c.on_red, 1);
        }
    }

    // the notice board by the house
    let k = s.c;
    let b = Rect::new(w - 240, 232, 212, (128 + f.options.len() as i32 * 32).min(street - 232 - 60));
    for x in [b.x + 20, b.x + b.w - 26] { stake(s, x, b.y + b.h, street - b.y - b.h + 8); }
    plank(s, b);
    let q = Rect::new(b.x + 10, b.y + 12, b.w - 20, b.h - 24);
    s.p.plate(q, k.card, k.line);
    for (i, (id, word, keys)) in (0..).zip([("plate:open", "路徑列", "⌥L"), ("sill:open", "速切列", "⌥F")]) {
        let y = q.y + 10 + i * 36;
        s.say(word, q.x + 12, y + 8, k.ink, 1);
        s.say(keys, q.x + 62, y + 8, k.mute, 1);
        button(s, id, Rect::new(q.x + q.w - 66, y, 56, 28), "打開", false);
    }
    s.p.rule(q.x + 12, q.y + 82, q.w - 24, k.shade);
    let rows = (f.options.len() as i32).min((q.h - 92) / 32);
    list(s, now, "house", Rect::new(q.x + 12, q.y + 90, q.w - 24, rows * 32), 32, f.options.len(), |s, _, i, at| crate::props::option(s, &f.options[i], Rect { h: 28, ..at }, 0));
    back(s, w - 206, 236);
}

/// One window with its folder, its name on the sill.
fn pane(s: &mut Stage, now: &mut Now, of: Option<&Pane>, at: Rect) {
    let dark = now.night;
    let id = of.map_or(String::new(), |p| p.id.to_string());
    let r = Rect::new(even(at.x + (at.w - 128) / 2), at.y + 14, 128, 92);
    let front = of.is_some_and(|p| p.front);
    let t = of.map(|p| s.spot(format!("pane:{id}"), Kind::Button, Rect::new(at.x + 6, at.y + 6, at.w - 12, at.h - 12), p.title.clone(), p.path.clone()));
    let over = t.is_some_and(|t| t.over) || s.over == format!("close:{id}");
    let shut = of.is_none();
    let frame = if dark { [0x6E_78_A4, 0x94_9E_C8, 0x4E_58_84, 0x1E_1C_34] } else { [0xF6_EE_DC, 0xFF_FD_F6, 0xD8_CC_B4, LINE] };
    // shutters
    let g = if dark { [0x2E_58_60, 0x3E_70_74, 0x22_44_50, 0x14_20_30] } else { [0x6F_A7_9B, 0x92_C2_B4, 0x56_8A_82, 0x35_5E_5C] };
    for x in if shut { [r.x + 4, r.x + 64] } else { [r.x - 26, r.x + r.w + 2] } {
        let sw = if shut { 60 } else { 24 };
        s.p.slab(Rect::new(x, r.y, sw, r.h), g);
        for y in (r.y + 6..r.y + r.h - 6).step_by(6) { s.p.rect(x + 4, y, sw - 8, 2, g[2]); }
    }
    if shut { return; }
    s.p.slab(r, frame);
    let inside = Rect::new(r.x + 8, r.y + 8, r.w - 16, r.h - 16);
    s.p.rect(inside.x - 2, inside.y - 2, inside.w + 4, inside.h + 4, frame[3]);
    let glass: [Ink; 2] = if front { [0xFF_E2_9A, 0xF6_C8_6A] } else if dark { [0x2C_3C_70, 0x24_30_5E] } else { [0xB4_D8_E4, 0x9A_C6_D8] };
    s.p.dots(inside.x, inside.y, inside.x + inside.w, inside.y + inside.h, |x, y| Some(if (x + y - r.x - r.y) % 90 < 12 && !front { mix(glass[0], 0xFF_FF_FF, 0.35) } else if y > inside.y + 50 { glass[1] } else { glass[0] }));
    // the folder in it
    let (fx, fy) = (inside.x + 32, inside.y + 24);
    let c = if front || !dark { [0x5E_A0_D0, 0x8E_C2_E6, 0x3E_78_A8, 0x24_48_6A] } else { [0x46_66_A4, 0x62_84_C0, 0x34_4C_80, 0x1A_24_48] };
    s.p.rect(fx, fy - 6, 20, 10, c[3]);
    s.p.rect(fx + 2, fy - 4, 16, 8, c[2]);
    s.p.slab(Rect::new(fx, fy, 48, 34), c);
    s.p.rect(fx + 2, fy + 8, 44, 2, c[2]);
    if front { cat(&mut s.p, MIMI, Act::Loaf, (inside.x + 92, inside.y + inside.h), now.t, true, Wear::default(), dark); }
    // bars of the window, its sill with flowers
    s.p.rect(inside.x + inside.w / 2 - 1, inside.y, 2, 16, frame[3]);
    s.p.rect(inside.x, inside.y + 14, inside.w, 4, frame[0]);
    s.p.rect(inside.x, inside.y + 18, inside.w, 2, frame[3]);
    s.p.slab(Rect::new(r.x - 8, r.y + r.h - 2, r.w + 16, 8), frame);
    let of = of.expect("a shut one went home");
    let k = s.c;
    let b = Rect::new(at.x + 6, r.y + r.h + 6, at.w - 12, 40);
    s.p.plate(b, if front { k.ink } else { k.card }, k.line);
    let (one, two) = if front { (k.card, k.card) } else { (if over { k.red_pen } else { k.ink }, k.mute) };
    let flag = if of.twice { 34 } else { 0 };
    let name = s.fit(&of.title, b.w - 18 - flag, 1);
    s.say(&name, b.x + 9, b.y + 5, one, 1);
    let path = tail(s, &of.path, b.w - 18);
    s.say(&path, b.x + 9, b.y + 22, two, 1);
    if of.twice {
        s.p.rect(b.x + b.w - 40, b.y + 4, 34, 16, k.red);
        s.say("重複", b.x + b.w - 36, b.y + 5, k.on_red, 1);
    }
    let x = Rect::new(r.x + r.w - 26, r.y + 4, 24, 24);
    s.spot(format!("close:{id}"), Kind::Button, x, format!("關閉 {}", of.title), "");
    if over {
        s.p.plate(x, if s.over.starts_with("close") { k.red } else { k.card }, k.line);
        s.p.sprite(&crate::props::CROSS, x.x + 7, x.y + 7, 2, &[(b'a', if s.over.starts_with("close") { k.on_red } else { k.ink })]);
    }
}

fn door(p: &mut Sheet, x: i32, foot: i32, c: [Ink; 4], open: bool) {
    let r = Rect::new(x - 28, foot - 90, 56, 90);
    p.slab(Rect::new(r.x - 6, r.y - 4, r.w + 12, r.h + 4), [0xF0_E4_CC, 0xFF_FA_EC, 0xD2_C2_A2, LINE]);
    p.rect(r.x, r.y, r.w, r.h, if open { 0xFF_DD_8E } else { c[3] });
    let w = if open { 16 } else { r.w - 4 };
    p.slab(Rect::new(r.x + 2, r.y + 2, w, r.h - 2), c);
    if !open {
        for (dx, dy, h) in [(8, 10, 26), (30, 10, 26), (8, 46, 32), (30, 46, 32)] {
            p.rect(r.x + dx, r.y + dy, 18, h, c[2]);
            p.rect(r.x + dx + 2, r.y + dy + 2, 14, h - 4, if dy < 20 { 0xA9_D2_E0 } else { c[0] });
        }
        p.rect(r.x + r.w - 10, r.y + 44, 4, 6, GRAIN[1]);
    }
    p.slab(Rect::new(r.x - 10, foot - 4, r.w + 20, 6), STONE);
}

fn lamp_post(p: &mut Sheet, x: i32, foot: i32, lit: bool) {
    p.rect(x - 2, foot - 110, 6, 110, 0x3A_36_3C);
    p.rect(x, foot - 110, 2, 110, 0x6A_64_6C);
    p.rect(x - 6, foot - 6, 14, 6, 0x3A_36_3C);
    p.rect(x - 12, foot - 124, 26, 28, 0x3A_36_3C);
    p.rect(x - 8, foot - 128, 18, 4, 0x3A_36_3C);
    p.rect(x - 8, foot - 122, 18, 22, 0xDD_E8_E4);
    let _ = (lit, lantern as fn(&mut Sheet, i32, i32, bool));
}
