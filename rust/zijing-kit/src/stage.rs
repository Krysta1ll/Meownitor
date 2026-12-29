//! A page that is a place: it is painted whole, and says where on it something can be done. The host shows the picture, puts an
//! accessible control over every [`Spot`], and paints again only when what it knows, or what is under the pointer, has changed.

use crate::{Rect, Sheet, Theme, Type};

/// What a spot is to somebody who cannot see it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Button,
    /// On or off: its value is "1" or "0".
    Switch,
    /// Takes the place struck, along it, as 0 to 1: from the left, or from the top if it is higher than wide.
    Slider,
    /// Only something to be read out.
    Text,
    /// Where the host lays a field of its own to write in.
    Field,
    /// What a wheel turned over it moves; nothing else happens on it.
    Scroll,
    /// Figures over time or side by side: the host tells where on it the pointer is ([`Stage::pointer`]), to read one off.
    Chart,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spot {
    pub id: String,
    pub kind: Kind,
    pub at: Rect,
    pub name: String,
    pub value: String,
}

/// What a finger or a pointer does to a spot now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Touch {
    pub over: bool,
    pub down: bool,
}

pub struct Stage<'a> {
    pub p: Sheet,
    pub t: &'a mut Type,
    pub c: Theme,
    pub spots: Vec<Spot>,
    pub over: &'a str,
    pub down: &'a str,
    /// Where the pointer is while it is on a chart.
    pub pointer: Option<(i32, i32)>,
}

impl<'a> Stage<'a> {
    /// `over` and `down` are the ids of what the pointer is on and presses, or empty.
    #[must_use]
    pub fn new(w: i32, h: i32, c: Theme, t: &'a mut Type, over: &'a str, down: &'a str) -> Self {
        Self { p: Sheet::new(w, h, c.paper), t, c, spots: Vec::new(), over, down, pointer: None }
    }

    /// Something can be done here. Later spots lie over earlier ones. Paint by what it gives back.
    pub fn spot(&mut self, id: impl Into<String>, kind: Kind, at: Rect, name: impl Into<String>, value: impl Into<String>) -> Touch {
        let id = id.into();
        let touch = Touch { over: id == self.over, down: id == self.down };
        self.spots.push(Spot { id, kind, at, name: name.into(), value: value.into() });
        touch
    }

    /// Words, `k` points to a dot; gives back where they end.
    pub fn say(&mut self, s: &str, x: i32, y: i32, c: u32, k: i32) -> i32 {
        self.t.write(&mut self.p, s, x, y, c, k)
    }

    /// Words in the middle of a box, cut with … where they are too long.
    pub fn say_in(&mut self, s: &str, at: Rect, c: u32, k: i32) {
        let s = self.fit(s, at.w, k);
        let x = at.x + (at.w - self.t.width(&s, k)) / 2;
        self.t.write(&mut self.p, &s, x, at.y + (at.h - 12 * k) / 2 - k, c, k);
    }

    /// What was laid down since spot `from` cannot be struck outside `at`: for rows that run under an edge.
    pub fn clip(&mut self, from: usize, at: Rect) {
        for s in &mut self.spots[from..] {
            let (x0, y0) = (s.at.x.max(at.x), s.at.y.max(at.y));
            let (x1, y1) = ((s.at.x + s.at.w).min(at.x + at.w), (s.at.y + s.at.h).min(at.y + at.h));
            s.at = Rect::new(x0, y0, (x1 - x0).max(0), (y1 - y0).max(0));
        }
        let mut i = 0;
        self.spots.retain(|s| { i += 1; i <= from || s.at.w > 0 && s.at.h > 0 });
    }

    #[must_use]
    pub fn fit(&mut self, s: &str, wide: i32, k: i32) -> String {
        if self.t.width(s, k) <= wide {
            return s.to_owned();
        }
        let mut s = s.to_owned();
        while s.pop().is_some() && self.t.width(&s, k) + self.t.width("…", k) > wide {}
        s + "…"
    }
}

/// The spots as JSON, for a host in another language.
#[must_use]
pub fn json(spots: &[Spot]) -> String {
    let text = |s: &str| s.chars().fold(String::from("\""), |o, c| match c {
        '"' => o + "\\\"",
        '\\' => o + "\\\\",
        c if (c as u32) < 32 => o + &format!("\\u{:04x}", c as u32),
        c => o + c.encode_utf8(&mut [0; 4]),
    }) + "\"";
    let each: Vec<String> = spots.iter().map(|s| format!("{{\"id\":{},\"kind\":{},\"x\":{},\"y\":{},\"w\":{},\"h\":{},\"name\":{},\"value\":{}}}",
        text(&s.id), s.kind as u8, s.at.x, s.at.y, s.at.w, s.at.h, text(&s.name), text(&s.value))).collect();
    format!("[{}]", each.join(","))
}
