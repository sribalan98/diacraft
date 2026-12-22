//! Kani harnesses for the greys of a soft mask, a premultiplied grey laid over another ([`over`]) and the paints [`for_mask`] leaves as they are, and
//! for what the walk counts of a blur's samples ([`most_samples_covering`]) against the size of its picture ([`Grid::covering`]).
//!
//! **Not proved here:** the count of a box with two sides or four free at once ran past 300 s, so each side is free in a harness of its own.

use diacraft_render::GradientKind;

use super::*;

/// A side the harnesses of any box stay within: past it a width times a height may have no finite `f64`. The code's quotient by an infinite width is 0, which is right, but
/// the checker reports every division by an infinity as one with no answer.
pub(super) const FAR: f64 = 1.0e150;

/// [`over`] for **every** grey, alpha and grey under it (2^24 inputs). A grey no larger than its alpha, as a premultiplied one is, gives the grey plus the nearest whole
/// number to `under * (255 - a) / 255`, which is never past 255, so nothing is cut. Any other grey gives that sum held at 255.
#[kani::proof]
fn a_grey_over_another_is_their_sum_rounded_to_the_nearest_and_never_wraps() {
    let (grey, a, under): (u8, u8, u8) = (kani::any(), kani::any(), kani::any());
    let got = u32::from(over(grey, a, under));
    let shown = u32::from(under) * u32::from(255 - a);
    if grey <= a {
        assert!(got >= u32::from(grey));
        let rest = got - u32::from(grey);
        // The nearest whole number: 255 is odd, so no quotient is a half.
        assert!((rest * 255).abs_diff(shown) <= 127);
        kani::cover!((rest > 0) & (grey > 0), "a grey that lets some of the one under it through");
        kani::cover!((got == 255) & (a > 0) & (a < 255), "a sum of exactly 255");
    } else {
        assert!(got == 255 || (got >= u32::from(grey) && ((got - u32::from(grey)) * 255).abs_diff(shown) <= 127));
        kani::cover!(got == 255, "a grey past its alpha, held at 255");
    }
}

/// The ends of [`over`], for **every** grey: an opaque grey hides what is under it, and nothing laid over a grey leaves it as it is.
#[kani::proof]
fn an_opaque_grey_hides_the_one_under_it_and_a_clear_one_leaves_it() {
    let (grey, under): (u8, u8) = (kani::any(), kani::any());
    assert!(over(grey, 255, under) == grey);
    assert!(over(0, 0, under) == under);
}

/// [`over`] is **monotone**, for every input: with more alpha and the same grey it is no lighter, and with a lighter grey, or a lighter one under it, it is no darker.
#[kani::proof]
fn a_grey_over_another_is_no_lighter_with_more_alpha_and_no_darker_with_more_light() {
    let (grey, a, under): (u8, u8, u8) = (kani::any(), kani::any(), kani::any());
    let (other_grey, other_a, other_under): (u8, u8, u8) = (kani::any(), kani::any(), kani::any());
    let got = over(grey, a, under);
    if other_a >= a {
        let more = over(grey, other_a, under);
        assert!(more <= got);
        kani::cover!(more < got, "more alpha hides more of what is under it");
    }
    if other_grey >= grey {
        assert!(over(other_grey, a, under) >= got);
    }
    if other_under >= under {
        assert!(over(grey, a, other_under) >= got);
    }
}

/// [`for_mask`] leaves **every** plain colour as it is, over a backdrop or none, and a gradient with no backdrop: the paint given back is the one it was given.
#[kani::proof]
#[kani::unwind(3)]
fn a_plain_colour_and_a_gradient_over_nothing_are_left_as_they_are() {
    let color = Rgba { r: kani::any(), g: kani::any(), b: kani::any(), a: kani::any() };
    let plain = Paint::Solid(color);
    assert!(matches!(for_mask(&plain, kani::any()), Cow::Borrowed(p) if core::ptr::eq(p, &plain)));
    let kind = GradientKind::Radial { center: kurbo::Point::ZERO, radius: 1.0 };
    let gradient = Paint::Gradient(Gradient { kind, stops: vec![GradientStop { offset: 0.25, color }] });
    assert!(matches!(for_mask(&gradient, None), Cow::Borrowed(p) if core::ptr::eq(p, &gradient)));
    std::mem::forget(gradient);
}

// ---- The samples of a blur's picture ----

/// Any root at all, from 0 up: less than is known of `f64::sqrt`, so what holds with it holds with the real one.
pub(super) fn any_root(x: f64) -> f64 {
    assert!(x >= 0.0);
    let root: f64 = kani::any();
    kani::assume(root >= 0.0);
    root
}

/// The walk's count is no fewer than the samples of the picture, in a box an inch high.
fn count_law(x0: f64, x1: f64) -> Grid {
    let seen = Rect::new(x0, 0.0, x1, 72.0);
    let grid = Grid::covering(seen);
    assert!(most_samples_covering(seen) >= u64::from(grid.width) * u64::from(grid.height));
    grid
}

/// [`most_samples_covering`] counts no fewer samples than [`Grid::covering`] makes of a box an inch high from the page's corner to **any** right side.
#[kani::proof]
#[kani::stub(f64::sqrt, any_root)]
fn the_count_of_a_blurs_samples_is_no_fewer_than_its_picture_has_for_any_right_side() {
    let x1: f64 = kani::any();
    kani::assume(x1 > 0.0 && x1 <= FAR);
    let grid = count_law(0.0, x1);
    kani::cover!(grid.width == 16_384, "the widest");
}

/// [`most_samples_covering`] counts no fewer samples than [`Grid::covering`] makes of a box an inch high from **any** left side within 200 inches of the page's corner to the
/// right side of a page 8.5 in wide.
#[kani::proof]
#[kani::stub(f64::sqrt, any_root)]
fn the_count_of_a_blurs_samples_is_no_fewer_than_its_picture_has_for_any_left_side() {
    let x0: f64 = kani::any();
    kani::assume(x0 >= -14_400.0 && x0 < 612.0);
    let grid = count_law(x0, 612.0);
    kani::cover!(grid.width == 1, "the narrowest");
}
