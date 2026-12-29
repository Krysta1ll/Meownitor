//! For Swift: a scene behind a handle. Every pointer that is given back stays good until the next call on the same handle.
//!
//! Safety, for all of it: `m` comes from [`meow_new`], is used by one thread at a time and not after [`meow_free`]; strings are null
//! or C strings.
#![allow(clippy::missing_safety_doc)]

use crate::{told::Place, Ask, Scene};
use std::ffi::{c_char, CStr, CString};

pub struct Meow {
    scene: Scene,
    spots: CString,
    px: Vec<u32>,
}

unsafe fn text<'a>(s: *const c_char) -> &'a str {
    if s.is_null() { "" } else { CStr::from_ptr(s).to_str().unwrap_or("") }
}

fn named(s: &str) -> Option<Place> {
    serde_json::from_value(s.into()).ok()
}

#[no_mangle]
pub unsafe extern "C" fn meow_new(place: *const c_char) -> *mut Meow {
    let mut scene = Scene::default();
    scene.place = named(text(place)).unwrap_or_default();
    Box::into_raw(Box::new(Meow { scene, spots: CString::default(), px: Vec::new() }))
}

#[no_mangle]
pub unsafe extern "C" fn meow_free(m: *mut Meow) {
    if !m.is_null() { drop(Box::from_raw(m)); }
}

/// Goes to another place; false if there is none of that name.
#[no_mangle]
pub unsafe extern "C" fn meow_go(m: *mut Meow, place: *const c_char) -> bool {
    let Some(place) = named(text(place)) else { return false };
    (*m).scene.go(place);
    true
}

/// Takes over the parts of the state that are in `json`; false if they do not fit.
#[no_mangle]
pub unsafe extern "C" fn meow_tell(m: *mut Meow, json: *const c_char) -> bool {
    (*m).scene.told.hear(text(json)).is_ok()
}

/// `rgba` points to 16 by 16 pixels.
#[no_mangle]
pub unsafe extern "C" fn meow_icon(m: *mut Meow, key: *const c_char, rgba: *const u32) {
    (*m).scene.icon(text(key), std::slice::from_raw_parts(rgba, 256));
}

/// Paints the place, a pixel to a point: `w * h` pixels, both even, blue first in memory: what
/// CoreAnimation takes without turning it round. A pointer that is on no chart has a negative `px`.
#[no_mangle]
pub unsafe extern "C" fn meow_paint(m: *mut Meow, w: i32, h: i32, night: bool, t: f32, over: *const c_char, down: *const c_char, px: i32, py: i32) -> *const u32 {
    let (w, h) = (w.clamp(32, 4096) & !1, h.clamp(32, 4096) & !1);
    let m = &mut *m;
    let px = m.scene.paint(&Ask { w, h, night, t, over: text(over), down: text(down), pointer: (px >= 0).then_some((px, py)) });
    m.px.clear();
    m.px.extend(px.iter().map(|c| c & 0xff00_ff00 | c << 16 & 0xff_0000 | c >> 16 & 0xff));
    m.spots = CString::new(m.scene.spots()).unwrap_or_default();
    m.px.as_ptr()
}

/// What can be done on the last picture, as JSON.
#[no_mangle]
pub unsafe extern "C" fn meow_spots(m: *const Meow) -> *const c_char {
    (*m).spots.as_ptr()
}

/// Milliseconds until the picture is another one by itself, 0 if it stays.
#[no_mangle]
pub unsafe extern "C" fn meow_beat(m: *const Meow) -> i32 {
    (*m).scene.beat()
}

/// A spot was struck. True if that only changes the picture; the rest is the host's to do.
#[no_mangle]
pub unsafe extern "C" fn meow_act(m: *mut Meow, id: *const c_char) -> bool {
    (*m).scene.act(text(id))
}

#[no_mangle]
pub unsafe extern "C" fn meow_scroll(m: *mut Meow, id: *const c_char, by: i32) {
    (*m).scene.scroll(text(id), by);
}

#[no_mangle]
pub unsafe extern "C" fn meow_roll(m: *mut Meow, id: *const c_char, to: f32) {
    (*m).scene.roll(text(id), to);
}

/// How large a small place has to be, no wider than `most`; 0 by 0 for one that fills its window.
#[no_mangle]
pub unsafe extern "C" fn meow_size(m: *mut Meow, most: i32, w: *mut i32, h: *mut i32) {
    (*w, *h) = (*m).scene.size(most);
}
