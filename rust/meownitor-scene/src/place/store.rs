//! 清理: a storehouse. The bin shows how full the disk is; what can go stands in sacks on the shelves, as big as it is, with a tick
//! on those that will. One is taken down, looked at, and all that are ticked go out through the door.

use super::field::tail;
use super::things::{sack, GRAIN};
use crate::art::*;
use crate::props::{back_hung, button, lantern, list, plank, wood};
use crate::told::{bytes, Sack};
use crate::{Now, Wear};
use meowpuut_vista::cats::{Act, Hold};
use meowpuut_vista::dots::hash;
use zijing_kit::stage::{Kind, Stage};
use zijing_kit::ui::Ui;
use zijing_kit::{mix, Ink, Rect, Sheet};

/// The cloth of the sacks, one for each kind there is.
const CLOTH: [Ink; 7] = [0xE2_CB_9E, 0xD0_8A_5C, 0xE8_A8_54, 0x9C_BE_84, 0xC8_D0_8A, 0xB4_BC_CC, 0xD8_A0_A8];
const DECK: i32 = 130;

pub fn paint(s: &mut Stage, now: &mut Now) {
    let (w, h) = (s.p.w, s.p.h);
    let told = now.told;
    let st = &told.store;
    let which = now.desk.disk.min(told.disks.len().saturating_sub(1));
    let disk = &told.disks.get(which).cloned().unwrap_or_default();
    let floor = h - 74;
    let bin = Rect::new(40, 156, 144, floor - 156 + 8);
    let racks = Rect::new(222, 126, w - 222 - 262, ((floor - 120) / DECK).max(2) * DECK);
    let door = Rect::new(w - 214, floor - 262, 176, 268);

    boards(&mut s.p, Rect::new(0, 0, w, floor), 20, true, [0x96_6E_52, 0xAC_84_66, 0x7C_58_42, 0x50_38_2E]);
    s.p.screen(Rect::new(0, 0, w, 150), 0x50_38_2E, |_, y| 0.85 - part(y, 150));
    boards(&mut s.p, Rect::new(0, floor, w, h - floor), 18, false, [0xB8_8C_66, 0xCE_A6_7E, 0x9E_74_52, 0x6A_4A_38]);
    s.p.rect(0, floor - 6, w, 6, WALNUT[3]);
    // the beams under the roof
    s.p.slab(Rect::new(-4, 58, w + 8, 14), WALNUT);
    for x in (-60..w).step_by(260) {
        for (a, b) in [(x, x + 130), (x + 260, x + 130)] {
            s.p.seg((a, 58), (b, -14), 10, WALNUT[3]);
            s.p.seg((a + 2, 58), (b + 2, -14), 4, WALNUT[0]);
        }
    }
    // outside the door
    s.p.rect(door.x - 10, door.y - 10, door.w + 20, door.h + 4, WALNUT[3]);
    s.p.rect(door.x - 8, door.y - 8, door.w + 16, door.h, WALNUT[1]);
    let a = air(now.night);
    s.p.dots(door.x, door.y, door.x + door.w, door.y + 130, |x, y| { let k = part(y - door.y, 130); Some(if 0.7 - k > meowpuut_vista::dots::bayer(x >> 1, y >> 1) { a.top } else { a.mid }) });
    let sun = door.x + 40;
    disc_in(&mut s.p, sun, door.y + 44, 15, now.night);
    let crest = |x: i32| door.y + 104 + ((x as f32 * 0.05).sin() * 10.0) as i32;
    range(&mut s.p, door.x, door.x + door.w, door.y + 150, sun, a.near, a.mark, 12, crest);
    keep_box(&mut s.p, Rect::new(door.x, door.y, door.w, 150));
    lawn(&mut s.p, Rect::new(door.x, door.y + 140, door.w, door.h - 140), 5);
    let cx = door.x + door.w / 2;
    trodden(&mut s.p, Rect::new(door.x, door.y + 140, door.w, door.h - 142), 3, |x, y| (16 + (y - door.y - 140) / 3 - (x - cx - (door.y + door.h - y) / 5).abs()) as f32);
    bush(&mut s.p, door.x + 150, door.y + 160, 18, LEAF);
    bin_(&mut s.p, bin, disk.part(), disk.low);

    shelves(&mut s.p, racks);
    // sacks that wait at the door, the cats at work
    trash(&mut s.p, door.x + 118, floor + 34);
    let busy = st.scanning || !st.working.is_empty();
    let with = Wear { hold: Some(Hold::Lantern), ..Wear::default() };
    let pace = if busy { ((now.t * 0.7).sin() * 120.0) as i32 } else { 0 };
    shadow(&mut s.p, racks.x + 120 + pace, h - 22, 28, 6);
    cat(&mut s.p, MIMI, if busy { Act::Walk } else { Act::Sit }, (racks.x + 120 + pace, h - 22), now.t, busy && (now.t * 0.7).cos() < 0.0, if busy { with } else { Wear::default() }, now.night);
    shadow(&mut s.p, 118, h - 16, 28, 6);
    cat(&mut s.p, MOMO, if busy { Act::Gaze } else { Act::Loaf }, (118, h - 16), now.t + 1.0, false, Wear::default(), now.night);

    let lamps = [Lamp { flat: 0.9, ..Lamp::new(racks.x + racks.w / 4, 130, 330) }, Lamp { flat: 0.9, ..Lamp::new(racks.x + racks.w * 3 / 4, 130, 330) }, Lamp { flat: 1.0, power: 0.8, ..Lamp::new(118, 128, 210) }, Lamp { flat: 1.1, power: 0.7, ..Lamp::new(racks.x + racks.w / 2, h, 460) }];
    night(&mut s.p, now.night, &lamps);
    for l in &lamps[..2] {
        s.p.rect(l.x + 5, 72, 2, 10, 0x3A_30_30);
        lantern(&mut s.p, l.x, 84, now.night);
    }

    // the sacks and their tags
    let across = (racks.w / 116).max(1);
    let each = racks.w / across;
    let n = st.items.len();
    let most = st.items.iter().map(|i| i.size).max().unwrap_or(1);
    list(s, now, "sacks", racks, DECK, (n as i32 + across - 1).div_euclid(across) as usize, |s, now, row, at| {
        s.p.slab(Rect::new(at.x, at.y + 86, at.w, 10), wood(now.night).c);
        for i in 0..across {
            let k = row * across as usize + i as usize;
            let Some(it) = st.items.get(k) else { break };
            thing(s, k, it, Rect::new(at.x + i * each, at.y, each, DECK), st.picked == k + 1, most);
        }
    });
    if n == 0 {
        s.say_in(if st.scanning { "正在翻找" } else { "這裡很乾淨" }, Rect::new(racks.x, racks.y + 20, racks.w, 60), 0xF6_EC_DA, 2);
    }

    // boards
    let b = Rect::new(24, 80, 176, 72);
    for x in [b.x + 20, b.x + b.w - 22] { s.p.rect(x, 72, 2, 18, wood(s.c.night).c[3]); }
    s.spot("disk", Kind::Text, Rect { h: bin.y + bin.h - b.y, ..b }, "磁碟可用", bytes(disk.free));
    let c = plank(s, b);
    let name = s.fit(&disk.name, if told.disks.len() > 1 { 96 } else { 148 }, 1);
    s.say(&name, b.x + 14, b.y + 8, c.small, 1);
    let end = s.say(&bytes(disk.free), b.x + 14, b.y + 22, c.ink, 2);
    s.say("可用", end + 8, b.y + 30, c.small, 1);
    s.say(&format!("用了 {:.0}%，全部 {}", disk.part() * 100.0, bytes(disk.total)), b.x + 14, b.y + 50, c.ink, 1);
    if told.disks.len() > 1 {
        let n = told.disks.len();
        for (to, x, rows) in [((which + n - 1) % n, b.x + 116, &["..a", ".aa", "aaa", ".aa", "..a"]), ((which + 1) % n, b.x + 142, &["a..", "aa.", "aaa", "aa.", "a.."])] {
            let q = Rect::new(x, b.y + 4, 25, 24);
            let t = s.spot(format!("disk:{to}"), Kind::Button, q, told.disks[to].name.clone(), "");
            s.p.plate(q, s.c.card, s.c.line);
            s.p.sprite(rows, q.x + 9, q.y + 7, 2, &[(b'a', if t.over { s.c.red } else { s.c.ink })]);
        }
    }
    // what stands on which shelf
    let n_tabs = st.tabs.len() as i32;
    if n_tabs > 1 {
        let each = even((racks.w + 8) / n_tabs).min(108);
        for (i, t) in (0..).zip(&st.tabs) {
            let q = Rect::new(racks.x - 8 + i * each, 78, each - 4, 34);
            let here = t.id == st.tab;
            let o = s.spot(format!("store:tab:{}", t.id), Kind::Button, q, t.name.clone(), bytes(t.size));
            let k = s.c;
            s.p.plate(q, if here { k.red } else { k.card }, k.line);
            let name = s.fit(&t.name, q.w - 4, 1);
            s.say_in(&name, Rect::new(q.x, q.y + 1, q.w, 18), if here { k.on_red } else if o.over { k.red_pen } else { k.ink }, 1);
            let much = s.fit(&bytes(t.size), q.w - 4, 1);
            s.say_in(&much, Rect::new(q.x, q.y + 15, q.w, 18), if here { k.on_red } else { k.mute }, 1);
        }
    }

    let b = Rect::new(door.x - 10, 84, 196, 44);
    for x in [b.x + 20, b.x + b.w - 22] { s.p.rect(x, 72, 2, 14, c.c[3]); }
    plank(s, b);
    let end = s.say("勾了", b.x + 14, b.y + 16, c.small, 1);
    s.say(&bytes(st.chosen), end + 10, b.y + 9, c.red, 2);
    let light = 0xF6_EC_DA;
    let x = door.x - 10;
    if st.working.is_empty() {
        if st.chosen_count > 0 { button(s, "store:go", Rect::new(x, 136, 196, 36), &format!("清掉 {} 件", st.chosen_count), true); } else { s.say_in(if st.scanning { "邊找邊勾好建議的" } else { "還沒勾東西" }, Rect::new(x, 136, 196, 36), light, 1); }
    } else {
        let word = s.fit(&st.working, 180, 1);
        s.say_in(&word, Rect::new(x, 136, 196, 36), light, 1);
    }
    button(s, "store:suggest", Rect::new(x, 180, 94, 30), "勾建議的", false);
    button(s, "store:none", Rect::new(x + 102, 180, 94, 30), "都不勾", false);
    button(s, "store:scan", Rect::new(x, 218, 94, 30), if st.scanning { "翻找中" } else { "重新掃描" }, false);
    let small = if st.scanning && n > 0 { format!("{n} 件了") } else { s.fit(&st.scanned, 90, 1) };
    s.say(&small, x + 106, 226, light, 1);
    if st.trashed > 0 {
        s.say(&format!("垃圾桶裡有清掉的 {}", bytes(st.trashed)), x + 2, 262, light, 1);
        button(s, "store:back", Rect::new(x, 282, 94, 30), "放回去", false);
        button(s, "store:forget", Rect::new(x + 102, 282, 94, 30), "永久刪除", false);
    }
    if st.freed > 0 { s.say(&format!("到現在多出 {}", bytes(st.freed)), x + 2, if st.trashed > 0 { 320 } else { 262 }, light, 1); }
    back_hung(s, w - 160, 28, 0);
    if let Some(it) = st.picked.checked_sub(1).and_then(|i| st.items.get(i)) { tag(s, it, Rect::new(door.x - 26, floor - 314, 216, 326)); }
}

/// One sack over its tag; what must not be thrown out unseen is in a locked box.
fn thing(s: &mut Stage, k: usize, it: &Sack, at: Rect, picked: bool, most: u64) {
    let c = s.c;
    let t = s.spot(format!("sack:{k}"), Kind::Button, at, it.name.clone(), bytes(it.size));
    let gb = it.size as f32 / 1_073_741_824.0;
    let r = ((11.0 + gb.sqrt() * 8.0) as i32).clamp(12, 40);
    let lift = if t.over || picked { 6 } else { 0 };
    let (x, foot) = (at.x + at.w / 2, at.y + 87 - lift);
    let ink = CLOTH[it.hue % CLOTH.len()];
    let ink = if c.night { mix(ink, 0x5A_4A_60, 0.35) } else { ink };
    if it.locked {
        let r = r.max(22);
        let (bw, bh) = (even(r * 2 + 6), even(r * 3 / 2 + 6));
        let q = Rect::new(even(x - bw / 2), foot - bh, bw, bh);
        s.p.slab(q, if c.night { wood(true).c } else { OAK });
        for i in 1..3 { s.p.rect(q.x + 2, q.y + bh * i / 3, bw - 4, 2, if c.night { 0x24_1D_2C } else { OAK[2] }); }
        s.p.rect(x - 7, foot - bh / 2 - 6, 14, 12, 0x3A_36_3C);
        s.p.rect(x - 5, foot - bh / 2 - 12, 10, 6, 0x3A_36_3C);
        s.p.rect(x - 3, foot - bh / 2 - 10, 6, 4, OAK[0]);
        s.p.rect(x - 1, foot - bh / 2 - 2, 2, 4, GOLD);
    } else {
        sack(&mut s.p, x, foot, r, ink);
        let word = it.word.as_str();
        if s.t.width(word, 1) + 8 < r * 2 { s.say_in(word, Rect::new(x - r, foot - r * 4 / 5 - 6, r * 2, 14), 0x3A_24_1C, 1); }
    }
    // the tick: on what will go; none where nothing can
    if !it.locked && !it.kept && it.busy.is_empty() {
        let q = Rect::new(at.x + at.w - 32, at.y + 6, 24, 24);
        let o = s.spot(format!("sack:{k}:tick"), Kind::Button, q, format!("勾{}", it.name), if it.on { "勾了" } else { "沒勾" });
        s.p.plate(q, if it.on { c.red } else { c.card }, c.line);
        if it.on { s.p.sprite(&["......a", ".....aa", "a...aa.", "aa.aa..", ".aaa...", "..a...."], q.x + 5, q.y + 6, 2, &[(b'a', c.on_red)]); } else if o.over { s.p.rect(q.x + 8, q.y + 8, 8, 8, c.red); }
    } else if !it.locked {
        // somebody is at it, or it is to stay
        let word = if it.kept { "留著" } else { "使用中" };
        let q = Rect::new(even(at.x + at.w - s.t.width(word, 1) - 16), at.y + 8, even(s.t.width(word, 1) + 12), 20);
        s.p.plate(q, c.card, c.line);
        s.say_in(word, q, c.mute, 1);
    }
    // the tag on the edge of the board
    let r = Rect::new(at.x + 4, at.y + 88, at.w - 8, 38);
    s.p.plate(r, if picked { c.red } else { c.card }, c.line);
    let (a, b) = if picked { (c.on_red, c.on_red) } else { (c.ink, c.mute) };
    let name = s.fit(&it.name, r.w - 10, 1);
    s.say(&name, r.x + 6, r.y + 4, if t.over && !picked { c.red_pen } else { a }, 1);
    let x = s.say(&bytes(it.size), r.x + 6, r.y + 20, b, 1) + 8;
    let long = even(((r.x + r.w - 8 - x) as f64 * it.size as f64 / most.max(1) as f64).round() as i32).max(2);
    s.p.rect(even(x), r.y + 23, long, 6, if picked { c.on_red } else { c.blue });
}

/// What has been taken down.
fn tag(s: &mut Stage, it: &Sack, r: Rect) {
    let c = s.c;
    s.spot("paper", Kind::Text, r, it.name.clone(), format!("{} {} {}", it.path, it.age, it.after).trim().to_owned());
    Ui { p: &mut s.p, t: s.t, c }.card(r);
    s.p.rect(r.x + r.w / 2 - 4, r.y - 4, 8, 8, c.line);
    s.p.rect(r.x + r.w / 2 - 2, r.y - 2, 4, 4, c.red);
    let shut = Rect::new(r.x + r.w - 30, r.y + 8, 22, 22);
    s.spot("sack:0:off", Kind::Button, shut, "放回架上", "");
    s.p.sprite(&crate::props::CROSS, shut.x + 6, shut.y + 6, 2, &[(b'a', c.mute)]);
    let wide = r.w - 32;
    let e = s.say(&it.word, r.x + 16, r.y + 14, c.mute, 1);
    let age = s.fit(&it.age, shut.x - e - 14, 1);
    s.say(&age, e + 10, r.y + 14, c.mute, 1);
    let name = s.fit(&it.name, wide, 1);
    s.say(&name, r.x + 16, r.y + 34, c.ink, 1);
    s.say(&bytes(it.size), r.x + 16, r.y + 52, c.ink, 2);
    let mut rest = it.path.as_str();
    for i in 0..2 {
        if rest.is_empty() { break; }
        if i == 1 { let last = tail(s, rest, wide); s.say(&last, r.x + 16, r.y + 84 + i * 16, c.mute, 1); break; }
        let mut n = rest.len();
        while s.t.width(&rest[..n], 1) > wide { n = rest[..n].char_indices().next_back().map_or(0, |(i, _)| i); }
        s.say(&rest[..n], r.x + 16, r.y + 84 + i * 16, c.mute, 1);
        rest = &rest[n..];
    }
    s.p.rule(r.x + 16, r.y + 122, wide, c.shade);
    let said: Vec<String> = crate::props::lines(&it.after, |t| s.t.width(t, 1) <= wide).into_iter().map(str::to_owned).collect();
    for (i, l) in (0..4).zip(&said) { s.say(l, r.x + 16, r.y + 130 + i * 17, if it.busy.is_empty() { c.ink } else { c.red_pen }, 1); }
    let y = r.y + 206;
    button(s, "sack:show", Rect::new(r.x + 16, y, wide, 30), "在 Finder 顯示", false);
    if it.locked {
        s.say_in("要不要留，自己決定", Rect::new(r.x + 16, y + 38, wide, 30), c.mute, 1);
        return;
    }
    button(s, "sack:keep", Rect::new(r.x + 16, y + 36, wide, 30), if it.kept { "不用留著" } else { "一直留著" }, false);
    if !it.kept && it.busy.is_empty() { button(s, "sack:throw", Rect::new(r.x + 16, y + 72, wide, 34), "只清這件", true); }
}

fn shelves(p: &mut Sheet, r: Rect) {
    boards(p, Rect::new(r.x - 8, r.y - 8, r.w + 24, r.h + 14), 30, true, [0x62_46_3A, 0x6E_50_43, 0x56_3C_32, 0x40_2C_26]);
    p.screen(Rect::new(r.x - 8, r.y - 8, r.w + 24, 14), 0x40_2C_26, |_, _| 0.6);
    for y in (r.y..r.y + r.h).step_by(DECK as usize) {
        p.slab(Rect::new(r.x - 6, y + 86, r.w + 20, 10), OAK);
        p.screen(Rect::new(r.x - 6, y + 96, r.w + 20, 8), 0x3A_28_22, |_, _| 0.6);
    }
    for x in [r.x - 14, r.x + r.w + 16] { p.slab(Rect::new(x, r.y - 14, 10, r.h + 40), WALNUT); }
}

/// The bin of the disk, open at the front behind glass.
fn bin_(p: &mut Sheet, r: Rect, full: f32, low: bool) {
    shadow(p, r.x + r.w / 2 + 8, r.y + r.h, r.w * 3 / 5, 9);
    boards(p, r, 12, true, OAK);
    for y in [r.y, r.y + r.h / 2, r.y + r.h - 10] { p.slab(Rect::new(r.x - 4, y, r.w + 8, 10), [0x7A_76_7C, 0xA8_A4_AA, 0x5C_58_60, 0x3A_36_3C]); }
    let g = Rect::new(r.x + 30, r.y + 22, r.w - 60, r.h - 46);
    p.rect(g.x - 4, g.y - 4, g.w + 8, g.h + 8, LINE);
    let level = g.y + g.h - even((g.h as f32 * full.clamp(0.0, 1.0)) as i32);
    p.dots(g.x, g.y, g.x + g.w, g.y + g.h, |x, y| {
        let crest = level + ((x as f32 * 0.09).sin() * 3.0) as i32;
        let c = if low { [RED, 0xE0_73_58, 0xA8_3D_2D, 0] } else { GRAIN };
        Some(if y < crest { if (x + y) % 60 < 8 { 0xF6_FA_F6 } else { 0xD6_E4_E2 } } else if y < crest + 4 { c[1] } else { c[if hash(x, y, 7) < 0.2 { 1 } else if hash(x, y, 8) < 0.34 { 2 } else { 0 }] })
    });
    for k in 1..10 { let y = g.y + g.h * k / 10; p.rect(g.x + g.w - if k == 5 { 18 } else { 10 }, even(y), if k == 5 { 18 } else { 10 }, 2, LINE); }
    // the spout
    p.slab(Rect::new(r.x + r.w / 2 - 12, r.y + r.h - 16, 24, 18), WALNUT);
}

/// The bin by the door.
fn trash(p: &mut Sheet, x: i32, foot: i32) {
    shadow(p, x + 24, foot, 30, 6);
    p.dots(x, foot - 48, x + 40, foot, |i, j| {
        let k = j - (foot - 48);
        (i >= x + k / 12 && i < x + 40 - k / 12).then(|| if i < x + 2 + k / 12 || i >= x + 38 - k / 12 || k > 45 { 0x3A_36_3C } else if (i - x) % 8 < 2 { 0x7E_88_90 } else if i < x + 12 { 0xC4_CC_D0 } else { 0xA0_AA_B2 })
    });
    p.slab(Rect::new(x - 4, foot - 56, 48, 10), [0xA0_AA_B2, 0xD4_DA_DE, 0x7E_88_90, 0x3A_36_3C]);
    p.rect(x + 14, foot - 60, 12, 4, 0x3A_36_3C);
}

fn disc_in(p: &mut Sheet, x: i32, y: i32, r: i32, dark: bool) {
    p.oval(x, y, r, r, |_, _, _| Some(if dark { 0xF4_EC_D8 } else { 0xD9_5B_3C }));
}

/// A part of the sheet that has its own light.
pub fn keep_box(p: &mut Sheet, r: Rect) {
    let w = p.w;
    for y in r.y.max(0)..(r.y + r.h).min(p.h) {
        for c in &mut p.px[(y * w + r.x.max(0)) as usize..(y * w + (r.x + r.w).min(w)) as usize] { *c = *c & 0xff_ffff | 0xfe00_0000; }
    }
}
