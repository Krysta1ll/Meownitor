//! icon <machine|monitor|paper> <out.png>: 1024 by 1024, in 64 dots, for `iconutil`. Rounded as macOS rounds its own.
use meowpuut_vista::cats::{draw, Act, Look, Who};
use meowpuut_vista::dots::{ink, Frame};
use zijing_kit::DAY;

const G: i32 = 64;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut f = Frame::new(G, G);
    let (paper, card, line, red, shade, blue) = (ink(DAY.paper), ink(DAY.card), ink(DAY.line), ink(DAY.red), ink(DAY.shade), ink(DAY.blue));
    let (gold, green, white) = (ink(DAY.gold), ink(DAY.green), ink(0xFF_FF_FF));
    f.rect(0, 0, G, G, paper);
    let cat = |f: &mut Frame, who, act: Act, x, y, flip| draw(f, who, &act.pose(0.4), x, y, &Look { flip, ..Look::default() });
    match a[0].as_str() {
        // a computer, and in it another one, out of which he looks
        "machine" => {
            f.rect(6, 9, 52, 39, line);
            f.rect(5, 10, 54, 37, line);
            f.rect(8, 12, 48, 32, blue);
            f.rect(27, 48, 10, 5, line);
            f.rect(19, 53, 26, 3, line);
            f.rect(14, 16, 36, 25, line);
            f.rect(15, 17, 34, 23, card);
            f.rect(15, 17, 34, 5, red);
            [18, 22, 26].iter().for_each(|x| f.rect(*x, 19, 2, 2, white));
            cat(&mut f, Who::Mimi, Act::Sit, 30, 40, false);
        }
        // how much is in use, and she on the fullest
        "monitor" => {
            f.rect(5, 55, 54, 2, line);
            for (i, (high, c)) in [(14, blue), (22, blue), (11, green), (18, gold), (31, red), (31, red)].into_iter().enumerate() {
                let x = 6 + i as i32 * 9;
                let n = high / 4;
                (0..n).for_each(|k| f.rect(x, 52 - k * 4, 7, 3, c));
                (n..8).for_each(|k| f.rect(x, 52 - k * 4, 7, 3, shade));
            }
            (5..9).for_each(|k| f.rect(42, 52 - k * 4 + 1, 16, 3, paper));
            (0..7).for_each(|k| { f.rect(42, 52 - k * 4, 7, 3, red); f.rect(51, 52 - k * 4, 7, 3, red); });
            cat(&mut f, Who::Momo, Act::Sit, 46, 27, true);
        }
        // a desk's picture: its bar, its dock, and a land behind them
        _ => {
            f.rect(0, 0, G, G, card);
            f.oval(43.0, 24.0, 11.0, 11.0, |_, _, _| Some(red));
            for x in 0..G {
                let q = f64::from(x);
                let far = 40 - (13.0 * (-(q - 16.0).powi(2) / 110.0).exp() + 5.0 * (-(q - 52.0).powi(2) / 90.0).exp()) as i32;
                (far..G).filter(|y| (x + y) % 2 == 0).for_each(|y| f.rect(x, y, 1, 1, blue));
                f.rect(x, far, 1, 2, line);
                let near = 43 - (3.0 * (q * 0.13 + 1.0).sin()) as i32;
                f.rect(x, near, 1, G - near, green);
            }
            f.rect(0, 0, G, 6, line);
            f.rect(5, 2, 3, 2, card);
            [10, 16, 21].iter().for_each(|x| f.rect(*x, 2, 4, 2, shade));
            f.rect(52, 2, 7, 2, shade);
            cat(&mut f, Who::Mimi, Act::Sit, 24, 46, false);
            f.rect(11, 50, 42, 10, line);
            f.rect(12, 51, 40, 8, paper);
            [red, blue, gold, green, line].into_iter().enumerate().for_each(|(i, c)| f.rect(14 + i as i32 * 8, 53, 5, 4, c));
        }
    }
    // the plate macOS gives an icon: 824 of 1024 points, its corners a superellipse
    let (n, mut out) = (1024, Vec::with_capacity(1024 * 1024 * 4));
    for y in 0..n {
        for x in 0..n {
            let part = |v: i32| (f64::from(v) + 0.5 - 512.0).abs() / 412.0;
            let d = part(x).powf(5.0) + part(y).powf(5.0);
            let at = |v: i32| ((v - 100) * G / 824).clamp(0, G - 1);
            let c = if d > 0.90 { line } else { f.px[(at(y) * G + at(x)) as usize] };
            let [r, g, b, _] = c.to_le_bytes();
            out.extend(if d > 1.0 { [0; 4] } else { [r, g, b, 255] });
        }
    }
    let mut e = png::Encoder::new(std::fs::File::create(&a[1]).unwrap(), n as u32, n as u32);
    e.set_color(png::ColorType::Rgba);
    e.write_header().unwrap().write_image_data(&out).unwrap();
}
