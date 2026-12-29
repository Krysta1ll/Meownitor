//! The places of Meownitor. A host tells what the machine does ([`told`]), asks for a picture, shows it, and is told what was
//! struck; nothing here knows a system or a clock.

pub mod art;
pub mod chart;
pub mod ffi;
pub mod place;
pub mod props;
pub mod told;
pub mod unit;

pub use meowpuut_vista::cats::Wear;
use std::collections::HashMap;
use told::{Place, Told};
use zijing_kit::stage::{json, Stage};
use zijing_kit::{Theme, Type, DAY, NIGHT};

/// One picture's request.
#[derive(Clone, Copy, Debug)]
pub struct Ask<'a> {
    pub w: i32,
    pub h: i32,
    pub night: bool,
    /// Seconds, for what moves.
    pub t: f32,
    pub over: &'a str,
    pub down: &'a str,
    /// Where the pointer is on a chart.
    pub pointer: Option<(i32, i32)>,
}

/// What a place needs to paint itself.
pub struct Now<'a> {
    pub told: &'a Told,
    pub t: f32,
    pub night: bool,
    pub desk: &'a mut Desk,
}

/// What only the pictures know: how far a list is scrolled, and what is unfolded.
#[derive(Default)]
pub struct Desk {
    pub scroll: HashMap<String, i32>,
    pub open: String,
    /// The program whose row stays open.
    pub row: String,
    /// Which part of the ledger lies open.
    pub tab: usize,
    /// Which disk's bin stands in the storehouse, and which rules hang in the tower.
    pub disk: usize,
    pub page: usize,
    pub folded: std::collections::HashSet<String>,
    /// Milliseconds until the picture is another one by itself; 0 if it stays.
    pub beat: i32,
    /// The icons of programs, cut to 16 by 16 dots.
    pub icons: HashMap<String, Vec<u32>>,
}

#[derive(Default)]
pub struct Scene {
    pub place: Place,
    pub told: Told,
    desk: Desk,
    type_: Type,
    px: Vec<u32>,
    spots: String,
}

pub const fn theme(night: bool) -> Theme {
    if night { NIGHT } else { DAY }
}

impl Scene {
    /// Paints the place as it is now, a point to a pixel, RGBA.
    pub fn paint(&mut self, a: &Ask) -> &[u32] {
        let mut s = Stage::new(a.w, a.h, theme(a.night), &mut self.type_, a.over, a.down);
        if matches!(self.place, Place::Island | Place::Sill | Place::Plate | Place::Post) {
            // these have no ground of their own: what is not painted is seen through
            s.p.px.fill(0);
        }
        s.pointer = a.pointer;
        self.desk.beat = 0;
        let mut now = Now { told: &self.told, t: a.t, night: a.night, desk: &mut self.desk };
        place::paint(self.place, &mut s, &mut now);
        self.spots = json(&s.spots);
        self.px = s.p.px;
        &self.px
    }

    /// Goes to another place; what was unfolded in the last one is shut.
    pub fn go(&mut self, place: Place) {
        self.place = place;
        self.desk.open.clear();
    }

    pub fn size(&mut self, most: i32) -> (i32, i32) {
        place::size(self.place, &mut self.type_, &self.told, most)
    }

    /// Milliseconds until the picture changes by itself, 0 if it does not.
    #[must_use]
    pub const fn beat(&self) -> i32 {
        self.desk.beat
    }

    #[must_use]
    pub fn spots(&self) -> &str {
        &self.spots
    }

    /// An icon as 16 by 16 dots, RGBA.
    pub fn icon(&mut self, key: &str, px: &[u32]) {
        self.desk.icons.insert(key.to_owned(), px.to_vec());
    }

    /// A list was moved by so many points.
    pub fn scroll(&mut self, id: &str, by: i32) {
        *self.desk.scroll.entry(id.to_owned()).or_default() += by;
    }

    /// The bar of a list was taken to a place along it.
    pub fn roll(&mut self, id: &str, to: f32) {
        let most = self.spots.split(&format!("over:{id}\"")).nth(1).and_then(|s| s.split("\"value\":\"").nth(1)).and_then(|s| s.split(['/', '"']).nth(1)).and_then(|s| s.parse::<f32>().ok());
        self.desk.scroll.insert(id.to_owned(), (most.unwrap_or(0.0) * to) as i32);
    }

    /// Something was struck. True if it only matters here; the rest is the host's.
    pub fn act(&mut self, id: &str) -> bool {
        match id.split_once(':') {
            Some(("slip", what)) => self.desk.open = if self.desk.open == what { String::new() } else { what.to_owned() },
            Some(("row", what)) => self.desk.row = if self.desk.row == what { String::new() } else { what.to_owned() },
            Some(("disk", what)) => self.desk.disk = what.parse().unwrap_or(0),
            Some(("page", what)) => self.desk.page = what.parse().unwrap_or(0),
            Some(("tab", what)) => self.desk.tab = what.parse().unwrap_or(0),
            Some(("fold", what)) => {
                if !self.desk.folded.remove(what) { self.desk.folded.insert(what.to_owned()); }
            }
            Some(("roll" | "over", _)) => {}
            _ if id == "shut" => self.desk.open.clear(),
            _ => return false,
        }
        true
    }
}
