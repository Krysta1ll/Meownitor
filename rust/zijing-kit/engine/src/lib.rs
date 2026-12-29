//! 字景: the keyboard as a landscape in type, one engine for every platform.
//!
//! A picture is two lists: a small grid of dots for what stands in the land ([`dots::Frame`], two points to a dot on a phone), and
//! the type the land itself is set in ([`set::Set`], hair thin, at the pixels of the screen). The host hands over what is pressed
//! and how much time went by ([`engine::Vista`]) and shows both; everything seen is made here, from arithmetic alone.
//!
//! * [`dots`]: the grid. Every dot knows its colour and the plane it lies in.
//! * [`set`]: the letters, and dots and type put together in pixels.
//! * [`press`]: what every place is printed with.
//! * [`place`]: the places of 行旅, and [`road`]: which of them the cats have come to.
//! * [`cats`]: the two cats with joints and clothes.
//! * [`look`]: how a place is printed and what [`keys`] lie on it, the original's way or a festival's.
//! * [`engine`]: one keyboard with all of it.
//! * [`shader`]: what puts dots and type together on a graphics processor.

pub mod cats;
pub mod dots;
pub mod engine;
pub mod keys;
pub mod look;
pub mod place;
pub mod press;
pub mod road;
pub mod seats;
pub mod set;
pub mod shader;
