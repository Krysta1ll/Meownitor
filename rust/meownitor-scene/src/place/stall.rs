//! 帳單: the counter of a stall at the market. What is left of the credit hangs on a board and stands beside it in coins; the ledger
//! lies open, a ribbon for each part of it.

use crate::art::*;
use crate::props::{back_hung, button, form, list, plank, toggle, wood};
use crate::told::{Bill, Told};
use crate::{Now, Wear};
use meowpuut_vista::cats::{Act, Glasses};
use meowpuut_vista::dots::hash;
use zijing_kit::stage::{Kind, Stage};
use zijing_kit::{mix, Ink, Rect, Sheet};

pub fn paint(s: &mut Stage, now: &mut Now) {
    let (w, h) = (s.p.w, s.p.h);
    let told = now.told;
    let b = &told.bill;
    let shelf = 190;
    let desk = h - 46;
    boards(&mut s.p, Rect::new(0, 0, w, shelf), 22, true, [0x8E_66_4C, 0xA5_7B_5E, 0x75_51_3D, 0x4E_35_2C]);
    s.p.screen(Rect::new(0, 40, w, 80), 0x4E_35_2C, |_, y| 0.75 - part(y - 40, 80));
    boards(&mut s.p, Rect::new(0, shelf, w, h - shelf), 26, false, [0x7C_58_44, 0x92_6B_53, 0x66_47_38, 0x46_30_29]);
    // the shelf, the counter
    s.p.slab(Rect::new(-4, shelf - 8, w + 8, 12), OAK);
    s.p.screen(Rect::new(0, shelf + 4, w, 14), 0x3A_28_24, |_, y| 0.8 - part(y - shelf, 18));
    s.p.slab(Rect::new(-4, desk, w + 8, 14), OAK);
    boards(&mut s.p, Rect::new(0, desk + 14, w, h - desk), 18, true, WALNUT);
    for x in [0, w - 18] {
        s.p.slab(Rect::new(x, 20, 18, h), WALNUT);
        s.p.rect(x + 4, 24, 4, h, WALNUT[1]);
    }

    // what stands on the shelf
    let coins = Rect::new(404, shelf - 74, 12 * 16, 66);
    let cal = Rect::new(even(w / 2 + 62).max(632), 74, 92, 98);
    stacks(&mut s.p, coins, told.coins, b.low);
    let cx = (cal.x + cal.w + (w - 196)) / 2;
    // in a narrow window there is no room beside the calendar
    let roomy = w - 196 - cal.x - cal.w > 150;
    if roomy { abacus(&mut s.p, cx + 26, shelf - 8); }
    let book = Rect::new(36, shelf + 34, w - 72, desk - shelf - 28);
    let busy = !b.busy.is_empty();
    cat(&mut s.p, MOMO, if busy { Act::Type } else { Act::Sit }, if roomy { (cx - 20, shelf - 8) } else { (book.x + 150, book.y - 2) }, now.t, !roomy, Wear { glasses: Some(Glasses::Round), ..Wear::default() }, now.night);
    volume(&mut s.p, book);
    cat(&mut s.p, MIMI, Act::Sleep, (book.x + 70, book.y - 2), now.t + 0.6, false, Wear::default(), now.night);

    let light = [Lamp { flat: 1.0, ..Lamp::new(388, 92, 220) }, Lamp { flat: 1.0, ..Lamp::new(cal.x - 26, 92, 170) }, Lamp { flat: 1.0, ..Lamp::new(w - 210, 92, 210) }, Lamp { power: 0.75, flat: 1.6, ..Lamp::new(w / 2, h - 30, 520) }];
    night(&mut s.p, now.night, &light);
    awning_night(&mut s.p, w, now.night);
    for l in &light[..3] { paper_lantern(&mut s.p, l.x, 52, now.night, (now.t * 0.9 + l.x as f32).sin()); }

    board(s, told);
    calendar(s, b, cal);
    let bx = w - 178;
    button(s, "bill:sync", Rect::new(bx, 92, 72, 34), if busy { &b.busy } else { "同步" }, true);
    button(s, "bill:csv", Rect::new(bx + 80, 92, 72, 34), "匯出", false);
    let small = s.fit(&b.synced, 152, 1);
    s.say(&small, bx, 134, 0xF2_E2_C4, 1);
    let small = s.fit(&b.source, 152, 1);
    s.say(&small, bx, 152, 0xF2_E2_C4, 1);
    back_hung(s, w - 176, 58, 40);

    // the open ledger
    pages(s, now, b, book);
}

/// The two pages, and the ribbons that open its parts.
fn pages(s: &mut Stage, now: &mut Now, b: &Bill, r: Rect) {
    let c = s.c;
    let half = r.w / 2;
    for x in [r.x + 6, r.x + half + 2] {
        s.p.rect(x, r.y + 6, half - 8, r.h - 14, c.line);
        s.p.rect(x + 2, r.y + 8, half - 12, r.h - 18, c.card);
    }
    // the fold between them
    for (i, k) in (0..).zip([0.55, 0.38, 0.22, 0.10]) {
        for x in [r.x + half - 4 - i * 4, r.x + half + 4 + i * 4] {
            s.p.screen(Rect::new(x, r.y + 8, 4, r.h - 18), c.shade, |_, _| k);
        }
    }
    for (i, word) in ["服務", "抵免額", "連線"].into_iter().enumerate() {
        let wide = 84;
        let x = r.x + r.w - 26 - (3 - i as i32) * (wide + 6);
        let on = now.desk.tab == i;
        let at = Rect::new(x, r.y - if on { 22 } else { 16 }, wide, if on { 32 } else { 24 });
        let t = s.spot(format!("tab:{i}"), Kind::Button, at, word, if on { "1" } else { "" });
        s.p.plate(Rect { h: at.h + 2, ..at }, if on { c.card } else if c.night { 0x26_33_5E } else { [0xE4_C9_9A, 0xC9_D8_BE, 0xBF_D4_E2][i] }, c.line);
        if on { s.p.rect(at.x + 2, r.y + 8, at.w - 4, 4, c.card); }
        s.say_in(word, Rect { h: 22, y: at.y + 2, ..at }, if on || t.over { c.red_pen } else { c.ink }, 1);
    }
    let left = Rect::new(r.x + 26, r.y + 22, half - 54, r.h - 44);
    let right = Rect::new(r.x + half + 26, r.y + 22, half - 58, r.h - 44);
    if !b.ready {
        s.say_in("帳本翻開中", left, c.mute, 2);
        return;
    }
    let mut left = left;
    for a in b.alerts.iter().take(3) {
        s.spot(format!("alert:{}", a.id), Kind::Text, Rect::new(left.x, left.y, left.w, 20), a.name.clone(), a.note.clone());
        let word = s.fit(&a.name, 150, 1);
        s.p.rect(left.x, left.y, 4, 16, if a.red { c.red } else { c.gold });
        let x = s.say(&word, left.x + 12, left.y + 2, if a.red { c.red_pen } else { c.ink }, 1);
        let note = s.fit(&a.note, left.x + left.w - x - 12, 1);
        s.say(&note, x + 10, left.y + 2, c.mute, 1);
        left = Rect::new(left.x, left.y + 22, left.w, left.h - 22);
    }
    match now.desk.tab {
        0 => { month(s, b, left); services(s, now, b, right); }
        1 => { given(s, now, b, left); grants(s, now, b, right); }
        _ => { link(s, now, b, left); settings(s, now, b, right); }
    }
}

fn head(s: &mut Stage, r: Rect, word: &str, more: &str) {
    let c = s.c;
    s.say(word, r.x, r.y, c.ink, 1);
    s.t.write_to(&mut s.p, more, r.x + r.w, r.y, c.mute, 1);
    s.p.rect(r.x, r.y + 18, r.w, 2, c.line);
}

/// The month: what it comes to, day by day, project by project.
fn month(s: &mut Stage, b: &Bill, r: Rect) {
    let c = s.c;
    head(s, r, &b.month, &b.account);
    let mut y = r.y + 28;
    let last = b.sums.len().saturating_sub(1);
    for (i, l) in b.sums.iter().enumerate() {
        s.spot(format!("sum:{i}"), Kind::Text, Rect::new(r.x, y, r.w, 18), l.name.clone(), l.value.clone());
        s.say(&l.name, r.x, y, if i == last { c.ink } else { c.mute }, 1);
        let col = if l.red { c.red_pen } else { c.ink };
        if i == last {
            let x = s.t.write_to(&mut s.p, &l.value, r.x + r.w, y - 2, col, 2);
            for k in [26, 30] { s.p.rect(x, y + k, r.x + r.w - x, 2, c.line); }
        } else {
            let x = s.t.write_to(&mut s.p, &l.value, r.x + r.w, y, col, 1);
            let from = r.x + s.t.width(&l.name, 1) + 8;
            (0..(x - 8 - from) / 6).for_each(|k| s.p.rect(from + k * 6, y + 9, 2, 1, c.shade));
        }
        y += if i == last { 40 } else { 20 };
    }
    let foot = r.y + r.h;
    let shares = b.projects.len().min(((foot - y - 110) / 34).max(0) as usize) as i32;
    if !b.days.is_empty() && foot - y > 90 {
        let high = (foot - y - 44 - shares * 34).clamp(40, 150);
        let n = b.days.len() as i32;
        let each = ((r.w - 2) / n.max(1)).clamp(6, 22) & !1;
        let mut x = s.say("每天", r.x, y + 6, c.ink, 1) + 14;
        for (name, paid) in [("抵免", false), ("自己付", true)] {
            day_block(s, x, y + 8, 8, 9, paid);
            x = s.say(name, x + 13, y + 6, c.mute, 1) + 12;
        }
        let base = y + 26 + high;
        let wide = n * each - 2;
        let at = Rect::new(r.x, base - high, wide, high);
        s.spot("days", Kind::Chart, at, "每天的花費", format!("最高 {}", b.day_most));
        for k in [0, 1] { s.p.rule(r.x, base - high + k * high / 2, wide, c.shade); }
        s.t.write_to(&mut s.p, &format!("最高 {}", b.day_most), r.x + r.w, y + 6, c.ink, 1);
        let on = s.pointer.filter(|(x, y)| at.has(*x, *y)).map(|(x, _)| ((x - at.x) / each).min(n - 1));
        for (i, d) in (0..).zip(&b.days) {
            let x = r.x + i * each;
            let tall = |k: f32| even((k * high as f32).round() as i32);
            let (all, paid) = (tall(d.credit + d.paid), tall(d.paid));
            if on == Some(i) { s.p.rect(x - 1, base - high, each, high, mix(c.card, c.shade, 0.5)); }
            day_block(s, x, base - all, each - 2, all - paid, false);
            if paid > 0 { day_block(s, x, base - all, each - 2, paid, true); s.p.rect(x, base - all + paid, each - 2, all - paid, if c.night { c.gold } else { 0xB0_7A_1E }); }
            if i % 5 == 0 || i == n - 1 && n % 5 != 2 { let w = s.t.width(&d.day, 1); s.say(&d.day, x + (each - 2 - w) / 2, base + 3, c.mute, 1); }
        }
        s.p.rect(r.x, base, wide, 2, c.line);
        if let Some(d) = on.and_then(|i| b.days.get(i as usize)) { crate::chart::flag(s, at, r.x + on.unwrap_or(0) * each, &format!("{} 日  {}", d.day, d.value)); }
        y = base + 24;
    }
    for p in b.projects.iter().take(shares as usize) {
        let name = s.fit(&p.name, r.w / 2, 1);
        s.say(&name, r.x, y, c.ink, 1);
        s.t.write_to(&mut s.p, &p.value, r.x + r.w, y, c.ink, 1);
        blocks(s, Rect::new(r.x, y + 17, r.w, 6), &[(p.part, c.ink)]);
        y += 34;
    }
}

/// One day's money: gold is credit, red and striped is one's own.
fn day_block(s: &mut Stage, x: i32, y: i32, w: i32, h: i32, paid: bool) {
    let c = s.c;
    s.p.rect(x, y, w, h, if paid { c.red } else if c.night { c.gold } else { 0xB0_7A_1E });
    if paid { (y..y + h).step_by(4).for_each(|j| s.p.rect(x, j, w, 1, c.card)); }
}

/// A share, in blocks that can be counted; several of them one after another.
fn blocks(s: &mut Stage, r: Rect, of: &[(f32, Ink)]) {
    let c = s.c;
    let n = r.w / 8;
    let mut edge = 0.0;
    let ends: Vec<(i32, Ink)> = of.iter().map(|(k, c)| { edge += k; ((edge * n as f32).round() as i32, *c) }).collect();
    for i in 0..n {
        let c = ends.iter().find(|(e, _)| i < *e).map_or(mix(c.card, c.shade, 0.6), |(_, c)| *c);
        s.p.rect(r.x + i * 8, r.y, 6, r.h, c);
    }
}

/// What was used, service by service; one unfolds into its parts.
fn services(s: &mut Stage, now: &mut Now, b: &Bill, r: Rect) {
    let c = s.c;
    let mut x = r.x;
    for (i, k) in b.kinds.iter().enumerate() {
        let w = even(s.t.width(k, 1) + 18);
        if x + w > r.x + r.w { break; }
        let on = b.kind == i;
        let t = s.spot(format!("kind:{i}"), Kind::Button, Rect::new(x, r.y - 7, w, 24), k.clone(), if on { "1" } else { "" });
        if on { s.p.plate(Rect::new(x, r.y - 6, w, 22), c.ink, c.ink); }
        s.say(k, x + 9, r.y - 2, if on { c.card } else if t.over { c.red_pen } else { c.mute }, 1);
        x += w + 2;
    }
    s.p.rect(r.x, r.y + 18, r.w, 2, c.line);
    // a row for each service, and one for each part of what is unfolded
    let rows: Vec<(usize, Option<usize>)> = b.services.iter().enumerate()
        .flat_map(|(i, v)| std::iter::once((i, None)).chain((0..if now.desk.folded.contains(&v.name) { v.items.len() } else { 0 }).map(move |k| (i, Some(k))))).collect();
    let at = Rect::new(r.x, r.y + 22, r.w - 4, r.h - 22);
    if rows.is_empty() {
        s.say_in("這個月沒有用量", Rect { h: 80, ..at }, c.mute, 1);
    }
    list(s, now, "services", at, 44, rows.len(), |s, now, i, at| {
        let (v, part_) = (&b.services[rows[i].0], rows[i].1);
        let end = at.x + at.w - 6;
        if i > 0 && part_.is_none() { s.p.rule(at.x, at.y, at.w, c.shade); }
        if let Some(l) = part_.map(|k| &v.items[k]) {
            s.p.rect(at.x + 6, at.y, 2, 44, c.shade);
            let x = s.t.write_to(&mut s.p, &l.value, end, at.y + 6, c.ink, 1);
            let name = s.fit(&l.name, x - at.x - 30, 1);
            s.say(&name, at.x + 18, at.y + 6, c.ink, 1);
            let note = s.fit(&l.note, at.w - 30, 1);
            s.say(&note, at.x + 18, at.y + 23, c.mute, 1);
            return;
        }
        let open = now.desk.folded.contains(&v.name);
        let t = s.spot(format!("fold:{}", v.name), Kind::Button, at, v.name.clone(), v.value.clone());
        s.p.sprite(if open { &["aaaaa", ".aaa.", "..a.."] } else { &["a..", "aa.", "aaa", "aa.", "a.."] }, at.x, at.y + 11, 2, &[(b'a', if t.over || open { c.red } else { c.mute })]);
        let x = s.t.write_to(&mut s.p, &v.value, end, at.y + 7, c.ink, 1);
        let name = s.fit(&v.name, x - at.x - 26, 1);
        s.say(&name, at.x + 16, at.y + 7, if t.over { c.red_pen } else { c.ink }, 1);
        s.t.write_to(&mut s.p, &v.note, end, at.y + 24, if v.red { c.red_pen } else { c.mute }, 1);
        blocks(s, Rect::new(at.x + 16, at.y + 29, (at.w - 256).max(48), 6), &[(v.part, c.ink)]);
    });
}

/// What came in this month, and what comes in every month.
fn given(s: &mut Stage, now: &mut Now, b: &Bill, r: Rect) {
    let c = s.c;
    head(s, r, "這個月贈送", &b.fresh_sum);
    let mut y = r.y + 26;
    if b.fresh.is_empty() { s.say("還沒有", r.x, y, c.mute, 1); y += 24; }
    for l in b.fresh.iter().take(3) {
        let x = s.t.write_to(&mut s.p, &l.value, r.x + r.w, y, c.ink, 1);
        let name = s.fit(&l.name, x - r.x - 12, 1);
        s.say(&name, r.x, y, c.ink, 1);
        s.say(&l.note, r.x, y + 17, c.mute, 1);
        y += 40;
    }
    y += 10;
    s.say("每月自動入帳", r.x, y + 6, c.ink, 1);
    button(s, "due:new", Rect::new(r.x + r.w - 64, y - 4, 64, 26), "新增", false);
    s.p.rect(r.x, y + 26, r.w, 2, c.line);
    let at = Rect::new(r.x, y + 30, r.w - 4, r.y + r.h - y - 30);
    list(s, now, "rules", at, 62, b.rules.len(), |s, _, i, at| {
        let l = &b.rules[i];
        if i > 0 { s.p.rule(at.x, at.y, at.w, c.shade); }
        toggle(s, &format!("due:flip:{}", l.id), at.x + at.w - 40, at.y + 8, l.on, &l.name);
        let name = s.fit(&l.name, at.w - 56, 1);
        s.say(&name, at.x, at.y + 10, c.ink, 1);
        let note = s.fit(&l.note, at.w - 104, 1);
        s.say(&note, at.x, at.y + 34, c.mute, 1);
        word(s, &format!("due:edit:{}", l.id), at.x + at.w - 74, at.y + 34, "編輯");
        word(s, &format!("due:drop:{}", l.id), at.x + at.w - 34, at.y + 34, "刪除");
    });
}

/// A word that can be struck.
pub fn word(s: &mut Stage, id: &str, x: i32, y: i32, word: &str) {
    let c = s.c;
    let w = s.t.width(word, 1);
    let t = s.spot(id, Kind::Button, Rect::new(x - 4, y - 5, w + 8, 24), word, "");
    s.say(word, x, y, if t.over { c.red_pen } else { c.ink }, 1);
    s.p.rect(x, y + 14, w, 1, if t.over { c.red } else { c.mute });
}

/// Every credit: what of it was used before, what this month, what is left.
fn grants(s: &mut Stage, now: &mut Now, b: &Bill, r: Rect) {
    let c = s.c;
    let mut x = r.x;
    for (k, name) in [(c.mute, "之前用掉"), (c.gold, "這個月"), (c.green, "剩下")] {
        s.p.rect(x, r.y + 3, 8, 8, k);
        x = s.say(name, x + 13, r.y, c.mute, 1) + 14;
    }
    button(s, "grant:new", Rect::new(r.x + r.w - 64, r.y - 10, 64, 26), "新增", true);
    s.p.rect(r.x, r.y + 20, r.w, 2, c.line);
    let at = Rect::new(r.x, r.y + 24, r.w - 4, r.h - 24);
    list(s, now, "grants", at, 86, b.grants.len(), |s, _, i, at| {
        let g = &b.grants[i];
        if i > 0 { s.p.rule(at.x, at.y, at.w, c.shade); }
        let end = at.x + at.w - 6;
        s.spot(format!("grant:{}", g.id), Kind::Text, at, g.name.clone(), format!("{}，{}", g.status, g.left));
        let x = s.t.write_to(&mut s.p, &g.left, end, at.y + 10, if g.rest > 0.0 { c.ink } else { c.mute }, 1);
        let flag = s.t.width(&g.status, 1) + 12;
        let name = s.fit(&g.name, x - at.x - flag - 20, 1);
        let x = s.say(&name, at.x, at.y + 10, c.ink, 1) + 8;
        if g.warn {
            s.p.rect(x, at.y + 7, flag, 18, c.red);
            s.say(&g.status, x + 6, at.y + 10, c.on_red, 1);
        } else {
            s.p.plate(Rect::new(x, at.y + 7, flag, 18), c.card, if g.fresh { c.green } else { c.shade });
            s.say(&g.status, x + 6, at.y + 9, c.mute, 1);
        }
        blocks(s, Rect::new(at.x, at.y + 32, at.w - 6, 8), &[(g.before, c.mute), (g.now, c.gold), (g.rest, c.green)]);
        let note = s.fit(&g.note, at.w - 10, 1);
        s.say(&note, at.x, at.y + 47, c.mute, 1);
        let until = s.fit(&g.until, at.w - 100, 1);
        s.say(&until, at.x, at.y + 64, c.mute, 1);
        if g.mine {
            word(s, &format!("grant:edit:{}", g.id), end - 72, at.y + 64, "編輯");
            word(s, &format!("grant:drop:{}", g.id), end - 28, at.y + 64, "刪除");
        }
    });
}

/// Where the figures come from.
fn link(s: &mut Stage, now: &mut Now, b: &Bill, r: Rect) {
    let c = s.c;
    head(s, r, "帳單表", "");
    button(s, "bill:find", Rect::new(r.x, r.y + 28, 104, 32), if b.busy == "尋找中" { "尋找中" } else { "自動尋找" }, b.tables.is_empty() && !b.changed);
    button(s, "bill:console", Rect::new(r.x + 114, r.y + 28, 126, 32), "Google Cloud", false);
    let mut y = r.y + 74;
    let mut rest = b.found.as_str();
    while !rest.is_empty() && y < r.y + 130 {
        let mut n = rest.len();
        while s.t.width(&rest[..n], 1) > r.w { n = rest[..n].char_indices().next_back().map_or(0, |(i, _)| i); }
        s.say(&rest[..n], r.x, y, c.mute, 1);
        rest = &rest[n..];
        y += 18;
    }
    let foot = r.y + r.h - 18 - b.options.len() as i32 * 36;
    let at = Rect::new(r.x, y + 4, r.w - 4, (foot - y - 12).max(0) / 48 * 48);
    list(s, now, "tables", at, 48, b.tables.len(), |s, _, i, at| {
        let l = &b.tables[i];
        s.p.rule(at.x, at.y, at.w, c.shade);
        let name = s.fit(&l.name, at.w - 78, 1);
        s.say(&name, at.x, at.y + 9, c.ink, 1);
        s.say(&l.note, at.x, at.y + 27, c.mute, 1);
        button(s, &format!("bill:use:{i}"), Rect::new(at.x + at.w - 66, at.y + 10, 60, 28), "使用", i == 0);
    });
    let y = foot;
    s.p.rect(r.x, y, r.w, 2, c.line);
    form(s, &b.options, Rect::new(r.x, y + 12, r.w, 0), 112);
}

fn settings(s: &mut Stage, now: &mut Now, b: &Bill, r: Rect) {
    head(s, r, "連線", "");
    let show = (b.rows.len() as i32).min((r.h - 74) / 36);
    list(s, now, "link", Rect::new(r.x, r.y + 30, r.w - 14, show * 36), 36, b.rows.len(), |s, _, i, at| crate::props::option(s, &b.rows[i], Rect { h: 28, w: at.w - 4, ..at }, 92));
    let y = r.y + 40 + show * 36;
    button(s, "bill:save", Rect::new(r.x + r.w - 92, y, 92, 34), "儲存", b.changed);
}

/// What is left, on the board everyone sees first.
fn board(s: &mut Stage, told: &Told) {
    let b = &told.bill;
    let r = Rect::new(44, 68, 324, 106);
    for x in [r.x + 24, r.x + r.w - 26] { s.p.rect(x, 44, 2, 28, wood(s.c.night).c[3]); }
    s.spot("sum:left", Kind::Text, r, "剩餘抵免額", told.balance.clone());
    let w = plank(s, r);
    s.say("剩餘抵免額", r.x + 18, r.y + 13, w.small, 1);
    let k = if s.t.width(&told.balance, 3) > r.w - 36 { 2 } else { 3 };
    s.say(&told.balance, r.x + 18, r.y + 32, if b.low { w.red } else { w.ink }, k);
    s.say(&b.runway, r.x + 18, r.y + 81, w.ink, 1);
}

fn calendar(s: &mut Stage, b: &Bill, r: Rect) {
    let c = s.c;
    s.p.rect(r.x + r.w / 2 - 1, 44, 2, 30, wood(s.c.night).c[3]);
    s.p.plate(r, c.card, c.line);
    s.p.rect(r.x + 2, r.y + 2, r.w - 4, 22, c.red);
    let (year, month) = b.month.split_once('-').unwrap_or((&b.month, ""));
    s.say_in(year, Rect::new(r.x, r.y + 3, r.w, 20), c.on_red, 1);
    s.say_in(&format!("{}月", month.trim_start_matches('0')), Rect::new(r.x, r.y + 26, r.w, 44), c.ink, 2);
    for (id, name, x, on, flip) in [("month:earlier", "上個月", r.x + 6, b.earlier, true), ("month:later", "下個月", r.x + r.w - 38, b.later, false)] {
        if !on { continue; }
        let at = Rect::new(x, r.y + r.h - 29, 32, 24);
        let t = s.spot(id, Kind::Button, at, name, "");
        s.p.plate(at, if t.down { c.shade } else { c.card }, c.line);
        let rows: &[&str] = if flip { &["..a", ".aa", "aaa", ".aa", "..a"] } else { &["a..", "aa.", "aaa", "aa.", "a.."] };
        s.p.sprite(rows, at.x + 13, at.y + 6, 2, &[(b'a', if t.over { c.red } else { c.ink })]);
    }
    s.p.rect(r.x + r.w - 10, r.y + r.h - 4, 8, 2, c.shade);
}

/// Coins in stacks: as many as are left stand, the place of the others is a dotted line.
fn stacks(p: &mut Sheet, r: Rect, k: f32, low: bool) {
    let (n, high) = (r.w / 24, r.h / 4 - 2);
    let full = (k.clamp(0.0, 1.0) * (n * high) as f32).round() as i32;
    let c = if low { [0xE8_9A_84, 0x9A_3A_2A, RED] } else { [0xFB_E2_94, 0x8A_5C_1E, 0xE0_A8_38] };
    for i in 0..n {
        let x = r.x + i * 24;
        let here = (full - i * high).clamp(0, high);
        for j in 0..here {
            let (y, dx) = (r.y + r.h - 4 - j * 4, (hash(i, j, 4) * 2.0) as i32 * 2);
            p.rect(x + dx, y, 18, 4, c[1]);
            p.rect(x + dx, y, 16, 2, c[2]);
            p.rect(x + dx + 2, y, 6, 2, c[0]);
        }
        if here == 0 {
            p.rect(x, r.y + r.h - 2, 18, 2, 0x4E_35_2C);
        }
    }
}

fn abacus(p: &mut Sheet, x: i32, foot: i32) {
    p.slab(Rect::new(x, foot - 44, 84, 44), WALNUT);
    p.rect(x + 6, foot - 38, 72, 32, 0xF0_DD_BA);
    p.rect(x + 6, foot - 28, 72, 2, WALNUT[3]);
    for i in 0..7 {
        let cx = x + 12 + i * 10;
        p.rect(cx, foot - 38, 2, 32, WALNUT[2]);
        let up = hash(i, 3, 8) < 0.5;
        p.rect(cx - 3, foot - if up { 38 } else { 34 }, 8, 4, RED);
        for k in 0..4 { p.rect(cx - 3, foot - 10 - k * 4 - if k as f32 > hash(i, 5, 8) * 4.0 { 4 } else { 0 }, 8, 3, if k % 2 == 0 { 0x3A_36_3C } else { 0x6A_64_6C }); }
    }
}

/// The covers of the ledger and the edges of its many pages.
fn volume(p: &mut Sheet, r: Rect) {
    p.screen(Rect::new(r.x + 6, r.y + 8, r.w + 2, r.h + 4), 0x2A_1C_1A, |_, _| 0.9);
    p.slab(Rect::new(r.x - 4, r.y - 2, r.w + 8, r.h + 4), [0x8E_34_28, 0xB4_50_3E, 0x70_26_1E, 0x4A_18_14]);
    for x in [r.x - 4, r.x + r.w - 10] { for y in [r.y - 2, r.y + r.h - 12] { p.slab(Rect::new(x, y, 14, 14), [GOLD, 0xFB_E2_94, 0xC0_8A_2C, 0x7A_54_20]); } }
    for i in 0..3 {
        p.rect(r.x + 4, r.y + r.h - 8 + i * 2, r.w - 8, 1, 0xF0_E4_C8);
    }
    p.rect(r.x + 4, r.y + 4, r.w - 8, r.h - 6, 0xE8_DC_C0);
    for i in 0..4 { p.rect(r.x + 4, r.y + r.h - 10 + i * 2, r.w - 8, 1, 0xB8_A8_88); }
}

fn awning_night(p: &mut Sheet, w: i32, dark: bool) {
    let stripe = 36;
    p.dots(0, 0, w, 48, |i, j| {
        let (k, n) = (i % stripe, i / stripe);
        let drop = if (4..stripe - 4).contains(&k) { 46 } else if (2..stripe - 2).contains(&k) { 44 } else { 40 };
        if j >= drop { return None; }
        let c = match (n % 2, dark) { (0, false) => RED, (0, true) => 0x7A_2C_30, (_, false) => 0xFB_F3_DF, _ => 0x6E_78_A4 };
        let line = if dark { 0x1C_1C_34 } else { LINE };
        Some(if j >= drop - 2 { line } else if j >= 32 && j < 34 { mix(c, line, 0.45) } else if j >= 34 { mix(c, line, 0.16) } else if j < 6 && (i + j) % 4 == 0 { mix(c, line, 0.2) } else { c })
    });
}

/// A red paper lantern on its string.
pub fn paper_lantern(p: &mut Sheet, x: i32, y: i32, lit: bool, sway: f32) {
    let x = even(x + (sway * 2.0) as i32);
    p.rect(x - 1, y - 12, 2, 12, 0x3A_28_24);
    p.rect(x - 8, y, 16, 4, 0x3A_28_24);
    p.oval(x, y + 18, 17, 16, |i, _, d| {
        let rib = ((i - x).abs() / 6) % 2 == 1;
        Some(if d > 0.9 { 0x5A_1C_18 } else if lit { if d < 0.5 { 0xFF_D0_78 } else if rib { 0xE8_60_38 } else { 0xF6_8A_4A } } else if rib { 0xA8_34_24 } else if i < x - 6 { 0xE0_73_58 } else { RED })
    });
    p.rect(x - 8, y + 32, 16, 4, 0x3A_28_24);
    p.rect(x - 1, y + 36, 2, 10, GOLD);
}
