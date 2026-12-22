//! Kani proof of a soft mask's gradient ([`for_mask`]) of one stop, for **every** colour, alpha and backdrop: the stop becomes an opaque grey from
//! the darker to the lighter of its own grey and the backdrop, at the same offset. `soft/kani_proofs.rs` proves the paints that are left as they are.

use std::borrow::Cow;

use diacraft_color::Rgba;
use diacraft_render::{Gradient, GradientKind, GradientStop, Paint};

use super::super::for_mask;

/// [`for_mask`] of a gradient of one stop of **every** colour and alpha over **every** backdrop: an opaque grey at the stop's own offset, from the darker to the lighter of
/// the stop's grey and the backdrop, the stop's grey when it is opaque and the backdrop when it is clear.
#[kani::proof]
#[kani::unwind(3)]
fn a_masks_gradient_is_opaque_greys_between_its_own_and_the_backdrop() {
    let color = Rgba { r: kani::any(), g: kani::any(), b: kani::any(), a: kani::any() };
    let under: u8 = kani::any();
    let kind = GradientKind::Radial { center: kurbo::Point::ZERO, radius: 1.0 };
    let paint = Paint::Gradient(Gradient { kind, stops: vec![GradientStop { offset: 0.25, color }] });
    let made = for_mask(&paint, Some(under));
    let Cow::Owned(Paint::Gradient(g)) = &made else { panic!("a gradient over a backdrop is made anew") };
    assert!(g.stops.len() == 1 && g.stops[0].offset == 0.25);
    let Rgba { r, g: green, b, a } = g.stops[0].color;
    assert!((a == 255) & (r == green) & (r == b));
    let own = color.gray().r;
    assert!(r >= own.min(under) && r <= own.max(under));
    if color.a == 255 {
        assert!(r == own);
    }
    if color.a == 0 {
        assert!(r == under);
    }
    kani::cover!((r > under) & (r < own), "a grey between a darker backdrop and the stop's own");
    kani::cover!((r < under) & (r > own), "a grey between a lighter backdrop and the stop's own");
    std::mem::forget(made);
    std::mem::forget(paint);
}
