//! The two cats: sprites for the heads, limbs drawn from a pose, and a wardrobe.
//!
//! Heads, faces and proportions are pixel art as it is; body, legs and tail are drawn from the joints of a [`Pose`], so one
//! action runs into the next without a cut. Units are cells: the cat faces right, its feet are at (0, 0) and up is negative.
//! Everything is reckoned in `f64` and halves round up, as in the JavaScript the cats come from: `tests/cats.rs` holds both
//! to the same dots.

/// An enum whose kinds also have names, for settings and tools.
macro_rules! named {
    ($(#[$m:meta])* $T:ident { $($(#[$v:meta])* $V:ident $name:literal),+ $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $T { $($(#[$v])* $V),+ }

        impl $T {
            /// Every kind with its name.
            pub const NAMES: &'static [(&'static str, Self)] = &[$(($name, Self::$V)),+];
        }
    };
}

mod draw;
mod pose;
mod sprites;
mod wear;

pub use draw::{draw, Light, Look};
pub use pose::{Act, Joint, Pose};
pub use sprites::{Face, Who, HEAD, INKS};
pub use wear::{Back, Clothes, Feet, Glasses, Hat, Hold, Neck, Tail, Wear};

/// Halves go up, as JavaScript rounds; `f64::round` takes them away from zero.
fn round(x: f64) -> i32 {
    (x + 0.5).floor() as i32
}
