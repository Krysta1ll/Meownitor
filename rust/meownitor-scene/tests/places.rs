//! Every place, by day and by night, on made-up machines and in windows from the smallest to a very large one: what can be struck is
//! large enough and named, lies in the window, and nothing falls over.

use meownitor_scene::{told::Place, Ask, Scene};
use zijing_kit::{DAY, NIGHT};

const ALL: [&str; 14] = ["view", "field", "stall", "store", "pier", "house", "station", "line", "tower", "clock", "island", "sill", "plate", "post"];

fn state(machine: &str) -> String {
    let dir = env!("CARGO_MANIFEST_DIR");
    let out = std::env::temp_dir().join(format!("meownitor-{machine}-{}.json", std::process::id()));
    assert!(std::process::Command::new("python3").arg(format!("{dir}/examples/machines.py")).arg(machine).arg(&out).status().unwrap().success());
    let s = std::fs::read_to_string(&out).unwrap();
    std::fs::remove_file(out).unwrap();
    s
}

#[derive(serde::Deserialize)]
struct Spot { id: String, kind: u8, x: i32, y: i32, w: i32, h: i32, name: String }

fn spots(s: &Scene) -> Vec<Spot> {
    serde_json::from_str(s.spots()).unwrap()
}

#[test]
fn what_can_be_struck_is_large_enough_and_named() {
    let mut wrong = std::collections::BTreeSet::new();
    for machine in ["notebook", "small", "large"] {
        let told = state(machine);
        for name in ALL {
            let mut s = Scene::default();
            s.place = serde_json::from_value::<Place>(name.into()).unwrap();
            s.told.hear(&told).unwrap();
            let fit = s.size(960);
            let sizes = if name == "plate" { vec![(260, 40)] } else if fit.0 > 0 { vec![fit] } else { vec![(960, 640), (1120, 740), (2560, 1400)] };
            for (w, h) in sizes {
                for night in [false, true] {
                    for editing in [false, true] {
                        s.told.overview.editing = editing;
                        s.paint(&Ask { w: w & !1, h: h & !1, night, t: 1.0, over: "", down: "", pointer: Some((w / 3, h / 3)) });
                        let all = spots(&s);
                        for p in all.iter().filter(|p| p.kind <= 2) {
                            // a row that runs under the edge of its list is cut there
                            let cut = all.iter().filter(|l| l.kind == 5).any(|l| p.y == l.y || p.y + p.h == l.y + l.h);
                            if (p.w < 24 || p.h < 24 && !cut) && !p.id.starts_with("roll:") { wrong.insert(format!("{name} {} {}x{}", p.id, p.w, p.h)); }
                            if p.name.trim().is_empty() { wrong.insert(format!("{name} {} has no name", p.id)); }
                            if p.x + p.w > w + 8 && name != "station" || p.x < -8 && name != "station" { wrong.insert(format!("{name} {} lies outside at {} of {w}", p.id, p.x)); }
                        }
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Nothing told at all, as in the first moment, and nothing but noughts.
#[test]
fn an_empty_state_can_be_painted() {
    for name in ALL {
        let mut s = Scene::default();
        s.place = serde_json::from_value::<Place>(name.into()).unwrap();
        for state in ["{}", r#"{"overview":{"panels":[{"id":"a","name":"a","value":0,"course":[null,0,0]},{"id":"b","name":"b","shape":"columns","values":[]},{"id":"c","name":"c","shape":"bars"},{"id":"d","name":"d","shape":"split","whole":0,"parts":[{"name":"x"}]}]}}"#] {
            s.told.hear(state).unwrap();
            for (w, h) in [(960, 640), (336, 300)] {
                if w == 336 && !matches!(name, "clock" | "island" | "sill" | "plate" | "post") { continue; }
                s.paint(&Ask { w, h, night: true, t: 0.0, over: "", down: "", pointer: Some((40, 100)) });
            }
        }
    }
}

fn light(c: u32) -> f32 {
    let part = |s: u32| { let v = (c >> s & 255) as f32 / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } };
    0.2126 * part(16) + 0.7152 * part(8) + 0.0722 * part(0)
}

#[test]
fn words_on_wood_can_be_read() {
    for night in [false, true] {
        let w = meownitor_scene::props::wood(night);
        for ink in [w.ink, w.small, w.red] {
            let (a, b) = (light(ink), light(w.c[0]));
            let k = (a.max(b) + 0.05) / (a.min(b) + 0.05);
            assert!(k >= 4.5, "{ink:06X}: {k:.2}, night {night}");
        }
        let c = if night { NIGHT } else { DAY };
        // words in a row that is picked, and in the flag of a chart
        let k = (light(c.card).max(light(c.ink)) + 0.05) / (light(c.card).min(light(c.ink)) + 0.05);
        assert!(k >= 4.5);
    }
}

/// What is laid over a place fits into it, in the small house of the menu bar too.
#[test]
fn a_question_and_a_note_fit_everywhere() {
    let long = "一個名字很長很長的程式 Helper (Renderer) 而且還沒有結束";
    let laid = serde_json::json!({
        "ask": { "title": long, "lines": [long, long], "answers": [{ "id": "yes:0", "word": "結束" }, { "id": "yes:1", "word": "強制結束" }, { "id": "no", "word": "取消" }] },
        "note": { "word": long, "bad": true, "undo": true },
    }).to_string();
    for name in ALL.into_iter().filter(|n| !matches!(*n, "island" | "sill" | "plate" | "post")) {
        let mut s = Scene::default();
        s.place = serde_json::from_value::<Place>(name.into()).unwrap();
        s.told.hear(&laid).unwrap();
        let fit = s.size(960);
        let (w, h) = if fit.0 > 0 { fit } else { (960, 640) };
        s.paint(&Ask { w, h, night: false, t: 0.0, over: "", down: "", pointer: None });
        let all = spots(&s);
        for id in ["paper", "yes:0", "yes:1", "no"] {
            let p = all.iter().filter(|p| p.id == id).next_back().unwrap_or_else(|| panic!("{name}: no {id}"));
            assert!(p.x >= 0 && p.x + p.w <= w && p.y >= 0 && p.y + p.h <= h, "{name}: {id} lies outside");
        }
    }
}
