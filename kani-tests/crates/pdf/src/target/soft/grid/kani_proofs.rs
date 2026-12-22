//! Kani proofs of the size of a blur's picture ([`Grid::covering`]):
//! - 1 to 16,384 samples along each side, for **any** box within 10^150 points of the page's corner;
//! - a density above 0, for **any** such box that starts at the corner;
//! - no more samples than a frame's soft pixels and the rounding of its sides allow, for boxes 200 inches high and up to 255 whole inches wide.
//!
//! The first two stub the square root by any number from 0 up (`any_root`, in `soft/kani_proofs.rs`), in the second never 0 for a number above 0; the
//! last takes the real root. The harnesses of that file prove that the walk counts no fewer samples than this picture has.

use diacraft_render::limits::MAX_BLUR_PIXELS_PER_FRAME;
use kurbo::Rect;

use super::super::kani_proofs::{FAR, any_root};
use super::Grid;

/// [`Grid::covering`] of **any** box whose sides lie within 10^150 points of the page's corner: a picture of 1 to 16,384 samples along each side.
#[kani::proof]
#[kani::stub(f64::sqrt, any_root)]
fn a_blurs_picture_is_1_to_16384_samples_along_each_side_for_any_box() {
    let sides: [f64; 4] = kani::any();
    let [x0, y0, x1, y1] = sides;
    let near = |v: f64| v.abs() <= FAR;
    kani::assume(near(x0) && near(y0) && near(x1) && near(y1) && x1 > x0 && y1 > y0);
    let Grid { width, height, .. } = Grid::covering(Rect::new(x0, y0, x1, y1));
    assert!((1..=16_384).contains(&width) && (1..=16_384).contains(&height));
    kani::cover!((width == 16_384) & (height == 1), "as wide and as low as can be");
}

/// [`Grid::covering`] of a box from the page's corner to **any** right side and bottom: more than no samples to a point, so that the picture's place, a quotient by them, is
/// a number.
#[kani::proof]
#[kani::stub(f64::sqrt, root_above_nought)]
fn a_blurs_picture_has_a_density_above_nought() {
    let (x1, y1): (f64, f64) = (kani::any(), kani::any());
    kani::assume(x1 > 0.0 && x1 <= FAR && y1 > 0.0 && y1 <= FAR);
    assert!(Grid::covering(Rect::new(0.0, 0.0, x1, y1)).density > 0.0);
}

/// Any root that is 0 only for 0.
fn root_above_nought(x: f64) -> f64 {
    let root = any_root(x);
    kani::assume((root > 0.0) == (x > 0.0));
    root
}

/// [`Grid::covering`] of a box from the page's corner, 200 inches high and **any** whole number of inches wide up to 255, with the real root: no more samples than the soft
/// pixels of a frame and what rounding each side up to whole samples adds.
#[kani::proof]
fn a_blurs_picture_is_no_more_than_a_frames_soft_pixels_and_the_rounding_of_its_sides() {
    let inches: u8 = kani::any();
    kani::assume(inches > 0);
    let grid = Grid::covering(Rect::new(0.0, 0.0, f64::from(inches) * 72.0, 14_400.0));
    let (w, h) = (u64::from(grid.width), u64::from(grid.height));
    // (W + 1) * (H + 1) for the sides W and H before they are rounded up.
    assert!(w * h <= MAX_BLUR_PIXELS_PER_FRAME + w + h + 1);
}
