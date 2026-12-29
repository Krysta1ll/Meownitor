//! 行旅: which place the two cats have come to. How far they have gone is the count of characters typed; how long each place lasts
//! follows from its number alone, so a change of road never moves the milestones, only what stands between them.
//!
//! The road nobody has changed is the one every version has walked since 1.4: the sea first, then a common place that is not the one
//! just left, and the two rare ones by their own odds from the third place on, never twice running.

use crate::place::Place;

/// Units a typed character is worth.
pub const PER_CHARACTER: u64 = 8;
/// The road ends here, at about a hundred million characters: it bounds every walk.
pub const LAST: u32 = 1 << 22;

/// One stretch of the road.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Leg {
    pub number: u32,
    pub place: Place,
    /// Where it begins, in units, and where the next one does.
    pub start: u64,
    pub end: u64,
}

/// The road as somebody has laid it.
#[derive(Clone, Copy, Debug)]
pub struct Road<'a> {
    /// The places it takes, in the order they were put in.
    pub pool: &'a [Place],
    /// One after the other as they lie in the pool; otherwise drawn.
    pub in_order: bool,
    /// The rare places keep their odds; otherwise they come as often as any.
    pub odds: bool,
    /// The stretch it was laid on, and where the cats stood there: that place is not cut short.
    pub from: u32,
    pub first: Place,
}

/// The road nobody has changed takes these for ever, in the order the draw has always counted them.
const COMMON: [Place; 12] = [
    Place::Fields, Place::Sea, Place::Street, Place::Bamboo, Place::Snow, Place::Moon, Place::Fuji, Place::Harbour,
    Place::Volcano, Place::Desert, Place::Maple, Place::Lunar,
];

/// The common places that came later: every road somebody has laid takes them too.
const LATER: [Place; 3] = [Place::Sakura, Place::Lake, Place::Clouds];

/// The places of a road, from what somebody has chosen: their order (places it leaves out follow in the usual one), the ones they
/// love, whether the road keeps to those, and the stretch it was laid on. Festival places and a gift come only where they are loved.
#[must_use]
pub fn pool(order: &[Place], loved: &[Place], only: bool, in_order: bool, from: u32) -> Vec<Place> {
    let laid = !loved.is_empty() || only || in_order || from > 0;
    let common = |p: &Place| COMMON.contains(p) || laid && LATER.contains(p);
    let takes = |p: &Place| loved.contains(p) || (!only || loved.is_empty()) && common(p);
    let rest = |have: &[Place], from: &[Place]| from.iter().copied().filter(|p| !have.contains(p)).collect::<Vec<_>>();
    let first = if in_order { order } else { &COMMON };
    let mut all: Vec<Place> = first.to_vec();
    all.extend(rest(&all, &Place::ALL));
    all.retain(takes);
    all
}

impl Road<'static> {
    /// The road nobody has changed.
    pub const FIRST: Self = Self { pool: &COMMON, in_order: false, odds: true, from: 0, first: Place::Sea };
}

/// The draws are the ones the first version made, in 64 bits: a rounding would send somebody elsewhere.
fn draw(k: u32, seed: i32) -> f64 {
    let n = (k as i32).wrapping_mul(374_761_393).wrapping_add(seed.wrapping_mul(668_265_263)) as u32;
    let n = (n ^ n >> 13).wrapping_mul(1_274_126_177);
    f64::from(n ^ n >> 16) / 4_294_967_296.0
}

/// How many units stretch `k` is long: 300 to 500 characters.
#[must_use]
pub fn length(k: u32) -> u64 {
    2400 + (draw(k, 777) * 1600.0) as u64
}

impl Road<'_> {
    /// The place of stretch `k`, given the one before it.
    #[must_use]
    pub fn place(&self, k: u32, before: Place) -> Place {
        if k <= self.from || self.pool.is_empty() {
            return self.first;
        }
        if self.in_order {
            let at = self.pool.iter().position(|p| *p == before).map_or(0, |i| i + 1);
            return self.pool[at % self.pool.len()];
        }
        let rarity = |p: Place| if self.odds { p.rarity() } else { 0.0 };
        if k > 1 && rarity(before) == 0.0 {
            let (u, mut lo) = (draw(k, 4242), 0.0);
            for &p in self.pool.iter().filter(|p| rarity(**p) > 0.0) {
                if (lo..lo + rarity(p)).contains(&u) {
                    return p;
                }
                lo += rarity(p);
            }
        }
        let common = || self.pool.iter().copied().filter(|p| rarity(*p) == 0.0 && *p != before);
        let n = common().count();
        // a road of one place stays in it
        common().nth((draw(k, 99) * n as f64) as usize).unwrap_or(self.pool[0])
    }

    /// The stretch a distance falls in.
    #[must_use]
    pub fn at(&self, distance: u64) -> Leg {
        let mut leg = self.start();
        while leg.end <= distance && leg.number < LAST {
            leg = self.after(&leg);
        }
        leg
    }

    #[must_use]
    pub fn start(&self) -> Leg {
        Leg { number: 0, place: self.first, start: 0, end: length(0) }
    }

    /// The stretch that follows another.
    #[must_use]
    pub fn after(&self, leg: &Leg) -> Leg {
        let number = leg.number + 1;
        Leg { number, place: self.place(number, leg.place), start: leg.end, end: leg.end + length(number) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_road_is_the_one_everybody_has_walked() {
        assert_eq!([0, 1, 2, 3, 4].map(length), [3370, 3408, 3732, 3439, 2670]);
        // the scenes of the 1.4 road, from GlyphJourney.swift
        let mut before = Place::Sea;
        let mut seen = vec![before];
        for k in 1..40 {
            before = Road::FIRST.place(k, before);
            seen.push(before);
        }
        let ids: Vec<&str> = seen.iter().map(|p| p.id()).collect();
        assert_eq!(ids.join(" "), include_str!("../tests/road.txt").trim());
        assert_eq!(Road::FIRST.at(5_000_000), Leg { number: 1560, place: Place::Maple, start: 4_998_035, end: 5_000_997 });
    }

    #[test]
    fn a_new_road_begins_where_the_cats_stand() {
        let pool = [Place::Fuji, Place::Moon, Place::Xmas];
        let from = Road::FIRST.at(20_000);
        let mut road = Road { pool: &pool, in_order: true, odds: false, from: from.number, first: from.place };
        assert_eq!(road.at(20_000).place, from.place);
        assert_eq!(road.at(from.end).place, Place::Fuji);
        assert_eq!(road.at(road.at(from.end).end).place, Place::Moon);
        road.first = Place::Moon;
        assert_eq!(road.at(from.end).place, Place::Xmas);
        road.in_order = false;
        let mut before = road.first;
        for k in from.number + 1..from.number + 400 {
            let next = road.place(k, before);
            assert!(pool.contains(&next) && next != before);
            before = next;
        }
    }

    #[test]
    fn what_is_chosen_is_what_the_road_takes() {
        assert_eq!(pool(&[], &[], false, false, 0), COMMON);
        let laid = [&COMMON[..], &LATER].concat();
        assert_eq!(pool(&Place::ALL, &[], false, false, 7), laid);
        assert_eq!(pool(&[], &[], true, false, 0), laid, "with nothing loved it takes everything");
        assert_eq!(pool(&[Place::Fuji], &[Place::Sea, Place::Voyage, Place::Fuji], true, true, 0), [Place::Fuji, Place::Sea, Place::Voyage]);
        let festive = pool(&[Place::Xmas, Place::Moon], &[Place::Xmas], false, true, 0);
        assert_eq!((festive.len(), &festive[..3]), (16, &[Place::Xmas, Place::Moon, Place::Sea][..]));
    }

    #[test]
    fn a_road_of_one_place_or_none_stays() {
        for pool in [&[Place::Snow][..], &[]] {
            let road = Road { pool, in_order: false, odds: false, from: 2, first: Place::Snow };
            assert!((0..50).all(|k| road.place(k, Place::Snow) == Place::Snow));
        }
        assert!(Road::FIRST.at(u64::MAX).number == LAST);
    }
}
