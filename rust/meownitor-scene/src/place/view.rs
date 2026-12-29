//! 總覽: the notice board at the lookout. What the person wants to see hangs on it as charts ([`panel`]), under one small roof the
//! cats keep watch from; below lies the village, a door to every other place.

use super::{panel, things};
use crate::art::*;
use crate::props::way_post;
use crate::told::Told;
use crate::{Now, Wear};
use meowpuut_vista::cats::{Act, Hold};
use meowpuut_vista::dots::hash;
use zijing_kit::stage::{Kind, Stage};
use zijing_kit::{Rect, Sheet};

pub fn paint(s: &mut Stage, now: &mut Now) {
    let (w, h) = (s.p.w, s.p.h);
    let told = now.told;
    let hot = told.mood.alarm.is_some() || told.mood.busy > 0.85;
    let ground = h - if h >= 700 { 150 } else { 128 };
    let board = Rect::new(22, 66, w - 44, ground - 66 - 14);

    land(&mut s.p, ground, now.night, w);
    village(&mut s.p, told, ground, now.t);
    // the posts, the frame, the roof
    for x in [board.x + 22, board.x + board.w - 38] { s.p.slab(Rect::new(x, board.y + board.h - 4, 16, 46), WALNUT); shadow(&mut s.p, x + 12, ground + 28, 20, 4); }
    s.p.slab(Rect::new(board.x - 6, board.y - 6, board.w + 12, board.h + 12), WALNUT);
    courses(&mut s.p, Rect::new(board.x - 16, 44, board.w + 32, 22), 14, 8, TILE, |_, _| true);
    for y in [42, 64] { s.p.rect(board.x - 18, y, board.w + 36, 4, TILE[3]); }
    let calm = told.mood.busy < 0.12;
    let quiet = Wear::default();
    cat(&mut s.p, MIMI, if hot { Act::Point } else if calm { Act::Sleep } else { Act::Sit }, (w * 58 / 100, 42), now.t, true, quiet, now.night);
    let glass = Wear { hold: hot.then_some(Hold::Umbrella), ..quiet };
    cat(&mut s.p, MOMO, if calm { Act::Loaf } else { Act::Gaze }, (w * 58 / 100 - 76, 42), now.t + 1.7, false, glass, now.night);
    let lamps: Vec<Lamp> = stands(w).iter().map(|x| Lamp { flat: 1.2, power: 0.8, ..Lamp::new(x + 40, ground + 78, 96) }).collect();
    night(&mut s.p, now.night, &lamps);

    let k = s.c;
    s.p.rect(board.x, board.y, board.w, board.h, k.card);
    panel::board(s, now, board);
    ways(s, told, ground);
    now.desk.beat = 250;
}

/// Where the eight doors stand.
fn stands(w: i32) -> [i32; 8] {
    std::array::from_fn(|i| even(30 + (w - 60) * i as i32 / 8))
}

fn land(p: &mut Sheet, ground: i32, dark: bool, w: i32) {
    let a = air(dark);
    sky(p, &a, ground, dark);
    disc(p, w - 92, 34, 17, dark, false);
    for (i, x, y, long) in [(1, 16, 34, 90), (3, 36, 22, 70), (5, 78, 30, 84)] { cloud(p, w * x / 100, y, long, i, a.cloud); }
    range(p, 0, w, ground + 6, w - 92, a.near, a.mark, 32, |x| ground - 26 - ((x as f32 * 0.011).sin() * 12.0) as i32);
    keep(p);
    let h = p.h;
    meadow(p, Rect::new(0, ground, w, h - ground), 74);
    let mid = |x: i32| h - 26 + ((x as f32 * 0.011).sin() * 4.0) as i32;
    trodden(p, Rect::new(0, h - 48, w, 48), 7, |x, y| 14.0 - (y - mid(x)).abs() as f32);
}

fn village(p: &mut Sheet, told: &Told, ground: i32, t: f32) {
    let x = stands(p.w);
    let foot = p.h - 40;
    for i in 0..p.w / 70 { bush(p, i * 70 + (hash(i, 3, 3) * 44.0) as i32, ground + 10, 11 + i % 3 * 2, if i % 3 == 0 { PINE } else { LEAF }); }
    // rows of the kitchen garden
    let g = Rect::new(x[0], foot - 52, 104, 52);
    p.dots(g.x, g.y, g.x + g.w, g.y + g.h, |i, j| { let r = (j - g.y) % 18; Some(if r < 4 { SOIL[3] } else if r < 6 || hash(i >> 2, j >> 1, 2) < 0.12 { SOIL[2] } else { SOIL[0] }) });
    for k in 0..15 { things::crop(p, g.x + 4 + k % 5 * 20, g.y + 18 + k / 5 * 17, k as usize % 6, true); }
    things::stall(p, Rect::new(x[1] + 8, foot - 84, 84, 84), told.coins);
    things::shed(p, x[2] + 6, foot);
    // a pool with the boat
    p.oval(x[3] + 52, foot - 8, 62, 18, |i, j, d| Some(if d > 0.9 { SOIL[1] } else if hash(i / 12, j / 2, (t * 1.2) as i32) < 0.14 { WATER[1] } else if j > foot - 4 { WATER[2] } else { WATER[0] }));
    things::boat(p, x[3] + 8, foot - 18 + ((t * 1.3).sin() * 1.6) as i32 / 2 * 2);
    things::house(p, x[4] + 2, foot);
    things::rails(p, x[5] - 4, x[5] + 112, foot - 4);
    things::train(p, x[5] + 2, foot - 4, 1);
    things::washing(p, x[6] + 6, x[6] + 104, foot - 58, foot, t);
    things::tower(p, x[7] + 54, foot, 74, if told.mood.alarm.is_some() { (t * 7.0).sin() } else { 0.0 });
}

fn ways(s: &mut Stage, told: &Told, ground: i32) {
    let (x, y) = (stands(s.p.w), s.p.h - 36);
    let n = told.mood.alarms.to_string();
    for (i, (id, word)) in [("go:field", "程式"), ("go:stall", "帳單"), ("go:store", "快取"), ("go:pier", "卸載"), ("go:house", "Finder"), ("go:station", "Dock"), ("go:line", "選單列"), ("go:tower", "提醒")].into_iter().enumerate() {
        s.spot(id, Kind::Button, Rect::new(x[i], ground, 110, 114), word, "");
        way_post(s, id, x[i] + 20, y, word, (i == 7 && told.mood.alarms > 0).then_some(n.as_str()));
    }
}
