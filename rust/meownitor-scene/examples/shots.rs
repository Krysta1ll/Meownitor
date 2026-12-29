//! shots <dir> <place[+slip]> [w h [scale]]: a place with sample data, by day and by night, and what a picture costs.
use meownitor_scene::{told::Place, Ask, Scene};
use std::time::Instant;

const SAMPLE: &str = include_str!("sample.json");

fn save(path: &str, w: i32, h: i32, px: &[u32], k: i32) {
    let mut rgb = Vec::with_capacity((w * h * k * k * 4) as usize);
    for y in 0..h * k { for x in 0..w * k { rgb.extend(px[((y / k) * w + x / k) as usize].to_le_bytes()); } }
    let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path).unwrap()), (w * k) as u32, (h * k) as u32);
    e.set_color(png::ColorType::Rgba);
    e.write_header().unwrap().write_image_data(&rgb).unwrap();
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = |i: usize, d: i32| a.get(i).and_then(|v| v.parse().ok()).unwrap_or(d);
    let (name, acts) = a[1].split_once('+').unwrap_or((&a[1], ""));
    let mut s = Scene::default();
    s.place = serde_json::from_value::<Place>(name.into()).unwrap();
    let other = std::env::var("STATE").map(|p| std::fs::read_to_string(p).unwrap());
    s.told.hear(other.as_deref().unwrap_or(SAMPLE)).unwrap();
    for x in acts.split('+').filter(|x| !x.is_empty()) { if !s.act(x) { s.told.hear(x).unwrap(); } }
    let fit = s.size(960);
    let (w, h) = if fit.0 > 0 { fit } else { (1120, 740) };
    let (w, h, k) = (n(2, w), n(3, h), n(4, 1));
    for (night, tail) in [(false, "day"), (true, "night")] {
        let ask = Ask { w, h, night, t: 2.0, over: "", down: "", pointer: std::env::var("AT").ok().and_then(|v| v.split_once(',').map(|(x, y)| (x.parse().unwrap(), y.parse().unwrap()))) };
        let px = s.paint(&ask).to_vec();
        save(&format!("{}/{}-{tail}.png", a[0], name), w, h, &px, k);
        let now = Instant::now();
        for i in 0..40 { std::hint::black_box(s.paint(&Ask { t: 2.0 + i as f32 / 8.0, ..ask })); }
        println!("{name} {tail}: {:.2} ms", now.elapsed().as_secs_f64() * 25.0);
    }
}
