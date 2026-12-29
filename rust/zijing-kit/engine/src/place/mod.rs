//! The places of 行旅, each drawn for the day and for the night.

mod clouds;
mod lake;
mod land;
mod sakura;

use crate::cats::{Hat, Neck, Wear, Who};
use crate::look::Look;
use crate::press::Press;

/// Where the keyboard is. The order is the one the cards lie in at first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Place {
    Sea,
    Fields,
    Street,
    Bamboo,
    Snow,
    Moon,
    Fuji,
    Harbour,
    Volcano,
    Desert,
    Maple,
    Lunar,
    Sakura,
    Lake,
    Clouds,
    Sill,
    Xmas,
    Voyage,
}

impl Place {
    pub const ALL: [Self; 18] = [
        Self::Sea, Self::Fields, Self::Street, Self::Bamboo, Self::Snow, Self::Moon, Self::Fuji, Self::Harbour,
        Self::Volcano, Self::Desert, Self::Maple, Self::Lunar, Self::Sakura, Self::Lake, Self::Clouds, Self::Sill, Self::Xmas, Self::Voyage,
    ];

    /// Its name in stored records: ASCII, never shown.
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::Sea => "sea",
            Self::Fields => "fields",
            Self::Street => "street",
            Self::Bamboo => "bamboo",
            Self::Snow => "snow",
            Self::Moon => "moon",
            Self::Fuji => "fuji",
            Self::Harbour => "harbour",
            Self::Volcano => "volcano",
            Self::Desert => "desert",
            Self::Maple => "maple",
            Self::Lunar => "lunar",
            Self::Sakura => "sakura",
            Self::Lake => "lake",
            Self::Clouds => "clouds",
            Self::Sill => "sill",
            Self::Xmas => "xmas",
            Self::Voyage => "voyage",
        }
    }

    #[must_use]
    pub fn named(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.id() == id)
    }

    /// The place a skin gives to 字景, by the skin's id in the list of skins; none for one without a scene of its own.
    #[must_use]
    pub fn of_skin(id: &str) -> Option<Self> {
        Some(match id {
            "christmas" => Self::Xmas,
            "voyage" => Self::Voyage,
            "sill" => Self::Sill,
            "cherry_fog" => Self::Sakura,
            "water_light" => Self::Lake,
            "classic" => Self::Clouds,
            _ => return None,
        })
    }

    /// How it is printed and what keys lie on it: a festival's place has its own.
    #[must_use]
    pub fn look(self) -> Look {
        match self {
            Self::Xmas => Look::Christmas,
            _ => Look::Simple,
        }
    }

    /// What the two cats wear there.
    #[must_use]
    pub fn wear(self, who: Who) -> Wear {
        let w = Wear::default();
        match (self, who) {
            (Self::Sakura, _) => Wear { hat: Some(Hat::Flowers), ..w },
            (Self::Clouds, Who::Mimi) => Wear { neck: Some(Neck::Blue), ..w },
            (Self::Clouds, Who::Momo) => Wear { neck: Some(Neck::Pink), ..w },
            _ => self.look().wear(who),
        }
    }

    /// Its name, in Traditional and in Simplified characters.
    #[must_use]
    pub fn name(self) -> [&'static str; 2] {
        match self {
            Self::Sea => ["海"; 2],
            Self::Fields => ["山野"; 2],
            Self::Street => ["街"; 2],
            Self::Bamboo => ["竹林"; 2],
            Self::Snow => ["雪山"; 2],
            Self::Moon => ["月"; 2],
            Self::Fuji => ["富士"; 2],
            Self::Harbour => ["港灣", "港湾"],
            Self::Volcano => ["火山"; 2],
            Self::Desert => ["沙漠"; 2],
            Self::Maple => ["紅葉", "红叶"],
            Self::Lunar => ["月球"; 2],
            Self::Sakura => ["櫻花", "樱花"],
            Self::Lake => ["湖"; 2],
            Self::Clouds => ["雲海", "云海"],
            Self::Sill => ["窗台"; 2],
            Self::Xmas => ["聖誕小鎮", "圣诞小镇"],
            Self::Voyage => ["回家的路"; 2],
        }
    }

    /// How often the road comes here instead of somewhere common; 0 is common.
    #[must_use]
    pub fn rarity(self) -> f64 {
        match self {
            Self::Moon => 0.10,
            Self::Lunar => 0.04,
            _ => 0.0,
        }
    }

    pub fn print(self, p: &mut Press) {
        match self {
            Self::Sea => land::sea(p),
            Self::Fields => land::fields(p),
            Self::Street => land::street(p),
            Self::Bamboo => land::bamboo(p),
            Self::Snow => land::snow(p),
            Self::Moon => land::moon(p),
            Self::Fuji => land::fuji(p),
            Self::Harbour => land::harbour(p),
            Self::Volcano => land::volcano(p),
            Self::Desert => land::desert(p),
            Self::Maple => land::maple(p),
            Self::Lunar => land::lunar(p),
            Self::Sakura => sakura::print(p),
            Self::Lake => lake::print(p),
            Self::Clouds => clouds::print(p),
            Self::Sill => land::sill(p),
            Self::Xmas => land::xmas(p),
            Self::Voyage => land::voyage(p),
        }
    }

    /// The line in the land the cats can walk along high up, in units from the top, where there is one.
    #[must_use]
    pub fn ledge(self) -> Option<f32> {
        match self {
            Self::Sea | Self::Harbour => Some(21.0),
            Self::Street => Some(18.0),
            _ => None,
        }
    }
}
