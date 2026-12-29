//! What floats over other windows: a rod with the menu bar's programs hung on it, the windows of Finder on a sill, a plate with the
//! path, and the signpost it unfolds to. They have no ground: what is not painted is seen through.

use super::field::tail;
use super::line::DYE;
use crate::art::*;
use crate::props::{button, field, icon, plank, stake, wood};
use crate::told::Told;
use crate::{Now, Wear};
use meowpuut_vista::cats::Act;
use zijing_kit::stage::{Kind, Stage};
use zijing_kit::{mix, Rect, Type};

const EACH: i32 = 50;
/// A measurement on the rod.
const TAG: i32 = 86;

pub fn island_size(told: &Told, most: i32) -> (i32, i32) {
    let n = told.washing.cloths.len().max(3) as i32;
    ((n * EACH + 138 + told.tags.len() as i32 * TAG).min(most.min(980)), 128)
}

/// The programs of the menu bar on a rod.
pub fn island(s: &mut Stage, now: &mut Now) {
    let (w, l, c, k) = (s.p.w, &now.told.washing, wood(s.c.night), s.c);
    let rod = 40;
    let ends = (12, w - 100);
    let tags = (now.told.tags.len() as i32 * TAG).min((ends.1 - ends.0) / 2);
    for (i, f) in (0..tags / TAG).zip(&now.told.tags) {
        let q = Rect::new(ends.0 + 8 + i * TAG, rod + 10, TAG - 8, 42);
        s.spot(format!("tag:{}", f.name), Kind::Text, q, f.name.clone(), f.said.clone());
        for x in [q.x + 8, q.x + q.w - 10] { s.p.rect(x, rod + 2, 2, 10, k.line); }
        s.p.plate(q, k.card, k.line);
        s.say_in(&f.name, Rect { h: 20, y: q.y + 2, ..q }, k.mute, 1);
        s.say_in(&f.said, Rect { h: 20, y: q.y + 20, ..q }, k.ink, 1);
    }
    let at = Rect::new(ends.0 + 8 + tags, rod - 4, ends.1 - ends.0 - 16 - tags, 66);
    let n = l.cloths.len() as i32;
    let most = (n * EACH - at.w).max(0);
    let gone = now.desk.scroll.get("island").copied().unwrap_or(0).clamp(0, most) & !1;
    now.desk.scroll.insert("island".into(), gone);
    s.spot("over:island", Kind::Scroll, Rect::new(0, rod - 6, w, 80), "", format!("{gone}/{most}"));
    let mut said = String::new();
    for (i, g) in (0..).zip(&l.cloths) {
        let x = at.x + i * EACH - gone;
        if x < at.x - 4 || x + EACH > at.x + at.w + 6 { continue; }
        let t = s.spot(format!("cloth:{}", g.id), Kind::Button, Rect::new(x, rod - 2, EACH, 60), g.name.clone(), if g.pinned { "排在前面" } else { "" });
        let y = rod + 8 + if t.over { 4 } else { 0 };
        let mut dye = DYE[g.name.bytes().fold(5_usize, |h, b| (h * 31 + b as usize) % 997) % 6];
        if s.c.night { dye = dye.map(|c| mix(c, 0x22_2C_5C, 0.62)); }
        let q = Rect::new(x + 3, y, 44, 44);
        s.p.rect(q.x, q.y, q.w, q.h + 2, if s.c.night { 0x10_14_2C } else { dye[2] });
        s.p.rect(q.x + 2, q.y + 2, q.w - 4, q.h - 2, dye[0]);
        s.p.rect(q.x + q.w - 8, q.y + 2, 6, q.h - 2, dye[1]);
        for j in (q.x..q.x + q.w).step_by(8) { s.p.rect(j, q.y + q.h + 2, 4, 2, dye[2]); }
        icon(s, now, &g.id, &g.name, x + 9, y + 7, 2);
        for dx in [8, 36] {
            let col = if g.pinned { [k.red, k.red_low] } else { [0xE2_BE_8A, 0x8A_5E_3E] };
            s.p.rect(x + dx, rod - 4, 6, y - rod + 10, col[1]);
            s.p.rect(x + dx, rod - 4, 4, y - rod + 8, col[0]);
        }
        if t.over { said = g.name.clone(); }
    }
    s.p.rect(ends.0, rod, ends.1 - ends.0, 6, c.c[3]);
    s.p.rect(ends.0, rod, ends.1 - ends.0, 2, c.c[1]);
    for x in [ends.0 - 6, ends.1 - 4] { s.p.slab(Rect::new(x, rod - 5, 12, 16), c.c); }
    if n == 0 { said = "沒有別的程式".into(); }
    // whoever lies on the rod: laid in a sheet of its own, it brings its own outline
    cat(&mut s.p, MIMI, Act::Loaf, (ends.1 - 40, rod), now.t, true, Wear::default(), s.c.night);
    let r = Rect::new(ends.1 + 16, rod - 8, 76, 30);
    s.p.rect(r.x - 10, rod, 12, 4, c.c[3]);
    button(s, "go:line", r, "整理", false);
    if !said.is_empty() {
        let wide = even(s.t.width(&said, 1) + 24).min(at.w);
        let over = l.cloths.iter().position(|g| s.over == format!("cloth:{}", g.id)).unwrap_or(0) as i32;
        let x = even((at.x + over * EACH - gone + EACH / 2 - wide / 2).clamp(4, (w - wide - 4).max(4)));
        let r = Rect::new(x, 102, wide, 24);
        s.p.plate(r, k.card, k.line);
        s.say_in(&said, r, k.ink, 1);
    }
    now.desk.beat = if s.over.is_empty() { 500 } else { 0 };
}

fn pane_wide(t: &mut Type, title: &str) -> i32 {
    even((t.width(title, 1) + 30).clamp(72, 168))
}

pub fn sill_size(t: &mut Type, told: &Told, most: i32) -> (i32, i32) {
    let all: i32 = told.house.panes.iter().map(|p| pane_wide(t, &p.title) + 6).sum();
    let twice = told.house.panes.iter().any(|p| p.twice);
    ((all.max(140) + 60 + 3 * 72 + if twice { 72 } else { 0 }).min(most.min(960)), 66)
}

/// The windows of Finder side by side, in a piece of the house's wall.
pub fn sill(s: &mut Stage, now: &mut Now) {
    let (w, h, k) = (s.p.w, s.p.h, s.c);
    let told = now.told;
    let dark = s.c.night;
    let tone = |c: [u32; 4]| if dark { c.map(|c| mix(c, 0x1A_20_44, 0.62)) } else { c };
    let r = Rect::new(6, 8, w - 12, h - 20);
    courses(&mut s.p, r, 20, 10, tone([0xD0_8C_70, 0xDE_A2_86, 0xBC_76_5C, 0xAA_68_52]), |_, _| true);
    let trim = tone([0xF0_E4_CC, 0xFF_FA_EC, 0xD2_C2_A2, LINE]);
    s.p.slab(Rect::new(0, 2, w, 10), trim);
    s.p.slab(Rect::new(0, h - 16, w, 12), trim);
    let twice = told.house.panes.iter().any(|p| p.twice);
    let mut acts = vec![("plate:open", "路徑"), ("panes:merge", "合成分頁"), ("panes:tile", "並排")];
    if twice { acts.push(("panes:dedup", "關掉重複")); }
    let from = w - 40 - acts.len() as i32 * 72;
    let mut x = 16;
    if told.house.panes.is_empty() { s.say("沒有開著的視窗", x, 24, if dark { 0xF6_EC_DA } else { 0x1E_1C_1A }, 1); }
    for p in &told.house.panes {
        let wide = pane_wide(s.t, &p.title);
        if x + wide > from - 6 { break; }
        let q = Rect::new(x, 14, wide, 34);
        let t = s.spot(format!("pane:{}", p.id), Kind::Button, q, p.title.clone(), p.path.clone());
        let shut = Rect::new(q.x + q.w - 20, q.y + 6, 18, 22);
        let over = t.over || s.over == format!("close:{}", p.id);
        s.p.plate(q, if p.front { 0xFF_E2_9A } else if dark { 0x2C_3C_70 } else { 0xD6_EA_EE }, if dark { 0x10_14_2C } else { LINE });
        s.p.rect(q.x + 2, q.y + 2, q.w - 4, 4, trim[0]);
        let ink = if p.front || !dark { 0x1E_1C_1A } else { 0xF6_EC_DA };
        let name = s.fit(&p.title, q.w - if over { 32 } else { 18 }, 1);
        s.say(&name, q.x + 9, q.y + 12, ink, 1);
        if p.twice && !over { s.p.rect(q.x + q.w - 10, q.y + 10, 6, 6, k.red); }
        if over {
            let t = s.spot(format!("close:{}", p.id), Kind::Button, shut, format!("關閉 {}", p.title), "");
            s.p.sprite(&crate::props::CROSS, shut.x + 4, shut.y + 8, 2, &[(b'a', if t.over { k.red } else { ink })]);
        }
        x += wide + 6;
    }
    for (i, (id, word)) in (0..).zip(acts) { button(s, id, Rect::new(from + i * 72, 15, 68, 32), word, i == 0); }
    let q = Rect::new(w - 34, 18, 24, 26);
    let t = s.spot("sill:shut", Kind::Button, q, "收起", "");
    s.p.plate(q, k.card, k.line);
    s.p.sprite(&crate::props::CROSS, q.x + 7, q.y + 8, 2, &[(b'a', if t.over { k.red } else { k.ink })]);
}

/// Where Finder is, on a small plate in its title bar.
pub fn plate(s: &mut Stage, now: &mut Now) {
    let (w, k) = (s.p.w, s.c);
    let p = &now.told.path;
    let r = Rect::new(4, 5, w - 8, 30);
    let t = s.spot("plate:open", Kind::Button, r, "路徑", p.path.clone());
    let over = !s.over.is_empty() || p.copied;
    s.p.plate(r, k.card, if t.over { k.red } else { k.line });
    s.p.sprite(&["aaa....", "bbbbbbb", "bccccccb", "bccccccb", "bccccccb", "bbbbbbbb"], r.x + 9, r.y + 8, 2, &[(b'a', 0x3E_78_A8), (b'b', 0x3E_78_A8), (b'c', 0x8E_C2_E6)]);
    let word = tail(s, if p.path.is_empty() { "~/" } else { &p.path }, r.w - 40 - if over { 56 } else { 0 });
    s.say(&word, r.x + 32, r.y + 8, k.ink, 1);
    if over {
        for (i, (id, name)) in (0..).zip([("path:up", "上一層"), ("path:copy", "拷貝路徑")]) {
            let q = Rect::new(r.x + r.w - 56 + i * 27, r.y + 3, 25, 24);
            let t = s.spot(id, Kind::Button, q, name, "");
            let c = if i == 1 && p.copied { k.green } else if t.over { k.red } else { k.ink };
            let rows: &[&str] = match i { 0 => &["...a...", "..aaa..", ".a.a.a.", "...a...", "...a..."], _ if p.copied => &["......a", ".....a.", "a...a..", ".a.a...", "..a...."], _ => &["aaaaa..", "a...a..", "a.aaaaa", "aaa...a", "..a...a", "..aaaaa"] };
            s.p.sprite(rows, q.x + 6, q.y + 6, 2, &[(b'a', c)]);
        }
    }
}

/// The path unfolded: a signpost with a board for every way that fits what is written.
pub fn post(s: &mut Stage, now: &mut Now) {
    let (w, h, k, c) = (s.p.w, s.p.h, s.c, wood(s.c.night));
    let p = &now.told.path;
    let r = Rect::new(6, 6, w - 12, h - 14);
    s.p.plate(r, k.paper, k.line);
    // a little ground for the post to stand in
    let grass = if s.c.night { [0x2A_44_4E, 0x36_56_5C, 0x22_38_46] } else { [MEADOW[0], MEADOW[1], MEADOW[2]] };
    s.p.dots(r.x + 2, r.y + r.h - 26, r.x + r.w - 2, r.y + r.h - 2, |x, y| {
        let n = meowpuut_vista::dots::hash(x >> 2, y >> 1, 3);
        (y > r.y + r.h - 22 || n < 0.5).then_some(grass[if n < 0.2 { 1 } else if n < 0.5 { 2 } else { 0 }])
    });
    let x = r.x + 30;
    stake(s, x, r.y + 70, r.h - 84);
    s.p.rect(x + 6, r.y + 70, 4, r.h - 84, c.c[3]);
    // where to
    let b = Rect::new(r.x + 12, r.y + 12, r.w - 24, 40);
    plank(s, b);
    field(s, "text:path", Rect::new(b.x + 38, b.y + 6, b.w - 190, 28), "路徑", "~/Documents");
    let q = Rect::new(b.x + 8, b.y + 8, 24, 24);
    let t = s.spot("path:up", Kind::Button, q, "上一層", "");
    s.p.sprite(&["...a...", "..aaa..", ".aaaaa.", "...a...", "...a...", "...a..."], q.x + 5, q.y + 6, 2, &[(b'a', if t.over { c.red } else { c.ink })]);
    let x1 = b.x + b.w;
    button(s, "path:copy", Rect::new(x1 - 146, b.y + 6, 42, 28), if p.copied { "好了" } else { "拷貝" }, false);
    button(s, "path:tab", Rect::new(x1 - 100, b.y + 6, 42, 28), "分頁", false);
    button(s, "path:go", Rect::new(x1 - 54, b.y + 6, 46, 28), "前往", true);
    let mut y = r.y + 62;
    if !p.wrong.is_empty() {
        s.p.rect(x + 22, y + 3, 4, 12, k.red);
        s.say(&p.wrong, x + 32, y + 3, k.red_pen, 1);
        y += 22;
    }
    let mut mx = x + 22;
    for m in &p.marks {
        let wide = even(s.t.width(&m.name, 1) + 20);
        if mx + wide > r.x + r.w - 10 { break; }
        let q = Rect::new(mx, y, wide, 24);
        let t = s.spot(format!("way:{}", m.path), Kind::Button, q, m.name.clone(), m.path.clone());
        s.p.plate(q, k.card, k.line);
        s.say_in(&m.name, q, if t.over { k.red_pen } else { k.ink }, 1);
        mx += wide + 6;
    }
    y += 34;
    for (i, g) in p.rows.iter().enumerate() {
        let y = y + i as i32 * 32;
        if y + 28 > r.y + r.h - 10 { break; }
        let on = !p.been && i == p.at;
        let at = Rect::new(x - 16, y, r.w - 44, 28);
        let t = s.spot(format!("way:{}", g.path), Kind::Button, at, g.name.clone(), g.path.clone());
        let name = s.fit(&g.name, 210, 1);
        let wide = even(s.t.width(&name, 1) + 44);
        let q = Rect::new(at.x + if on { 6 } else { 0 }, y, wide, 26);
        s.p.slab(q, c.c);
        for j in (0..26).step_by(2) {
            let long = even(12 - (j - 12_i32).abs());
            s.p.rect(q.x + q.w - 2, q.y + j, long + 2, 2, c.c[3]);
            if j > 0 && j < 24 { s.p.rect(q.x + q.w - 2, q.y + j, long.max(2), 2, c.c[0]); }
        }
        s.p.rect(q.x + 22, q.y + 12, 2, 2, c.c[3]);
        s.say(&name, q.x + 32, q.y + 6, if on || t.over { c.red } else { c.ink }, 1);
        let path = tail(s, &g.path, at.x + at.w - q.x - q.w - 90);
        s.say(&path, q.x + q.w + 20, q.y + 6, k.mute, 1);
        if on { s.t.write_to(&mut s.p, "Tab  ↵", at.x + at.w - 4, q.y + 6, k.ink, 1); }
    }
}
