//! Kani harnesses for the numbers of the Sketch Paper's marks: the random shares ([`scatter`]), the places ([`within`]), and the lengths, bows and radii of the
//! fibres and the specks.
//!
//! [`rounded_to`] asks `f64::powi` for a power of ten, which Kani gives any value, so its harnesses stub it by the two powers asked for ([`power_of_ten`]).
//!
//! **Not proved here:** that the two ends of a fibre are its length apart. They are its length times a sine and a cosine from its middle, and Kani gives the two as any two
//! numbers from -1 to 1, not as a pair whose squares add up to 1. What follows from the range alone, that each end is at most 4.5 units off along each axis, is proved.

use super::*;

macro_rules! bow_law {
    ($($name:ident: $length:literal, $fifth:literal),* $(,)?) => {
        $(
            #[kani::proof]
            #[kani::stub(f64::powi, power_of_ten)]
            fn $name() {
                bow_law($length, $fifth);
            }
        )*
    };
}

bow_law! {
    the_shortest_fibre_bows_at_most_a_fifth_of_its_length: 3.0, 0.6,
    a_fibre_of_middling_length_bows_at_most_a_fifth_of_it: 6.5, 1.3,
    the_longest_fibre_bows_at_most_a_fifth_of_its_length: 9.0, 1.8,
}

macro_rules! edge_law {
    ($($name:ident: $margin:literal, $reach:literal, $high:literal),* $(,)?) => {
        $(
            #[kani::proof]
            fn $name() {
                edge_law($margin, $reach, $high);
            }
        )*
    };
}

edge_law! {
    a_fibre_stays_on_a_page_of_any_height: 0.02, 4.5, true,
    a_fibre_stays_on_a_page_of_any_width: 0.02, 4.5, false,
    a_speck_stays_on_a_page_of_any_height: 0.005, 0.6, true,
    a_speck_stays_on_a_page_of_any_width: 0.005, 0.6, false,
}

/// `f64::powi` of 10 to the powers [`rounded_to`] is given, exactly.
fn power_of_ten(base: f64, n: i32) -> f64 {
    assert!(base == 10.0 && (n == 3 || n == 4));
    if n == 3 { 1_000.0 } else { 10_000.0 }
}

/// Any share from 0 up to but not including 1, as [`scatter`] gives them.
fn any_share() -> f64 {
    let share: f64 = kani::any();
    kani::assume((0.0..1.0).contains(&share));
    share
}

/// [`scatter`] for **every** mark and channel: a share from 0 up to but not including 1, and a whole number of 2^-53.
#[kani::proof]
fn a_mark_of_the_paper_takes_a_share_from_0_up_to_1() {
    let (index, channel): (u32, u8) = (kani::any(), kani::any());
    let share = scatter(index, channel);
    assert!((0.0..1.0).contains(&share));
    let steps = share * (1_u64 << 53) as f64;
    assert!(steps == steps.trunc());
    kani::cover!((index == u32::MAX) & (channel == u8::MAX), "the last mark and channel");
}

/// [`within`] with a fibre's margin, for every share: a place from 0.02 to 0.98 of the page's side.
#[kani::proof]
#[kani::stub(f64::powi, power_of_ten)]
fn a_fibre_stands_at_least_a_fiftieth_of_the_side_from_each_edge() {
    let share = any_share();
    let place = within(share, 0.02);
    assert!((0.02..=0.98).contains(&place));
    kani::cover!(share == 0.0, "the first place");
    kani::cover!(share > 0.9999, "a place by the far margin");
}

/// [`within`] with a speck's margin, for every share: a place from 0.005 to 0.995 of the page's side.
#[kani::proof]
#[kani::stub(f64::powi, power_of_ten)]
fn a_speck_stands_at_least_a_two_hundredth_of_the_side_from_each_edge() {
    let share = any_share();
    let place = within(share, 0.005);
    assert!((0.005..=0.995).contains(&place));
    kani::cover!(share == 0.0, "the first place");
    kani::cover!(share > 0.9999, "a place by the far margin");
}

/// [`fibre_length`] for every share: 3 to 9 units.
#[kani::proof]
fn a_fibre_is_3_to_9_units_long() {
    let share = any_share();
    let length = fibre_length(share);
    assert!((3.0..=9.0).contains(&length));
    kani::cover!(length == 3.0, "the shortest");
    kani::cover!(length > 8.999, "a fibre of nearly 9 units");
}

/// [`speck_radius`] for every share: 0.25 to 0.6 units.
#[kani::proof]
#[kani::stub(f64::powi, power_of_ten)]
fn a_specks_radius_is_a_quarter_to_six_tenths_of_a_unit() {
    let share = any_share();
    let radius = speck_radius(share);
    assert!((0.25..=0.6).contains(&radius));
    kani::cover!(share == 0.0, "the smallest");
    kani::cover!(share > 0.9999, "one by the largest");
}

/// [`fibre_bow`] of a fibre of `length`, for every share: no farther to either side than `fifth`, a fifth of the length.
fn bow_law(length: f64, fifth: f64) {
    let share = any_share();
    let bow = fibre_bow(share, length);
    assert!((-fifth..=fifth).contains(&bow));
    kani::cover!(bow == -fifth, "a bow of a fifth of the length");
    kani::cover!(bow > 0.0, "a bow to the other side");
}

/// [`fibre_bow`] for every share and **every** length of a fibre: at most 1.8 units to either side, a fifth of the longest.
#[kani::proof]
#[kani::stub(f64::powi, power_of_ten)]
fn no_fibre_bows_more_than_a_fifth_of_the_longest() {
    let (share, length) = (any_share(), kani::any());
    kani::assume((3.0..=9.0).contains(&length));
    let bow = fibre_bow(share, length);
    assert!((-1.8..=1.8).contains(&bow));
}

/// [`fibre_reach`] for every length of a fibre and every sine or cosine: an end at most 4.5 units from the middle along the axis.
#[kani::proof]
#[kani::stub(f64::powi, power_of_ten)]
fn an_end_of_a_fibre_is_at_most_4_and_a_half_units_from_its_middle() {
    let (along, length): (f64, f64) = (kani::any(), kani::any());
    kani::assume((-1.0..=1.0).contains(&along) && (3.0..=9.0).contains(&length));
    let reach = fibre_reach(along, length);
    assert!((-4.5..=4.5).contains(&reach));
}

/// The marks nearest the two edges of a side, at `margin` of it and reaching `reach` units past their place, on a page of **any** height and then of **any** width from a
/// millionth of an inch to 10^12 in, beside a side so long that it is not the one the unit comes from. A unit the other side makes smaller has the marks reach less far.
fn edge_law(margin: f64, reach: f64, high: bool) {
    let side: f64 = kani::any();
    kani::assume((1.0e-6..=1.0e12).contains(&side));
    let page = if high { (1.0e13, side) } else { (side, 1.0e13) };
    let at = |share: f64, units: f64| if high { Len::new(0.0, share, units) } else { Len::new(share, 0.0, units) };
    let near = at(margin, -reach).value(page);
    let far = at(1.0 - margin, reach).value(page);
    assert!((near > 0.0) & (far < side));
    kani::cover!(far > 1.0e11, "a huge page");
}
