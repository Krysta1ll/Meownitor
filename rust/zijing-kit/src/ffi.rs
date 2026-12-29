//! For a host in Swift, Kotlin or C: one ridge of figures as pixels. A whole page is better written in Rust and handed over the same way.

use crate::{land::Scene, Rect, DAY, NIGHT};

/// Paints `values` (0 to 1) as a ridge `w` by `h` points at `scale` pixels a point. `out` holds `w * h * scale²` RGBA pixels, `w` and `h`
/// are even. Returns false, and paints nothing, when a size does not fit.
///
/// # Safety
/// `values` points to `count` floats and `out` to `capacity` pixels nobody else uses meanwhile.
#[no_mangle]
pub unsafe extern "C" fn zijing_ridge(values: *const f32, count: usize, w: i32, h: i32, scale: i32, seconds: f32, night: bool, warm: bool, out: *mut u32, capacity: usize) -> bool {
    let fits = values.is_null() || out.is_null() || w < 64 || h < 64 || w > 4096 || h > 4096 || w % 2 != 0 || h % 2 != 0 || !(1..=3).contains(&scale);
    if fits || capacity < (w * h * scale * scale) as usize {
        return false;
    }
    let (values, out) = (std::slice::from_raw_parts(values, count), std::slice::from_raw_parts_mut(out, capacity));
    let mut s = Scene::new(Rect::new(0, 0, w, h), scale);
    s.ridge(if night { &NIGHT } else { &DAY }, values, seconds, warm);
    s.show(out, (w * scale) as usize);
    true
}
