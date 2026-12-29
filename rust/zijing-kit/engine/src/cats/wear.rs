//! The wardrobe: small drawings laid over the cat, and colours for its body and paws.
//!
//! The letters of a drawing are the ones of [`hue`]; `.` is nothing.

use super::round;
use crate::dots::{ink, Ink};

pub(super) type Rows = &'static [&'static str];
/// A drawing and the cell of it, column and row, by which it is held.
pub(super) type Pinned = (Rows, [i32; 2]);

named! {
    Hat {
        Beanie "beanie",
        Party "party",
        Santa "santa",
        Straw "straw",
        Night "night",
        Chef "chef",
        Flowers "flowers",
        Crown "crown",
        Cap "cap",
        Sprout "sprout",
        Phones "phones",
        Frog "frog",
        Naruto "naruto",
        Knitted "knitted",
        Box "box",
        Pumpkin "pumpkin",
        Bow "bow",
        Ninja "ninja",
        Beret "beret",
        Camellia "camellia",
    }
}

named! {
    Glasses {
        Round "round",
        Sun "sun",
        Thief "thief",
        Fox "fox",
        Star "star",
    }
}

named! {
    Clothes {
        Sweater "sweater",
        Stripes "stripes",
        Raincoat "raincoat",
        Festive "festive",
        Pyjamas "pyjamas",
        Vest "vest",
        Pumpkin "pumpkin",
        Bee "bee",
        Nordic "nordic",
        Haori "haori",
        Cup "cup",
        Cake "cake",
        Slicker "slicker",
        Space "space",
        Knit "knit",
    }
}

named! {
    Neck {
        Teal "teal",
        Scarf "scarf",
        Blue "blue",
        Green "green",
        Pink "pink",
        Bell "bell",
        Tie "tie",
        Leaves "leaves",
        Petal "petal",
        Macaron "macaron",
        /// Capes that hang from the neck: pine green with a white hem, red with fur, cherry pink, a kerchief, oatmeal knit.
        Pine "pine",
        Fur "fur",
        Cherry "cherry",
        Kerchief "kerchief",
        Oat "oat",
    }
}

named! {
    Feet {
        Boots "boots",
        Socks "socks",
        Knits "knits",
        Sheep "sheep",
        Sandals "sandals",
        Bowls "bowls",
    }
}

named! {
    Back {
        Cape "cape",
        Wings "wings",
        Bee "bee",
        Sack "sack",
        Pillow "pillow",
        Pack "pack",
    }
}

named! {
    Tail {
        Ribbon "ribbon",
        Bell "bell",
        Fish "fish",
        Umbrella "umbrella",
        Duck "duck",
    }
}

named! {
    Hold {
        Lantern "lantern",
        Flag "flag",
        Cup "cup",
        Book "book",
        Umbrella "umbrella",
        Balloon "balloon",
        Net "net",
        Parcel "parcel",
        Fish "fish",
        Sparkler "sparkler",
        Rod "rod",
    }
}

/// What a cat has on. The default is nothing at all.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Wear {
    pub hat: Option<Hat>,
    pub glasses: Option<Glasses>,
    pub clothes: Option<Clothes>,
    pub neck: Option<Neck>,
    pub feet: Option<Feet>,
    pub back: Option<Back>,
    pub tail: Option<Tail>,
    pub hold: Option<Hold>,
}

/// The colours of the wardrobe. The `@` that marks a paw is a stick like `X`.
pub(super) const fn hue(c: u8) -> Ink {
    ink(match c {
        b'r' => 0xe2_57_3a,
        b'R' => 0xa8_37_2f,
        b'y' => 0xf3_b3_4b,
        b'Y' => 0xc9_8a_2e,
        b'w' => 0xfa_ef_d6,
        b'W' => 0xd9_c9_ae,
        b'b' => 0x5e_93_be,
        b'B' => 0x3c_62_8c,
        b'g' => 0x7f_a6_5a,
        b'G' => 0x55_78_3f,
        b'p' => 0xea_a0_a0,
        b'P' => 0xc9_74_80,
        b'k' => 0x3a_36_50,
        b'x' => 0xc9_8f_56,
        b's' => 0xb5_d6_dc,
        b'o' => 0xe8_87_3f,
        b'O' => 0xcf_6a_2c,
        b'l' => 0xf3_ad_6d,
        b'd' => 0x8f_4a_22,
        b't' => 0x3f_9a_90,
        b'T' => 0x2b_70_69,
        _ => 0x8f_5f_3b,
    })
}

impl Hat {
    /// The drawing, and the row of the head its bottom row lies on (0 is the tips of the ears).
    pub(super) const fn drawing(self) -> (Rows, i32) {
        match self {
            Self::Beanie => (&[
                "...ww...",
                "..rrrr..",
                ".rrrrrr.",
                "RrRrRrRr",
            ], 3),
            Self::Party => (&[
                "...y...",
                "...b...",
                "..bwb..",
                "..bbw..",
                ".wbbbb.",
            ], 2),
            Self::Santa => (&[
                ".......ww",
                "...rrrrww",
                "..rrrrr..",
                ".rrrrrr..",
                "wwwwwwww.",
            ], 3),
            Self::Straw => (&[
                "...yyyy...",
                "..yyyyyy..",
                "..rrrrrr..",
                "YyYyYyYyYy",
            ], 3),
            Self::Night => (&[
                "........ww",
                "...bbbbbww",
                "..bbBbbb..",
                ".bbbbbbb..",
                "wwwwwwwww.",
            ], 3),
            Self::Chef => (&[
                ".www.www.",
                "wwwwwwwww",
                ".wwwwwww.",
                ".WwWwWwW.",
            ], 2),
            Self::Flowers => (&[
                ".p..y..p.",
                "pyp.p.pyp",
                ".pGpGpGp.",
            ], 3),
            Self::Crown => (&[
                "y..y..y",
                "yy.y.yy",
                "yyryyry",
                "YYYYYYY",
            ], 2),
            Self::Cap => (&[
                "..gggg....",
                ".gggggg...",
                "GggggggGGG",
            ], 3),
            Self::Sprout => (&[
                "gg.gg",
                ".ggg.",
                "..G..",
                "..G..",
            ], 1),
            Self::Phones => (&[
                "...kkkkkkk...",
                "..k.......k..",
                ".............",
                ".............",
                ".............",
                "rr.........rr",
                "rr.........rr",
                "Rr.........rR",
            ], 6),
            Self::Frog => (&[
                ".gg....gg.",
                "gwkg..gwkg",
                "gggggggggg",
                "gggggggggg",
                "pg......gp",
                "pg......gp",
            ], 5),
            Self::Naruto => (&[
                "..www...",
                ".wwpwww.",
                "wwpwppww",
                "WwwppwwW",
            ], 2),
            Self::Knitted => (&[
                "....r.....",
                "..GyyyyG..",
                ".GyYyYyyG.",
                "wWwWwWwWwW",
            ], 3),
            Self::Box => (&[
                "r..b..r",
                "xx.x.xx",
                "xxxxxxx",
                "XXXXXXX",
            ], 2),
            Self::Pumpkin => (&[
                ".....gg...",
                "....g.....",
                "..ooloo...",
                ".oolooloo.",
                "OolOooOlOO",
                ".dddddddd.",
            ], 3),
            Self::Bow => (&[
                "rr...rr",
                "rrrRrrr",
                "rr...rr",
            ], 2),
            Self::Ninja => (&[
                "rrrrrrrrrrrr",
                "RRRRRRRRRRRRrr",
            ], 4),
            Self::Beret => (&[
                "...ww.gG.",
                "..rrrgrr.",
                ".rrrrrrrr",
                ".RRRRRRR.",
            ], 3),
            Self::Camellia => (&[
                ".ww......",
                "wyyw.....",
                "wyyw.....",
                ".ww......",
            ], 3),
        }
    }
}

/// A cape from the neck: its cloth and its hem, how many cells it hangs, and what holds it at the throat.
pub(super) struct Mantle {
    pub cloth: Ink,
    pub hem: Ink,
    pub long: i32,
    pub bow: Option<Ink>,
    pub bell: Option<Ink>,
    /// The hem goes round the neck as well.
    pub collar: bool,
}

const fn mantle(cloth: Ink, hem: u8, bow: u8) -> Mantle {
    Mantle { cloth, hem: hue(hem), long: 6, bow: Some(hue(bow)), bell: Some(hue(b'y')), collar: false }
}

pub(super) const PINE: Mantle = mantle(ink(0x3f_7d_58), b'w', b'R');
pub(super) const FUR: Mantle = Mantle { collar: true, ..mantle(ink(0xd0_3b_36), b'w', b'G') };
pub(super) const CHERRY: Mantle = Mantle { bow: None, bell: None, ..mantle(ink(0xe8_8f_a6), b'w', b'R') };
pub(super) const KERCHIEF: Mantle = Mantle { long: 3, bow: None, ..mantle(hue(b'r'), b'w', b'R') };
pub(super) const OAT: Mantle = mantle(ink(0xec_d9_b4), b'X', b'R');

impl Glasses {
    pub(super) const fn drawing(self) -> Rows {
        match self {
            Self::Round => &[
                ".kkkk.kkkk",
                "kw..kkw..k",
                "k...k.k..k",
                ".kkk...kkk",
            ],
            Self::Sun => &[
                "kkkkkkkkkkk",
                ".kskk.kskk.",
                ".kkkk.kkkk.",
                "..kk...kk..",
            ],
            Self::Thief => &[
                "BBBBBBBBBBBB",
                "BB...BB...BB",
                "BBBBBBBBBBBB",
            ],
            Self::Fox => &[
                "r........r",
                "ww......ww",
                "wwwwwwwwww",
                "wrr.ww.rrw",
                ".wwwwwwww.",
                "...wkkw...",
            ],
            Self::Star => &[
                ".y.......y.",
                "yyyyyyyyyyy",
                ".yyy...yyy.",
                ".y.y...y.y.",
            ],
        }
    }
}

impl Hold {
    /// What lies in the paw. The things that move are added in `draw`.
    pub(super) const fn drawing(self) -> Pinned {
        match self {
            Self::Lantern => (&[
                "@",
                "X",
                "yyy.",
                "rrrr",
                "ryyr",
                "rrrr",
                "yyy.",
                ".y..",
            ], [1, 0]),
            Self::Flag => (&[
                "Xrrrrr",
                "Xrrwrr",
                "Xrrrrr",
                "X.....",
                "X.....",
                "@.....",
            ], [0, 5]),
            Self::Cup => (&[
                ".s.s.",
                "wwwww.",
                "wwwwww",
                "@wwww.",
            ], [0, 3]),
            Self::Book => (&[
                "bb.bb",
                "bwwwb",
                "bwwwb",
                "@bbbb",
            ], [2, 3]),
            Self::Umbrella => (&[
                "......y......",
                "...rrrrrrr...",
                ".rrrwrrrwrrr.",
                "rrrrwrrrwrrrr",
                "r..r..X..r..r",
                "......X......",
                "......X......",
                "......X......",
                "......X......",
                "......@......",
            ], [6, 9]),
            Self::Balloon => (&[
                ".rrr.",
                "rwrrr",
                "rwrrr",
                "rrrrr",
                ".rrr.",
                "..R..",
                "..w..",
                "..w..",
                ".w...",
                ".w...",
                "..w..",
                "..@..",
            ], [2, 11]),
            Self::Net => (&[
                ".www.",
                "w.w.w",
                ".w.w.",
                "..X..",
                "..X..",
                "..X..",
                "..X..",
                "..@..",
            ], [2, 7]),
            Self::Parcel => (&[
                ".r.r..",
                "xxrxxx",
                "xxrxxx",
                "@xrxxx",
            ], [0, 3]),
            Self::Fish => (&[
                "b.bbb.",
                "bbbbkb",
                "@.bbb.",
            ], [0, 2]),
            Self::Sparkler => (&[
                "..X",
                ".X.",
                "@..",
            ], [0, 2]),
            Self::Rod => (&[
                ".......X",
                ".....XX.",
                "...XX...",
                ".XX.....",
                "@.......",
            ], [0, 4]),
        }
    }
}

impl Clothes {
    /// The colour at `k` from hip (0) to chest (1), `d` cells below the middle of the back.
    pub(super) fn at(self, k: f64, d: f64) -> Ink {
        let band = |n: f64| (k * n).floor() as i32;
        hue(match self {
            Self::Sweater if band(6.0) % 3 == 1 => b'w',
            Self::Sweater => b'r',
            Self::Stripes if band(7.0) % 2 != 0 => b'b',
            Self::Stripes => b'w',
            Self::Raincoat if d > 2.6 => b'Y',
            Self::Raincoat => b'y',
            Self::Festive if d < -2.8 || k > 0.97 || d.abs() < 0.6 && band(9.0) % 3 == 1 => b'y',
            Self::Festive => b'r',
            Self::Pyjamas if (band(9.0) + round(d)) % 4 == 0 => b'w',
            Self::Pyjamas => b'b',
            Self::Vest if d > 2.8 => b'G',
            Self::Vest => b'g',
            Self::Pumpkin if band(9.0) % 3 == 0 => b'O',
            Self::Pumpkin if d < -2.4 => b'l',
            Self::Pumpkin => b'o',
            Self::Bee if band(7.0) % 2 != 0 => b'd',
            Self::Bee => b'y',
            Self::Nordic if k > 0.9 => b'w',
            Self::Nordic if band(8.0) % 3 == 1 => b'b',
            Self::Nordic if band(8.0) % 3 == 2 && round(d) % 2 != 0 => b'r',
            Self::Nordic => b'w',
            Self::Haori if k > 0.9 => b'r',
            Self::Haori if d > 2.4 => b'w',
            Self::Haori => b'B',
            Self::Cup if d.abs() < 1.2 => b'r',
            Self::Cup => b'w',
            Self::Cake if d < -2.0 => b'p',
            Self::Cake if band(8.0) % 3 == 0 && d < 0.0 => b'P',
            Self::Cake => b'w',
            Self::Slicker if d > 2.6 || k > 0.92 => b'b',
            Self::Slicker => b'y',
            Self::Space if k > 0.4 && k < 0.56 => b'r',
            Self::Space if d > 2.6 => b'W',
            Self::Space => b'w',
            Self::Knit if (band(10.0) + round(d)) % 2 != 0 => b'p',
            Self::Knit => b'P',
        })
    }

    /// The end of the sleeves; clothes without it have none.
    pub(super) fn cuff(self) -> Option<Ink> {
        Some(hue(match self {
            Self::Sweater => b'R',
            Self::Raincoat => b'Y',
            Self::Festive => b'y',
            Self::Pyjamas => b'B',
            Self::Haori => b'w',
            Self::Stripes | Self::Nordic | Self::Slicker => b'b',
            Self::Space => b'r',
            Self::Knit => b'p',
            Self::Vest | Self::Pumpkin | Self::Bee | Self::Cup | Self::Cake => return None,
        }))
    }
}

impl Feet {
    /// The shoe and its shaft.
    pub(super) const fn inks(self) -> [Ink; 2] {
        let [shoe, shaft] = match self {
            Self::Boots => *b"yY",
            Self::Socks => *b"wr",
            Self::Knits => *b"ty",
            Self::Sheep => *b"ww",
            Self::Sandals => *b"xr",
            Self::Bowls => *b"rw",
        };
        [hue(shoe), hue(shaft)]
    }
}

// What hangs on the tail; ribbon and bell are made of limbs.
pub(super) const FISH: Rows = &[
    ".rr..r",
    "rwrrrr",
    "rrrrrr",
    ".rr..r",
];
pub(super) const UMBRELLA: Rows = &[
    "...r...",
    ".rrwrr.",
    "rrrwrrr",
    "r..X..r",
    "...X...",
];
pub(super) const DUCK: Rows = &[
    ".yy...",
    "yykoy.",
    ".yyyyy",
    ".yYYyy",
    "..yyy.",
];

impl Back {
    /// What is on the back, where it is pinned (from the chest) and how fast it flaps. The cape is a limb.
    pub(super) const fn drawing(self) -> Option<(Pinned, [f64; 2], f64)> {
        Some(match self {
            Self::Cape => return None,
            Self::Wings => ((&[
                "ww.......",
                "wwww.....",
                "wwwwww...",
                ".wwwwwww.",
                "..wWwwwww",
                "....WwwWw",
                "......WW.",
            ], [8, 7]), [-3.0, -3.0], 3.0),
            Self::Bee => ((&[
                ".ss......",
                "swwss....",
                "swwwwss..",
                ".swwwwws.",
                "...ssssss",
            ], [8, 5]), [-3.0, -3.0], 5.0),
            Self::Sack => ((&[
                "...XX..",
                "..xxx..",
                ".xxxxx.",
                "xxrxxxx",
                "xrrrxbx",
                "xxrxxxx",
                ".xxxxX.",
            ], [4, 5]), [-5.0, -3.0], 0.0),
            Self::Pillow => ((&[
                "b......b",
                ".bbbbbb.",
                "bbwbbybb",
                ".bbbbbb.",
                "b......b",
            ], [5, 3]), [-4.0, -4.0], 0.0),
            Self::Pack => ((&[
                "..XXX..",
                ".gggggg",
                "gGGGGGg",
                "gggyggg",
                "gGgggGg",
                ".ggggg.",
            ], [4, 5]), [-4.0, -3.0], 0.0),
        })
    }
}
