//! The places, each drawn for what it does.

pub mod clock;
pub mod field;
pub mod house;
pub mod line;
pub mod panel;
pub mod pier;
pub mod stall;
pub mod station;
pub mod store;
pub mod strips;
pub mod things;
pub mod tower;
pub mod view;

use crate::props;
use crate::told::{Place, Told};
use crate::Now;
use zijing_kit::stage::Stage;
use zijing_kit::Type;

pub fn paint(place: Place, s: &mut Stage, now: &mut Now) {
    match place {
        Place::Field => field::paint(s, now),
        Place::Stall => stall::paint(s, now),
        Place::Store => store::paint(s, now),
        Place::Pier => pier::paint(s, now),
        Place::House => house::paint(s, now),
        Place::Station => station::paint(s, now),
        Place::Line => line::paint(s, now),
        Place::Tower => tower::paint(s, now),
        Place::Clock => clock::paint(s, now),
        Place::Island => strips::island(s, now),
        Place::Sill => strips::sill(s, now),
        Place::Plate => strips::plate(s, now),
        Place::Post => strips::post(s, now),
        Place::View => view::paint(s, now),
    }
    if place == Place::Clock {
        props::note(s, &now.told.note.word, now.told.note.bad, false);
        props::question(s, &now.told.ask);
    }
    if let Some((_, here, _)) = Place::WALK.iter().find(|w| w.0 == place) {
        if now.desk.open == "ways" {
            props::ways(s, here);
        }
        let told = now.told;
        props::note(s, &told.note.word, told.note.bad, told.note.undo);
        props::sheet(s, now);
        props::question(s, &told.ask);
    }
}

/// How large a small one has to be, in points; the places fill whatever window they get.
pub fn size(place: Place, t: &mut Type, told: &Told, most: i32) -> (i32, i32) {
    match place {
        Place::Clock => clock::size(told),
        Place::Island => strips::island_size(told, most),
        Place::Sill => strips::sill_size(t, told, most),
        Place::Post => (580, 400),
        _ => (0, 0),
    }
}
