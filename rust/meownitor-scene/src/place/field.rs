//! 程式: a kitchen garden from above. Every program is a furrow with a name on its stake; it grows as much as it is busy, and what
//! has to go is pulled out. The boards over the furrows say what is what, and sort by it.

use super::things::{crop, crop_of};
use crate::art::*;
use crate::props::{back, button, lantern, list, on_land, plank, search, stake, wood};
use crate::told::{bytes, Program};
use crate::{Now, Wear};
use meowpuut_vista::cats::{Act, Hat, Neck};
use meowpuut_vista::dots::hash;
use zijing_kit::stage::{Kind, Stage};
use zijing_kit::Rect;

const ROW: i32 = 36;
const NAME: i32 = 226;

pub fn paint(s: &mut Stage, now: &mut Now) {
    let (w, h) = (s.p.w, s.p.h);
    let bed = Rect::new(44, 148, w - 44 - 214, h - 148 - 34);
    let end = bed.x + bed.w;
    let told = now.told;
    let rows = &told.programs.rows;

    lawn(&mut s.p, Rect::new(0, 0, w, h), 31);
    // the way along the bed, and the round place where the tools are
    let mid = |y: i32| end + 98 + ((y as f32 * 0.014).sin() * 14.0) as i32;
    trodden(&mut s.p, Rect::new(end + 20, 0, w - end - 20, h), 7, |x, y| 26.0 - (x - mid(y)).abs() as f32);
    // the hedge behind the garden
    for i in 0..w / 34 + 1 {
        let x = i * 34 + (hash(i, 1, 5) * 12.0) as i32;
        if (x - mid(0)).abs() > 40 {
            crown(&mut s.p, x, 10 + (hash(i, 2, 5) * 10.0) as i32, 30, 24, i, if i % 3 == 0 { PINE } else { LEAF });
        }
    }
    // the bed
    s.p.dots(bed.x - 10, bed.y - 8, end + 10, bed.y + bed.h + 8, |x, y| {
        let rim = (hash(x >> 3, y >> 3, 2) * 8.0) as i32;
        let d = (x - bed.x + 10).min(end + 10 - x).min(y - bed.y + 8).min(bed.y + bed.h + 8 - y);
        (d > rim).then(|| if d < 10 { SOIL[2] } else { SOIL[0] })
    });
    fence(&mut s.p, bed.x - 14, end + 12, 124, 54, OAK);

    // a barrow for what has been pulled out, a scarecrow, a can
    let bx = end + 42;
    barrow(s, bx, h - 178);
    scarecrow(s, end + 46, 262);
    can(s, w - 56, 330);
    for (x, y, k) in [(w - 26, 220, 0), (w - 34, 470, 1), (end + 34, h - 40, 0), (w - 22, h - 30, 2)] {
        bush(&mut s.p, x, y, 18 + k * 3, if k == 1 { PINE } else { LEAF });
    }
    let busy = rows.first().is_some_and(|r| r.cpu > 60.0);
    let straw = Wear { hat: Some(Hat::Straw), ..Wear::default() };
    let scarf = Wear { neck: Some(Neck::NAMES[0].1), ..Wear::default() };
    shadow(&mut s.p, end + 100, 404, 26, 6);
    cat(&mut s.p, MOMO, if busy { Act::Walk } else { Act::Sit }, (end + 98, 404), now.t, true, straw, now.night);
    shadow(&mut s.p, end + 150, h - 158, 26, 6);
    cat(&mut s.p, MIMI, if busy { Act::Gaze } else { Act::Sleep }, (end + 150, h - 158), now.t + 0.8, true, scarf, now.night);

    // the furrows: earth, and what grows on it
    // the bars show what the rows are sorted by, the longest as wide as there is room
    let by = usize::from(told.programs.sort == 1);
    let top = rows.iter().fold(1.0_f32, |m, r| m.max(measure(r, by)));
    let crops = Rect::new(bed.x + NAME + 14, 0, bed.w - NAME - 14 - 286, 0);
    let first = now.desk.scroll.get("programs").copied().unwrap_or(0).clamp(0, (rows.len() as i32 * ROW - bed.h).max(0)) & !1;
    let over = s.over.split_once(':').filter(|(k, _)| matches!(*k, "row" | "kill")).map_or(now.desk.row.as_str(), |(_, id)| id).to_owned();
    let at = |i: usize| bed.y + i as i32 * ROW - first;
    let seen = (first / ROW) as usize..(((first + bed.h) / ROW + 1) as usize).min(rows.len());
    let whole = (bed.h / ROW + 2) as usize;
    let kept = s.p.clone();
    for i in (first / ROW) as usize..(first / ROW) as usize + whole {
        let y = at(i);
        s.p.rect(bed.x, y + ROW - 6, bed.w, 2, SOIL[1]);
        s.p.rect(bed.x, y + ROW - 4, bed.w, 4, SOIL[3]);
        s.p.rect(bed.x, y, bed.w, 4, SOIL[2]);
        s.p.dots(crops.x, y + 4, crops.x + crops.w, y + ROW - 6, |x, j| {
            let n = hash(x >> 2, j >> 1, i as i32);
            if n < 0.07 { Some(SOIL[2]) } else if n > 0.95 { Some(SOIL[1]) } else { None }
        });
    }
    for i in seen.clone() {
        let (r, y) = (&rows[i], at(i));
        if over == r.id.to_string() { continue; }
        crop(&mut s.p, crops.x + bar(r, by, top, crops.w - 24) + 4, y + ROW - 8, crop_of(&r.name), true);
    }
    // the bed ends where it ends
    let (a, b) = ((bed.y * w) as usize, ((bed.y + bed.h) * w) as usize);
    s.p.px[..a].copy_from_slice(&kept.px[..a]);
    s.p.px[b..].copy_from_slice(&kept.px[b..]);

    let lamps = [Lamp::new(bed.x + 40, 100, 150), Lamp::new(end - 60, 100, 170), Lamp::new(end + 52, 226, 130), Lamp { power: 0.8, ..Lamp::new(end + 130, h - 150, 130) }];
    night(&mut s.p, now.night, &lamps);
    for x in [bed.x + 34, end - 66] { lantern(&mut s.p, x, 84, now.night); }
    lantern(&mut s.p, end + 72, 208, now.night);

    // names, figures, and what can be done
    let ink = on_land(s);
    list(s, now, "programs", bed, ROW, rows.len(), |s, _, i, at| line(s, &rows[i], at, crops, ink, over == rows[i].id.to_string(), bar(&rows[i], by, top, crops.w - 24)));
    if rows.is_empty() {
        s.say_in("找不到", Rect::new(bed.x, bed.y, bed.w, 90), ink, 2);
    }

    // over the furrows
    let b = Rect::new(bed.x - 8, 40, 84, 44);
    plank(s, b);
    let c = wood(s.c.night);
    s.say("程式", b.x + 16, b.y + 9, c.ink, 2);
    let n = format!("{} 個", told.programs.total);
    s.say(&n, b.x + b.w + 10, b.y + 18, ink, 1);
    let x = b.x + b.w + 20 + s.t.width(&n, 1);
    search(s, "find:programs", Rect::new(x + 6, 48, (end - 330 - x).clamp(120, 260), 30), "名稱或 PID");
    button(s, "again:programs", Rect::new(end - 88, 48, 88, 30), "重新整理", false);
    for (i, (x, word)) in [(end - 238, "處理器"), (end - 160, "記憶體"), (bed.x + 8, "名稱")].into_iter().enumerate() {
        let on = told.programs.sort == i;
        let r = Rect::new(x, 104 + if on { 4 } else { 0 }, (s.t.width(word, 1) + if on { 34 } else { 20 }) & !1, 24);
        for k in [6, r.w - 8] { s.p.rect(r.x + k, 96, 2, r.y - 94, c.c[3]); }
        let t = s.spot(format!("sort:{i}"), Kind::Button, r, format!("依{word}排列"), if on { "1" } else { "" });
        plank(s, r);
        s.say(word, r.x + 10, r.y + 5, if on || t.over { c.red } else { c.ink }, 1);
        if on { s.p.sprite(&["aaaaa", ".aaa.", "..a.."], r.x + r.w - 18, r.y + 9, 2, &[(b'a', c.red)]); }
    }
    s.say("PID", end - 82, 110, ink, 1);
    back(s, end + 74, 140);
}

fn line(s: &mut Stage, r: &Program, at: Rect, crops: Rect, ink: u32, over: bool, long: i32) {
    let c = s.c;
    s.spot(format!("row:{}", r.id), Kind::Button, Rect { h: at.h - 4, ..at }, r.name.clone(), format!("{:.1}%，{}", r.cpu, bytes(r.memory)));
    let name = s.fit(&r.name, NAME - 28, 1);
    let b = Rect::new(at.x + 6, at.y + 5, (s.t.width(&name, 1) + 21) & !1, 24);
    stake(s, b.x + 10, b.y + 22, 8);
    let w = plank(s, b);
    s.say(&name, b.x + 10, b.y + 5, if over { w.red } else { w.ink }, 1);
    let end = at.x + at.w;
    let y = at.y + 10;
    let hot = r.cpu >= 50.0;
    let word = format!("{:.1}%", r.cpu);
    if hot {
        let wide = s.t.width(&word, 1) + 12;
        s.p.rect(end - 190 - wide + 6, y - 3, wide, 18, c.red);
    }
    s.t.write_to(&mut s.p, &word, end - 190, y, if hot { c.on_red } else { ink }, 1);
    s.t.write_to(&mut s.p, &bytes(r.memory), end - 96, y, ink, 1);
    if over {
        let r2 = Rect::new(crops.x, at.y + 5, crops.w, 24);
        s.p.plate(r2, c.card, c.line);
        let path = tail(s, &r.path, r2.w - 18);
        s.say(&path, r2.x + 9, r2.y + 5, c.mute, 1);
        button(s, &format!("kill:{}", r.id), Rect::new(end - 80, at.y + 3, 60, 28), "結束", true);
    } else {
        s.p.rect(crops.x, at.y + 11, long, 12, if s.c.night { 0x1C_1C_2C } else { 0x5B_34_26 });
        s.p.rect(crops.x, at.y + 13, long - 2, 8, if s.c.night { c.gold } else { 0xF2_C4_54 });
        s.t.write_to(&mut s.p, &r.id.to_string(), end - 30, y, ink, 1);
    }
}

fn measure(r: &Program, by: usize) -> f32 {
    if by == 1 { r.memory as f32 } else { r.cpu }
}

/// How long its bar is of `wide` points, to the dot; what is there at all has at least one.
fn bar(r: &Program, by: usize, top: f32, wide: i32) -> i32 {
    even((measure(r, by) / top * wide as f32).round() as i32).max(2)
}

/// The end of a path matters more than its middle.
pub fn tail(s: &mut Stage, path: &str, wide: i32) -> String {
    if s.t.width(path, 1) <= wide { return path.to_owned(); }
    let mut cut = path;
    while s.t.width(cut, 1) + 12 > wide {
        let Some(i) = cut.char_indices().nth(1).map(|(i, _)| i) else { break };
        cut = &cut[i..];
    }
    format!("…{cut}")
}

fn barrow(s: &mut Stage, x: i32, y: i32) {
    let p = &mut s.p;
    shadow(p, x + 34, y + 46, 46, 7);
    for i in 0..5 { crop(p, x + 4 + i * 11, y + 12 + i % 2 * 3, i as usize, true); }
    p.dots(x - 4, y + 8, x + 72, y + 34, |i, j| {
        let k = j - y - 8;
        (i > x - 4 + k / 2 && i < x + 70 - k).then(|| if k < 2 || k > 22 || i < x - 1 + k / 2 { WALNUT[3] } else if k < 4 { WALNUT[1] } else if k % 8 == 0 { WALNUT[2] } else { WALNUT[0] })
    });
    p.seg((x + 48, y + 26), (x + 92, y + 14), 4, WALNUT[3]);
    p.rect(x + 50, y + 32, 4, 14, WALNUT[3]);
    p.oval(x + 14, y + 38, 11, 11, |_, _, d| Some(if d > 0.72 { 0x3A_36_3C } else if d < 0.25 { GOLD } else { WALNUT[1] }));
}

fn scarecrow(s: &mut Stage, x: i32, foot: i32) {
    let p = &mut s.p;
    shadow(p, x + 14, foot, 28, 6);
    p.rect(x - 2, foot - 84, 6, 84, WALNUT[2]);
    p.rect(x - 32, foot - 62, 66, 4, WALNUT[2]);
    // a coat with patches, sleeves full of straw
    p.dots(x - 28, foot - 66, x + 30, foot - 26, |i, j| {
        let k = j - (foot - 66);
        let d = (i + 1 - x - 1).abs();
        if !(d < 13 + k / 8 || k < 14) { return None; }
        Some(if d > 11 + k / 8 && k >= 14 || k < 2 { SLATE[3] } else if (i + j) % 14 < 3 { SLATE[1] } else if d < 2 { SLATE[2] } else { SLATE[0] })
    });
    for k in [-34, 30] { p.rect(x + k, foot - 64, 4, 12, GOLD); p.rect(x + k, foot - 52, 2, 4, 0xCC_96_34); }
    p.rect(x + 4, foot - 44, 8, 8, RED);
    p.oval(x + 1, foot - 76, 12, 12, |_, _, d| Some(if d > 0.86 { 0x9A_6B_24 } else { 0xE8_CF_9C }));
    for k in [-5, 5] { p.rect(x + k, foot - 80, 2, 4, LINE); }
    p.rect(x - 4, foot - 71, 10, 2, LINE);
    p.rect(x - 18, foot - 88, 40, 4, 0xCC_96_34);
    p.rect(x - 10, foot - 98, 24, 10, GOLD);
    p.rect(x - 10, foot - 90, 24, 2, RED);
    p.rect(x + 2 + 26, foot - 58, 4, 4, LINE);
}

fn can(s: &mut Stage, x: i32, y: i32) {
    let p = &mut s.p;
    shadow(p, x + 6, y, 22, 5);
    p.slab(Rect::new(x - 8, y - 22, 26, 22), SLATE);
    p.rect(x - 4, y - 30, 18, 2, SLATE[3]);
    p.rect(x - 4, y - 30, 2, 8, SLATE[3]);
    p.rect(x + 12, y - 30, 2, 8, SLATE[3]);
    p.seg((x - 8, y - 8), (x - 24, y - 24), 4, SLATE[2]);
    p.rect(x - 30, y - 28, 8, 6, SLATE[3]);
}
