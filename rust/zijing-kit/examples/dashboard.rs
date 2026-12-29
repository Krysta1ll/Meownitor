//! dashboard <out-day.png> <out-night.png>: a monitor's window in 字景, and what a picture of it costs.
use std::time::Instant;
use zijing_kit::{land::{cat, enlarge, Scene}, ui::{Ui, DENSE}, Rect, Sheet, Theme, Type, DAY, NIGHT};

const SCALE: i32 = 2;
const RIDGE: Rect = Rect::new(26, 126, 508, 128);

fn page(t: &mut Type, c: Theme) -> Sheet {
    let mut p = Sheet::new(860, 560, c.paper);
    let mut u = Ui { p: &mut p, t, c };
    u.head("總覽", "1/4", 20);
    u.figure(24, 58, "37", "%");
    u.t.write(u.p, "處理器", 140, 66, c.ink, 1);
    u.t.write(u.p, "過去一小時最高 82%", 140, 84, c.mute, 1);
    u.segment(Rect::new(354, 70, 182, 32), &["一小時", "一天", "七天"], 0);
    u.p.plate(RIDGE.inset(-2), c.card, c.line);

    let r = Rect::new(24, 282, 512, 4 * DENSE + 4);
    u.card(r);
    for (i, (name, value, part)) in [("記憶體", "21.4 / 36 GB", 0.59), ("磁碟", "911 GB / 2 TB", 0.46), ("電池", "78%", 0.78), ("溫度", "91 度", 0.94)].into_iter().enumerate() {
        let at = r.inset(2).row(i as i32, DENSE);
        u.row(at, i == 0, name, value);
        u.bar(at.x + 130, at.y + 12, 200, part, 0.9);
    }
    let r = Rect::new(560, 72, 276, 5 * DENSE + 4);
    u.t.write(u.p, "最忙的程式", 560, 50, c.mute, 1);
    u.card(r);
    for (i, (name, value)) in [("rustc", "412%"), ("Xcode", "88%"), ("Safari", "24%"), ("喵撲", "3%"), ("WindowServer", "2%")].into_iter().enumerate() {
        u.row(r.inset(2).row(i as i32, DENSE), i == 0, name, value);
    }
    let r = Rect::new(560, 282, 276, 2 * 44 + 4);
    u.t.write(u.p, "提醒", 560, 260, c.mute, 1);
    u.card(r);
    for (i, (name, on)) in [("太熱時告訴我", 4), ("帳單超過預算", 0)].into_iter().enumerate() {
        let at = r.inset(2).row(i as i32, 44);
        u.row(at, i == 0, name, "");
        u.switch(at.x + at.w - 64, at.y + 8, on);
    }
    u.button(Rect::new(560, 398, 160, 44), "清掉編譯暫存", true, false);
    u.button(Rect::new(732, 398, 104, 44), "稍後", false, false);
    let e = u.flag(24, 446, "偏熱");
    u.t.write(u.p, "91 度，先讓 rustc 休息一下", e + 8, 448, c.ink, 1);
    // the floor they sit on
    p.rect(0, 530, 860, 2, c.line);
    p.rect(0, 532, 860, 28, zijing_kit::mix(c.paper, c.shade, 0.5));
    cat(&mut p, true, meowpuut_vista::cats::Act::Loaf, 770, 532, 1.0, true);
    p
}

fn save(path: &str, w: i32, px: &[u32]) {
    let rgb: Vec<u8> = px.iter().flat_map(|c| c.to_le_bytes()[..3].to_vec()).collect();
    let mut e = png::Encoder::new(std::fs::File::create(path).unwrap(), w as u32, (px.len() / w as usize) as u32);
    e.set_color(png::ColorType::Rgb);
    e.write_header().unwrap().write_image_data(&rgb).unwrap();
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut t = Type::default();
    let values: Vec<f32> = (0..60).map(|i| { let x = i as f32; (0.30 + 0.16 * (x * 0.21).sin() + 0.10 * (x * 0.53).sin() + 0.42 * (-(x - 34.0).powi(2) / 40.0).exp()).clamp(0.0, 1.0) }).collect();
    for (path, c) in args.iter().zip([DAY, NIGHT]) {
        let now = Instant::now();
        let p = page(&mut t, c);
        let first = now.elapsed();
        let (mut out, mut s) = (Vec::new(), Scene::new(RIDGE, SCALE));
        enlarge(&p, SCALE, &mut out);
        let wide = (p.w * SCALE) as usize;
        let ms = |n: u32, f: &mut dyn FnMut()| { let now = Instant::now(); (0..n).for_each(|_| f()); now.elapsed().as_secs_f64() * 1e3 / f64::from(n) };
        let page_ms = ms(100, &mut || { std::hint::black_box(page(&mut t, c)); });
        let ridge_ms = ms(200, &mut || { s.ridge(&c, &values, 2.0, false); s.show(&mut out, wide); });
        println!("first {:.1} ms, page {page_ms:.2} ms, ridge {ridge_ms:.2} ms", first.as_secs_f64() * 1e3);
        save(path, wide as i32, &out);
    }
}
