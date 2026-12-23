use super::*;
use crate::write::styling::fx::gradient_key::GRADIENT_PREFIX;
use crate::write::styling::fx::hatch_key::HATCH_PREFIX;

pub(super) fn gradient(dir: u8, angle: u16, stops: &[(u32, u16)]) -> GradientKey {
    let mut list = [Stop::default(); MOST_STOPS];
    for (slot, (rgb, pos)) in list.iter_mut().zip(stops) {
        *slot = Stop { rgb: *rgb, pos: *pos };
    }
    GradientKey { dir, angle, n: stops.len() as u8, stops: list }
}

/// The names of the keys this module makes are read back as the keys, and every name that is not the canonical one of a key is no key.
#[test]
fn a_name_is_made_from_the_key_and_the_key_from_the_name() {
    let keys = [
        gradient(0, 0, &[(0xff0000, 0), (0x0000ff, 1000)]),
        gradient(0, 900, &[(0xff0000, 0), (0x00ff00, 250), (0x0000ff, 1000)]),
        gradient(3, 0, &[(0x102030, 0), (0xffffff, 1000)]),
        gradient(12, 0, &[(0x000000, 0), (0x000001, 333), (0x0a0b0c, 334), (0xffffff, 1000)]),
        gradient(0, 3599, &[(0xabcdef, 0); MOST_STOPS]),
    ];
    for key in keys {
        let name = key.name();
        assert_eq!(GradientKey::of_name(&name), Some(key), "{name}");
        assert_eq!(Fx::of_name(&name), Some(Fx::Gradient(key)));
    }
    assert_eq!(gradient(0, 900, &[(0xff0000, 0), (0x0000ff, 1000)]).name(), "DiaCraft_20_gradient_20_0_20_900_20_ff0000p0_20_0000ffp1000");
    for bad in [
        "DiaCraft_20_gradient_20_0_20_900_20_ff0000p0",
        "DiaCraft_20_gradient_20_00_20_900_20_ff0000p0_20_0000ffp1000",
        "DiaCraft_20_gradient_20_0_20_900_20_FF0000p0_20_0000ffp1000",
        "DiaCraft_20_gradient_20_0_20_900_20_ff0000p00_20_0000ffp1000",
        "DiaCraft_20_gradient_20_0_20_900_20_ff0000p1000_20_0000ffp0",
        "DiaCraft_20_gradient_20_14_20_0_20_ff0000p0_20_0000ffp1000",
        "DiaCraft_20_gradient_20_3_20_900_20_ff0000p0_20_0000ffp1000",
        "DiaCraft_20_gradient_20_0_20_3600_20_ff0000p0_20_0000ffp1000",
        "DiaCraft_20_gradient_20_0_20_900_20_ff0000p0_20_0000ffp1001",
        "DiaCraft_20_gradient_20_0_20_900_20_ff000p0_20_0000ffp1000",
        "DiaCraft_20_gradient_20_",
        "gradient",
        "",
    ] {
        assert_eq!(GradientKey::of_name(bad), None, "{bad:?}");
    }
    // More stops than a gradient has.
    let long = format!("{GRADIENT_PREFIX}0{SEP}0{}", (0..11).map(|i| format!("{SEP}000000p{}", i * 10)).collect::<String>());
    assert_eq!(GradientKey::of_name(&long), None);
}

/// A name of a file may be as long as the file: a part that is no colour, no number or no place is refused by its length, before any digit of it is read.
#[test]
fn a_name_as_long_as_a_file_is_refused_and_not_read_to_its_end() {
    let long = "0".repeat(2_000_000);
    for name in [
        format!("{GRADIENT_PREFIX}0{SEP}0{SEP}{long}p0{SEP}00ff00p1000"),
        format!("{GRADIENT_PREFIX}0{SEP}0{SEP}ff0000p{long}{SEP}00ff00p1000"),
        format!("{GRADIENT_PREFIX}{long}{SEP}0{SEP}ff0000p0{SEP}00ff00p1000"),
        format!("{GRADIENT_PREFIX}0{SEP}{long}{SEP}ff0000p0{SEP}00ff00p1000"),
        format!("{GRADIENT_PREFIX}0{SEP}0{}", format!("{SEP}00ff00p1").repeat(200_000)),
        format!("{HATCH_PREFIX}4{SEP}{long}"),
        format!("{HATCH_PREFIX}{long}{SEP}202020"),
    ] {
        assert_eq!(Fx::of_name(&name), None, "{}", &name[..40]);
    }
}

#[test]
fn a_hatch_name_says_the_number_and_the_colour_and_no_other_name_is_a_hatch() {
    let key = HatchKey { pattern: 4, rgb: 0x202020 };
    assert_eq!(key.name(), "DiaCraft_20_hatch_20_4_20_202020");
    assert_eq!(HatchKey::of_name(&key.name()), Some(key));
    for pattern in 0..=255u8 {
        let key = HatchKey { pattern, rgb: 0xabcdef };
        assert_eq!(HatchKey::of_name(&key.name()).is_some(), hatch_form(pattern).is_some(), "{pattern}");
    }
    for bad in [
        "DiaCraft_20_hatch_20_4_20_20202",
        "DiaCraft_20_hatch_20_04_20_202020",
        "DiaCraft_20_hatch_20_8_20_202020",
        "DiaCraft_20_hatch_20_4_20_ABCDEF",
        "DiaCraft_20_hatch_20_4",
    ] {
        assert_eq!(HatchKey::of_name(bad), None, "{bad}");
    }
}

/// The angle is 90 degrees less DiaCraft's (measured: LibreOffice turns it counterclockwise from a start at the top), in tenths of a degree, and never 3600 or more.
#[test]
fn the_angle_of_the_file_is_ninety_degrees_less_the_angle_of_the_cell() {
    use std::f64::consts::{FRAC_PI_2, PI};
    for (radians, tenths) in [
        (0.0, 900),
        (FRAC_PI_2, 0),
        (PI, 2700),
        (3.0 * FRAC_PI_2, 1800),
        (-FRAC_PI_2, 1800),
        (1.0_f64.to_radians(), 890),
        (91.0_f64.to_radians(), 3590),
        (2.0 * PI, 900),
    ] {
        assert_eq!(odf_angle_tenths(radians), tenths, "{radians}");
    }
    assert_eq!(odf_angle_tenths(f64::NAN), 0);
    assert_eq!(odf_angle_tenths(f64::INFINITY), 0);
    assert!(odf_angle_tenths(1e300) < 3600);
}

/// A stipple is drawn as one flat mixture (`render`'s `pattern.rs`), so the file says that colour: the marks' share of each channel, rounded as `Rgba::lerp` rounds.
#[test]
fn a_stipple_is_the_flat_mixture_of_its_two_colours() {
    assert_eq!(mixture(0xffffff, 0x000000, 0.5), 0x808080);
    assert_eq!(mixture(0xfff0c0, 0xa02010, 0.5), 0xd0 << 16 | 0x88 << 8 | 0x68);
    assert_eq!(mixture(0x102030, 0xa0b0c0, 0.0), 0x102030);
    assert_eq!(mixture(0x102030, 0xa0b0c0, 1.0), 0xa0b0c0);
    for (pattern, share) in [(8, 0.85), (9, 0.5), (10, 0.35), (11, 0.2), (12, 0.1), (17, 0.5), (18, 0.6), (24, 0.5)] {
        assert_eq!(stipple_share(pattern), Some(share), "{pattern}");
    }
    for pattern in (0..=255u8).filter(|p| ![8, 9, 10, 11, 12, 17, 18, 24].contains(p)) {
        assert_eq!(stipple_share(pattern), None, "{pattern}");
    }
    // The lines of a hatch and the stipples are the 23 patterns from 2 to 24 between them.
    for pattern in 2..=24u8 {
        assert!(hatch_form(pattern).is_some() != stipple_share(pattern).is_some(), "{pattern}");
    }
}
