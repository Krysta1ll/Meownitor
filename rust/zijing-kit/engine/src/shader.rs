//! What puts the two lists of a picture together on a graphics processor, as [`crate::set::compose`] does without one.

/// Metal: `vista_page_*` and `vista_letter_*`.
pub const METAL: &str = concat!(include_str!("shader/vista.metal"), "\0");

/// GLSL ES 3.00: the page's vertex and fragment stages, then the letters'.
pub const GLES: [&str; 4] = [
    concat!(include_str!("shader/page.vert"), "\0"),
    concat!(include_str!("shader/common.glsl"), include_str!("shader/page.frag"), "\0"),
    concat!(include_str!("shader/letter.vert"), "\0"),
    concat!(include_str!("shader/common.glsl"), include_str!("shader/letter.frag"), "\0"),
];
