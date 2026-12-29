//! What stands in the land seen from the lookout. Each is a small drawing with its foot on a line; the ones that show a figure take it.

use crate::art::*;
use meowpuut_vista::dots::hash;
use zijing_kit::{mix, Ink, Rect, Sheet};

pub const GRAIN: [Ink; 4] = [0xE9_BC_52, 0xF6_D9_86, 0xCC_96_34, 0x9A_6B_24];

/// A shed with sacks before its door.
pub fn shed(p: &mut Sheet, x: i32, foot: i32) {
    let (w, h) = (84, 56);
    shadow(p, x + w / 2 + 10, foot, 56, 7);
    boards(p, Rect::new(x, foot - h, w, h), 8, true, WALNUT);
    p.dots(x - 10, foot - h - 30, x + w + 10, foot - h + 4, |i, j| {
        let k = j - (foot - h - 30);
        let d = (i + 1 - x - w / 2).abs();
        (d < 6 + k * 3 / 2).then(|| if d > 3 + k * 3 / 2 || k > 30 { TILE[3] } else if k % 8 < 2 || (i + k / 8 % 2 * 6) % 12 < 2 { TILE[2] } else if hash(i / 12, k / 8, 9) < 0.3 { TILE[1] } else { TILE[0] })
    });
    p.rect(x + 20, foot - 42, 44, 42, LINE);
    p.rect(x + 22, foot - 40, 40, 40, 0x3A_2B_2A);
    for (a, b, r) in [(32, 0, 10), (52, 0, 10), (42, -14, 9)] { sack(p, x + a, foot + b, r, 0xD9_C1_92); }
}

/// A tied sack, `r` half as wide as it is.
pub fn sack(p: &mut Sheet, x: i32, foot: i32, r: i32, c: Ink) {
    let (lit, low, line) = (mix(c, 0xFF_FF_FF, 0.35), mix(c, 0x6B_45_30, 0.30), mix(c, 0x3A_24_1C, 0.72));
    let high = r * 3 / 2;
    p.dots(x - r - 2, foot - high, x + r + 2, foot, |i, j| {
        let t = part(j - foot + high, high).max(0.0);
        // narrow at the neck, full below, set down flat
        let half = r as f32 * (0.42 + 0.58 * (t * 1.9).min(1.0).powf(0.7)) * if t > 0.86 { 0.94 } else { 1.0 };
        let d = (i + 1 - x) as f32;
        if d.abs() > half { return None; }
        let k = d / r as f32 * 0.62 + (t - 0.5) * 0.9;
        let fold = r > 12 && t < 0.5 && ((d * 0.9 + t * 9.0) as i32).rem_euclid(9) < 2;
        Some(if d.abs() > half - 2.0 || t > 0.95 { line } else if fold { low } else if k > 0.42 { low } else if k < -0.40 { lit } else { c })
    });
    let y = foot - high;
    p.rect(even(x - r / 3), y - 2, (r * 2 / 3).max(4) & !1, 4, RED);
    p.rect(even(x - r / 2), y - 6, r & !1, 4, line);
    p.rect(even(x - r / 2) + 2, y - 6, (r & !1) - 4, 2, lit);
}

/// The bell tower; the bell swings while something is wrong.
pub fn tower(p: &mut Sheet, x: i32, foot: i32, h: i32, swing: f32) {
    let (w, top) = (44, foot - h);
    shadow(p, x + 16, foot, 40, 7);
    stones(p, Rect::new(x - w / 2, top + 46, w, h - 46), 10, STONE);
    p.rect(x - w / 2 - 4, top + 42, w + 8, 6, STONE[3]);
    p.rect(x - w / 2 - 2, top + 42, w + 4, 2, STONE[1]);
    // the open belfry
    p.rect(x - w / 2 + 2, top + 8, w - 4, 34, 0x4A_40_4A);
    for dx in [-w / 2, w / 2 - 8] {
        p.rect(x + dx, top + 6, 8, 38, STONE[3]);
        p.rect(x + dx + 2, top + 6, 4, 38, STONE[0]);
    }
    let bx = x + (swing * 6.0) as i32;
    p.seg((x, top + 10), (bx, top + 18), 2, LINE);
    p.dots(bx - 12, top + 16, bx + 12, top + 38, |i, j| {
        let k = j - (top + 16);
        let (half, d) = (if k < 4 { 4 } else if k < 14 { 7 } else { 10 }, i + 1 - bx);
        (d.abs() <= half).then(|| if k > 18 { 0x9A_6B_24 } else if d < -2 { 0xF9_DD_8E } else if d > 4 { 0xBE_85_2A } else { GOLD })
    });
    p.rect(even(bx) - 1 + (swing * 3.0) as i32, top + 38, 4, 4, LINE);
    p.dots(x - w / 2 - 8, top - 34, x + w / 2 + 8, top + 8, |i, j| {
        let k = j - (top - 34);
        let (half, d) = (2 + k * (w / 2 + 5) / 42, i + 1 - x);
        (d.abs() <= half).then(|| if d.abs() > half - 2 || k > 38 { SLATE[3] } else if k % 8 == 0 { SLATE[2] } else if d < -half / 4 { SLATE[1] } else { SLATE[0] })
    });
    p.rect(x - 1, top - 46, 2, 14, LINE);
    p.rect(x + 1, top - 46, 10, 6, RED);
    for y in [foot - h / 2, foot - h / 4 - 6] {
        p.rect(x - 4, y, 8, 14, LINE);
        p.rect(x - 2, y + 2, 4, 10, 0x4A_40_4A);
    }
}

/// The house of windows: a pane is lit for each folder that is open.
pub fn house(p: &mut Sheet, x: i32, foot: i32) {
    let (w, h) = (100, 62);
    let y = foot - h;
    shadow(p, x + w / 2 + 14, foot, 68, 8);
    boards(p, Rect::new(x, y, w, h), 6, false, [0xF6_E9_CE, 0xFF_F8_E6, 0xE4_D0_AC, 0xC9_AE_84]);
    p.rect(x, y, 2, h, LINE);
    p.rect(x + w - 2, y, 2, h, LINE);
    p.dots(x - 10, y - 40, x + w + 10, y + 4, |i, j| {
        let k = j - (y - 40);
        let (l, r) = (x + 14 - k * 24 / 44, x + w - 14 + k * 24 / 44);
        if i < l || i >= r { return None; }
        let n = hash((i + k / 8 % 2 * 6) / 12, k / 8, 5);
        Some(if i < l + 2 || i >= r - 2 || k < 2 || k > 40 { SLATE[3] } else if k % 8 == 0 || (i + k / 8 % 2 * 6) % 12 < 2 { SLATE[2] } else if n < 0.25 { SLATE[1] } else { SLATE[0] })
    });
    // a round window in the roof, a chimney
    p.rect(x + w - 32, y - 56, 16, 24, LINE);
    courses(p, Rect::new(x + w - 30, y - 54, 12, 20), 8, 6, [0xC4_7A_62, 0xDD_9A_80, 0xA8_5F_4A, 0x8A_4C_3C], |_, _| true);
    p.rect(x + w - 34, y - 58, 20, 4, LINE);
    for (i, wx) in [x + 10, x + 38, x + 72].into_iter().enumerate() {
        if i == 1 {
            p.rect(wx, foot - 40, 24, 40, LINE);
            p.rect(wx + 2, foot - 38, 20, 38, 0x3E_78_A8);
            p.rect(wx + 4, foot - 36, 16, 14, 0x5E_96_C2);
            p.rect(wx + 16, foot - 18, 2, 4, GOLD);
        } else {
            window(p, Rect::new(wx, y + 12, 20, 26));
            p.rect(wx - 2, y + 38, 24, 4, WALNUT[2]);
            for k in 0..6 { p.rect(wx + k * 4, y + 34 + k % 2 * 2, 2, 4, [RED, 0xEF_C9_4F, 0xE9_A3_B4][k as usize % 3]); }
        }
    }
}

/// Glass in a frame, with a shine on it.
pub fn window(p: &mut Sheet, r: Rect) {
    p.rect(r.x, r.y, r.w, r.h, LINE);
    p.rect(r.x + 2, r.y + 2, r.w - 4, r.h - 4, 0xA9_D2_E0);
    p.dots(r.x + 2, r.y + 2, r.x + r.w - 2, r.y + r.h - 2, |i, j| ((i + j - r.x - r.y) % 24 < 6).then_some(0xDD_F0_F2));
    p.rect(r.x + r.w / 2 - 1, r.y, 2, r.h, 0xF6_EF_DE);
    p.rect(r.x, r.y + r.h / 2 - 1, r.w, 2, 0xF6_EF_DE);
}

/// A small engine with its wagons, on rails.
pub fn train(p: &mut Sheet, x: i32, foot: i32, wagons: i32) {
    for i in 0..wagons {
        let wx = x + 48 + i * 42;
        p.rect(wx - 6, foot - 8, 8, 2, LINE);
        p.slab(Rect::new(wx, foot - 26, 38, 20), [[0x3E_78_A8, 0x6F_A2_C8, 0x2C_5A_84, 0x1E_3A_58], TILE, [0xE9_BC_52, 0xF6_D9_86, 0xCC_96_34, 0x7A_54_20]][i as usize % 3]);
        for k in 0..3 { p.rect(wx + 6 + k * 10, foot - 22, 6, 6, 0xF6_EF_DE); }
        for k in [6, 26] { wheel(p, wx + k, foot); }
    }
    p.slab(Rect::new(x + 22, foot - 34, 22, 28), TILE);
    p.rect(x + 18, foot - 38, 30, 4, TILE[3]);
    p.rect(x + 28, foot - 30, 10, 8, 0xA9_D2_E0);
    p.slab(Rect::new(x, foot - 24, 24, 18), [0x3A_36_3C, 0x6A_64_6C, 0x26_22_2A, 0x1A_18_1E]);
    p.rect(x + 4, foot - 34, 8, 10, 0x2A_26_2C);
    p.rect(x + 2, foot - 36, 12, 4, 0x3A_36_3C);
    p.rect(x - 2, foot - 16, 4, 4, GOLD);
    for k in [2, 14, 28] { wheel(p, x + k, foot); }
}

pub fn wheel(p: &mut Sheet, x: i32, foot: i32) {
    p.rect(x + 2, foot - 8, 4, 8, 0x26_22_2A);
    p.rect(x, foot - 6, 8, 4, 0x26_22_2A);
    p.rect(x + 2, foot - 6, 4, 4, 0x9A_94_9C);
}

pub fn rails(p: &mut Sheet, x0: i32, x1: i32, y: i32) {
    for x in (x0..x1).step_by(10) { p.rect(even(x), y + 2, 6, 4, WALNUT[2]); }
    p.rect(x0, y, x1 - x0, 2, 0x7A_76_7C);
}

/// The stall: an awning, a counter, coins on it as high as the credit that is left.
pub fn stall(p: &mut Sheet, r: Rect, coins: f32) {
    let foot = r.y + r.h;
    shadow(p, r.x + r.w / 2 + 10, foot, r.w * 3 / 5, 8);
    for x in [r.x + 4, r.x + r.w - 10] {
        p.rect(x, r.y + 20, 6, r.h - 20, WALNUT[3]);
        p.rect(x + 2, r.y + 20, 2, r.h - 20, WALNUT[1]);
    }
    let top = foot - 34;
    p.rect(r.x + 10, r.y + 24, r.w - 20, top - r.y - 24, 0x5A_45_40);
    p.screen(Rect::new(r.x + 10, r.y + 24, r.w - 20, top - r.y - 24), 0x44_33_32, |_, j| 1.0 - part(j - r.y - 24, 40));
    boards(p, Rect::new(r.x + 2, top + 6, r.w - 4, 28), 10, true, WALNUT);
    p.slab(Rect::new(r.x - 4, top, r.w + 8, 8), OAK);
    // stacks of coins
    let n = 6;
    let full = (coins.clamp(0.0, 1.0) * (n * 6) as f32).round() as i32;
    for i in 0..n {
        for k in 0..(full - i * 6).clamp(0, 6) {
            let (x, y) = (r.x + 14 + i * 14, top - 4 - k * 4);
            p.rect(x, y, 12, 4, 0x9A_6B_24);
            p.rect(x, y, 10, 2, 0xF6_D9_86);
        }
    }
    awning(p, Rect::new(r.x - 8, r.y, r.w + 16, 28), 14);
}

/// Striped cloth that hangs in scallops.
pub fn awning(p: &mut Sheet, r: Rect, stripe: i32) {
    p.dots(r.x, r.y, r.x + r.w, r.y + r.h, |i, j| {
        let (k, n) = ((i - r.x) % stripe, (i - r.x) / stripe);
        let drop = r.y + r.h - 8 + if k > 2 && k < stripe - 2 { 6 } else { 2 };
        if j >= drop { return None; }
        let slant = r.y + 2;
        let c = if n % 2 == 0 { RED } else { 0xFB_F3_DF };
        Some(if j < slant || j >= drop - 2 { mix(c, LINE, 0.6) } else if j >= r.y + r.h - 10 { mix(c, LINE, 0.22) } else if j < r.y + 8 { mix(c, 0xFF_FF_FF, 0.18) } else { c })
    });
}

/// Things on a line between two posts, moved by the wind.
pub fn washing(p: &mut Sheet, x0: i32, x1: i32, y: i32, foot: i32, t: f32) {
    for x in [x0, x1] {
        p.rect(x, y - 8, 4, foot - y + 8, WALNUT[3]);
        p.rect(x, y - 8, 2, foot - y + 8, WALNUT[1]);
        p.rect(x - 6, y - 4, 16, 2, WALNUT[3]);
        shadow(p, x + 6, foot, 14, 3);
    }
    let sag = |x: i32| { let k = part(x - x0, x1 - x0) * 2.0 - 1.0; y + ((1.0 - k * k) * 7.0) as i32 };
    for x in (x0..x1).step_by(2) { p.rect(x, sag(x), 2, 1, LINE); }
    let cloths: [[Ink; 2]; 4] = [[0x5E_96_C2, 0xFB_F3_DF], [0xFB_F3_DF, RED], [GOLD, 0x7A_54_20], [0x7F_A9_6F, 0xFB_F3_DF]];
    let n = ((x1 - x0 - 12) / 26).min(6);
    for i in 0..n {
        let [c, mark] = cloths[i as usize % 4];
        let x = x0 + 12 + i * (x1 - x0 - 12) / n;
        let top = even(sag(x + 10));
        let sway = (t * 1.6 + i as f32 * 0.9).sin();
        p.dots(x, top, x + 24, top + 30, |a, b| {
            let k = b - top;
            let off = ((k as f32 / 28.0) * sway * 3.0) as i32 & !1;
            let u = a - x - off;
            (0..20).contains(&u).then(|| if (k < 26 + (u / 4) % 2 * 2) && k < 28 {
                if u > 5 && u < 14 && k > 7 && k < 18 { mark } else if u > 16 { mix(c, LINE, 0.18) } else { c }
            } else { 0 }).filter(|c| *c != 0)
        });
        for k in [2, 14] { p.rect(x + k, top - 4, 2, 6, WALNUT[0]); }
    }
}

/// A boat with boxes on it.
pub fn boat(p: &mut Sheet, x: i32, y: i32) {
    for (dx, dy, c) in [(16, -20, OAK), (38, -20, WALNUT), (26, -38, OAK)] {
        p.slab(Rect::new(x + dx, y + dy, 20, 18), c);
        p.rect(x + dx + 8, y + dy + 2, 4, 14, c[2]);
    }
    p.dots(x, y - 4, x + 88, y + 16, |i, j| {
        let k = j - (y - 4);
        (i - x >= k * 3 / 4 && i - x < 88 - k / 2).then(|| if k < 4 { 0xFB_F3_DF } else if k < 6 { LINE } else if k > 16 { TILE[3] } else if (k / 2) % 4 == 0 { TILE[2] } else { TILE[0] })
    });
    p.rect(x + 70, y - 34, 2, 32, LINE);
}

/// What grows for a program: always the same for the same name.
#[must_use]
pub fn crop_of(name: &str) -> usize {
    (name.bytes().fold(7_u32, |h, b| h.wrapping_mul(31).wrapping_add(b.into())) % 6) as usize
}

/// A plant on the soil, 16 points wide: a sprout, or grown.
pub fn crop(p: &mut Sheet, x: i32, foot: i32, kind: usize, grown: bool) {
    let x = even(x);
    if !grown {
        p.sprite(&["l.l", ".g."], x + 5, foot - 4, 2, &[(b'l', LEAF[1]), (b'g', LEAF[0])]);
        return;
    }
    let inks = [(b'g', LEAF[0]), (b'l', LEAF[1]), (b'd', LEAF[3]), (b'r', RED), (b'R', 0xF0_8A_6C), (b'm', 0x8E_2C_1E), (b'y', GOLD), (b'Y', 0xFB_E2_94), (b'o', 0xE0_82_38), (b'O', 0xF6_B0_68),
        (b'p', 0x7C_46_88), (b'P', 0xB8_80_C4), (b'w', 0xFB_F3_DF), (b'b', 0x5B_34_26)];
    let rows: &[&str] = match kind {
        0 => &["..llll..", ".lgllgl.", "lglYllgd", "lllYYlgd", "dglYlggd", ".dggggd.", "..dddd.."],
        1 => &["l..l..l.", ".l.g.l..", "..ggg...", "..Ooo...", ".OOooo..", "..ooob..", "...ob..."],
        2 => &["..yYy...", ".yYYYy..", "yYbbbYy.", "yYbbbYy.", ".yYYYy..", "..yyy...", "...g.ll.", ".ll.gg..", "...gg...", "...g...."],
        3 => &["...g....", "..gl.l..", ".gRrg...", "grrrgRr.", ".mr.grrm", "..g..mm.", "..gll...", "...g...."],
        4 => &["...g.l..", "..ggg...", ".PPgpp..", ".Pppppb.", ".Ppppb..", "..pppb..", "...bb..."],
        _ => &["..Y..Y..", ".yYyyYy.", ".yyYyyy.", "..yyYy..", "...gg...", ".l.g..l.", "..lggl..", "...gg..."],
    };
    p.rect(x + 2, foot - 2, 14, 2, SOIL[3]);
    p.sprite(rows, x, foot - rows.len() as i32 * 2, 2, &inks);
}
