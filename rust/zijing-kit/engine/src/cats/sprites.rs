//! The heads as they were drawn, with their faces and colours.

use crate::dots::{ink, Ink};

/// 米米莫 is the black one, 莫莫 the cream one with the dark mask.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    Mimi,
    Momo,
}

named! {
    Face {
        Neutral "neutral",
        Blink "blink",
        Happy "happy",
        Smug "smug",
        Wide "wide",
        Left "left",
        Focus "focus",
        Meow "meow",
        Sparkle "sparkle",
        Love "love",
        Dizzy "dizzy",
        Angry "angry",
        Wink "wink",
        Up "up",
        Blep "blep",
        Yawn "yawn",
        /// From the side, brows down: poked once too often.
        Glare "glare",
    }
}

/// The letters of the sprites and their colours, for [`crate::dots::Frame::sprite`].
pub const INKS: [(u8, Ink); 14] = [
    (b'K', ink(0x2b_27_25)),
    (b'k', ink(0x4b_44_40)),
    (b'Y', ink(0xf3_cf_4b)),
    (b'P', ink(0x12_10_0f)),
    (b'm', ink(0xa8_85_7a)),
    (b'e', ink(0x8f_83_77)),
    (b'C', ink(0xf4_e6_d3)),
    (b'c', ink(0xe3_cf_b6)),
    (b'B', ink(0x5c_3d_2e)),
    (b'U', ink(0x8c_c6_ee)),
    (b'W', ink(0xff_ff_ff)),
    (b'n', ink(0x3a_25_1b)),
    (b'z', ink(0xc9_a5_8f)),
    (b'p', ink(0xd9_8f_86)),
];

pub(super) fn letter(c: u8) -> Ink {
    INKS.iter().find(|(l, _)| *l == c).expect("a letter of the sprites").1
}

const MIMI_HEAD: [&str; 9] = [
    "..K.....K..",
    ".KKK...KKK.",
    ".KKKk.kKKK.",
    "KKKKKKKKKKK",
    "KKKKKKKKKKK",
    "KYYPKKKYYPK",
    "KYYPKKKYYPK",
    "KKKKmKmKKKK",
    ".KKKKmKKKK.",
];

const MOMO_HEAD: [&str; 9] = [
    "..B.....B..",
    ".BBB...BBB.",
    ".BBBC.CBBB.",
    "CCCCCCCCCCC",
    "CCBBBBBBBCC",
    "CBBBBBBBBBC",
    "CBUPBBBUPBC",
    "CBUPBnBUPBC",
    ".CBBnBnBBC.",
];

const MIMI_BACK: [&str; 16] = [
    ".............K.....K..",
    "............KKK...KKK.",
    "............KKKK.KKKK.",
    "...........KKKKKKKKKKK",
    "...........KKKKKKKKKKK",
    "...........KKKKKKKKKKK",
    "...........KKKKKKKKKKK",
    "..KK.......KKKKKKKKKKK",
    ".K..........KKKKKKKKK.",
    ".K.......KKKKKKKKKKKK.",
    ".K.....KKKKKKKKKKKKKK.",
    ".KK...KKKKKKKKKKKKKKKK",
    "..KK.KKKKKKKKKKKKKKKKK",
    "..KKKKKKKKKKKKKKKKKKKK",
    "...KKKKKKKKKKKKKKKKKK.",
    "....KKKKKKKKKKK.KK.KK.",
];

const MOMO_BACK: [&str; 15] = [
    "...........B.....B..",
    "..........BBB...BBB.",
    "..........BBBB.BBBB.",
    ".........CCCCCCCCCCC",
    ".........CCCCCCCCCCC",
    ".........CCCCCCCCCCC",
    ".........CCCCCCCCCCC",
    "..BB.....CCCCCCCCCCC",
    ".B........CCCCCCCCC.",
    ".B.....CCCCCCCCCCC..",
    ".B....CCCCCCCCCCCC..",
    ".BB..CCCCCCCCCCCCC..",
    "..BBCCCCCCCCCCCCCC..",
    "...CCCCCCCCCCCCCCC..",
    "...CCCCCCCCBB.BB.BB.",
];

/// Row, column and what is laid over the head there.
type Patch = (usize, usize, &'static str);

const fn mimi_face(face: Face) -> &'static [Patch] {
    match face {
        Face::Neutral => &[],
        Face::Blink => &[(5, 1, "KKK"), (6, 1, "eee"), (5, 7, "KKK"), (6, 7, "eee")],
        Face::Happy => &[(5, 1, "KYK"), (6, 1, "YKY"), (5, 7, "KYK"), (6, 7, "YKY")],
        Face::Smug => &[(5, 1, "KKK"), (6, 1, "YYP"), (5, 7, "KKK"), (6, 7, "YYP")],
        Face::Wide => &[(4, 1, "YYY"), (5, 1, "YPY"), (6, 1, "YYY"), (4, 7, "YYY"), (5, 7, "YPY"), (6, 7, "YYY")],
        Face::Left => &[(5, 1, "PYY"), (6, 1, "PYY"), (5, 7, "PYY"), (6, 7, "PYY")],
        Face::Focus => &[(5, 1, "YKK"), (6, 1, "YYP"), (5, 7, "KKY"), (6, 7, "PYY")],
        Face::Meow => &[(8, 4, "ppp")],
        Face::Sparkle => &[(5, 1, "YWP"), (6, 1, "YYP"), (5, 7, "YWP"), (6, 7, "YYP")],
        Face::Love => &[(5, 1, "pKp"), (6, 1, "KpK"), (5, 7, "pKp"), (6, 7, "KpK")],
        Face::Dizzy => &[(5, 1, "PYP"), (6, 1, "YPY"), (5, 7, "PYP"), (6, 7, "YPY")],
        Face::Angry => &[(5, 1, "YKK"), (6, 1, "YYP"), (5, 7, "KKY"), (6, 7, "PYY")],
        Face::Wink => &[(5, 1, "KKK"), (6, 1, "eee")],
        Face::Up => &[(4, 1, "YPY"), (5, 1, "YYY"), (6, 1, "KKK"), (4, 7, "YPY"), (5, 7, "YYY"), (6, 7, "KKK")],
        Face::Blep => &[],
        Face::Yawn => &[(5, 1, "KKK"), (6, 1, "eee"), (5, 7, "KKK"), (6, 7, "eee"), (8, 4, "ppp")],
        Face::Glare => &[(4, 4, "kKk"), (5, 1, "YKK"), (6, 1, "PYY"), (7, 3, "Y"), (5, 7, "KKY"), (6, 7, "PYY"), (7, 7, "Y")],
    }
}

const fn momo_face(face: Face) -> &'static [Patch] {
    match face {
        Face::Neutral => &[],
        Face::Blink => &[(6, 2, "BB"), (7, 2, "zz"), (6, 7, "BB"), (7, 7, "zz")],
        Face::Happy => &[(6, 1, "BzB"), (7, 1, "zBz"), (6, 7, "BzB"), (7, 7, "zBz")],
        Face::Smug => &[(6, 2, "BB"), (7, 2, "UP"), (6, 7, "BB"), (7, 7, "UP")],
        Face::Wide => &[(5, 2, "UU"), (6, 2, "UP"), (7, 2, "UU"), (5, 7, "UU"), (6, 7, "UP"), (7, 7, "UU")],
        Face::Left => &[(6, 2, "PU"), (7, 2, "PU"), (6, 7, "PU"), (7, 7, "PU")],
        Face::Focus => &[(6, 2, "BU"), (7, 2, "UP"), (6, 7, "UB"), (7, 7, "PU")],
        Face::Meow => &[(8, 5, "p")],
        Face::Sparkle => &[(6, 2, "WP"), (7, 2, "UP"), (6, 7, "WP"), (7, 7, "UP")],
        Face::Love => &[(6, 2, "pp"), (7, 2, "pp"), (6, 7, "pp"), (7, 7, "pp")],
        Face::Dizzy => &[(6, 2, "PU"), (7, 2, "UP"), (6, 7, "PU"), (7, 7, "UP")],
        Face::Angry => &[(6, 2, "UB"), (7, 2, "UP"), (6, 7, "BU"), (7, 7, "PU")],
        Face::Wink => &[(6, 2, "BB"), (7, 2, "zz")],
        Face::Up => &[(5, 2, "UP"), (6, 2, "UU"), (7, 2, "BB"), (5, 7, "UP"), (6, 7, "UU"), (7, 7, "BB")],
        Face::Blep => &[],
        Face::Yawn => &[(6, 2, "BB"), (7, 2, "zz"), (6, 7, "BB"), (7, 7, "zz"), (8, 4, "ppp")],
        Face::Glare => &[(4, 4, "nBn"), (5, 1, "UB"), (6, 2, "PU"), (7, 2, "BU"), (5, 8, "BU"), (6, 7, "PU"), (7, 7, "UB")],
    }
}

pub const HEAD: usize = 11;
pub(super) type Head = [[u8; HEAD]; 9];

impl Who {
    /// The whole cat sitting, from behind.
    #[must_use]
    pub const fn back(self) -> &'static [&'static str] {
        match self {
            Self::Mimi => &MIMI_BACK,
            Self::Momo => &MOMO_BACK,
        }
    }

    /// The head alone, row by row.
    #[must_use]
    pub fn portrait(self, face: Face) -> [[Option<Ink>; HEAD]; 9] {
        self.head(face).map(|row| row.map(|c| (c != b'.').then(|| letter(c))))
    }

    /// The letters of the head with a face on it; `.` is nothing.
    pub(super) fn head(self, face: Face) -> Head {
        let (rows, patches) = match self {
            Self::Mimi => (&MIMI_HEAD, mimi_face(face)),
            Self::Momo => (&MOMO_HEAD, momo_face(face)),
        };
        let mut head = [[b'.'; HEAD]; 9];
        for (to, row) in head.iter_mut().zip(rows) {
            to.copy_from_slice(row.as_bytes());
        }
        for &(y, x, s) in patches {
            head[y][x..x + s.len()].copy_from_slice(s.as_bytes());
        }
        head
    }
}
