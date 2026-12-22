use super::*;

#[test]
fn the_lines_of_an_axis_fall_at_the_origin_plus_whole_pitches() {
    let lines: Vec<f64> = marks(Marks { pitch: 0.5, origin: 0.25 }, 0.0, 2.0).map(|m| m.1).collect();
    assert_eq!(lines, vec![0.25, 0.75, 1.25, 1.75]);
    // Far along a page, the lines of a part of it are found without counting from its edge.
    let far: Vec<i64> = marks(Marks { pitch: 0.01, origin: 0.0 }, 290.0, 290.05).map(|m| m.0).collect();
    assert_eq!(far, vec![29_000, 29_001, 29_002, 29_003, 29_004, 29_005]);
}

/// A line one device pixel wide fills the pixel it is centred on, and shares itself between the two it straddles, never three.
#[test]
fn a_line_covers_one_device_pixel_or_shares_one_between_two() {
    let covered = |at: f64| line_pixels(at).unwrap();
    assert_eq!(covered(10.5), [(10, 1.0), (11, 0.0)], "centred on pixel 10");
    let [(a, sa), (b, sb)] = covered(11.0);
    assert_eq!((a, b), (10, 11));
    assert!((sa - 0.5).abs() < 1e-6 && (sb - 0.5).abs() < 1e-6, "between 10 and 11: half each");
    let [(_, sa), (_, sb)] = covered(10.8);
    assert!((sa - 0.7).abs() < 1e-5 && (sb - 0.3).abs() < 1e-5 && (sa + sb - 1.0).abs() < 1e-6);
    // At the left of the screen too.
    assert_eq!(covered(-0.5), [(-1, 1.0), (0, 0.0)]);
    for hostile in [f64::NAN, f64::INFINITY, -f64::INFINITY, 1.0e300] {
        assert!(line_pixels(hostile).is_none());
    }
    // The shares darken the paper by what one pixel would: two pixels of 218 made half as opaque add up to the 37 levels of one.
    let t = Tokens::light();
    let drop = |share: f32| 255.0 - (f32::from(t.grid_share(0, share).r()) + 255.0 * (1.0 - share));
    assert!((drop(0.5) * 2.0 - 37.0).abs() <= 2.0, "{}", drop(0.5));
    assert!((drop(0.3) + drop(0.7) - 37.0).abs() <= 2.0);
}

/// The meshes of one painted line: one quad a covered pixel, the width of one device pixel, at both scalings.
#[test]
fn a_painted_line_is_one_device_pixel_wide_at_any_scaling() {
    for ppp in [1.0_f32, 1.25, 1.5, 2.0] {
        let t = Tokens::light();
        let mut mesh = Mesh::default();
        add_line(&mut mesh, 100.5, (0.0, 50.0), ppp, &t, 0, false);
        assert_eq!(mesh.vertices.len(), 4, "{ppp}: one pixel, one quad");
        let xs: Vec<f32> = mesh.vertices.iter().map(|v| v.pos.x).collect();
        let width = xs.iter().copied().fold(f32::MIN, f32::max) - xs.iter().copied().fold(f32::MAX, f32::min);
        assert!((width * ppp - 1.0).abs() < 1e-4, "{ppp}: {width} points is one device pixel");
        let mut shared = Mesh::default();
        add_line(&mut shared, 100.0, (0.0, 50.0), ppp, &t, 0, true);
        assert_eq!(shared.vertices.len(), 8, "{ppp}: between two pixels, two quads");
        assert!(shared.vertices.iter().all(|v| v.color.a() < 255 && v.color.a() > 100), "half each: {:?}", shared.vertices[0].color);
    }
}

#[test]
fn a_ruler_tick_is_the_pitch_the_ruler_draws_at_the_zoom_in_paper_inches() {
    // A new US drawing's page, in fractional inches, whose ruler halves from an eighth.
    let inches = PageSettings { ruler_unit: Unit::InchFine, ..PageSettings::default() };
    // 32 to the inch (the root's density) wants the ticks 8 points apart: an eighth of an inch at 96 points to an inch, a quarter at half that, a half at a quarter.
    assert_eq!(ruler_tick(&inches, 96.0, true), Some(0.125));
    assert_eq!(ruler_tick(&inches, 48.0, true), Some(0.25));
    assert_eq!(ruler_tick(&inches, 24.0, false), Some(0.5));
    // The ticks the ruler draws are that far apart.
    let axis = RulerAxis { unit: Unit::InchFine, drawing_scale: 1.0, origin: 0.0 };
    let ticks = ruler_ticks(axis, 48.0, ruler_min_points(inches.ruler_density.0), 0.0, 2.0);
    assert!(ticks.windows(2).all(|t| (t[1].paper - t[0].paper - 0.25).abs() < 1e-12), "{ticks:?}");
    // A ruler in millimetres steps by 1, 2 and 5: at 96 points to an inch (3.78 points a millimetre) the least pitch of 8 points is 2.1 mm, so 5 mm. A page drawn at 1:2
    // (a drawing inch is half a paper inch) has its ticks a quarter of a drawing inch apart, an eighth of a paper inch.
    let mm = PageSettings { ruler_unit: Unit::Millimetre, ..PageSettings::default() };
    assert!((ruler_tick(&mm, 96.0, true).unwrap() - 5.0 / 25.4).abs() < 1e-12, "{:?}", ruler_tick(&mm, 96.0, true));
    let scaled = PageSettings { ruler_unit: Unit::InchFine, drawing_scale: 0.5, ..PageSettings::default() };
    assert_eq!(ruler_tick(&scaled, 96.0, true), Some(0.125));
    // No zoom, no ruler.
    assert_eq!(ruler_tick(&inches, 0.0, true), None);
    assert_eq!(ruler_tick(&inches, f64::NAN, true), None);
}

/// A ruler in fractional inches or miles (`IN_F`, `MI_F`) counts in eighths and their doublings, and feet and inches in halves of
/// its inches; one in decimal inches, miles, feet or yards in tenths, 1, 2 and 5 times a power of ten, as the reference's ruler on a decimal-inch page read (0.5, 0.2, 0.1, 0.05 and 0.02 in).
#[test]
fn fractional_rulers_count_in_eighths_and_decimal_rulers_in_tenths() {
    let at = |unit: Unit| PageSettings { ruler_unit: unit, ..PageSettings::default() };
    let near = |a: Option<f64>, b: f64| a.is_some_and(|a| (a - b).abs() < 1e-12);
    assert!(near(ruler_tick(&at(Unit::InchFine), 96.0, true), 0.125));
    assert!(near(ruler_tick(&at(Unit::Inch), 96.0, true), 0.1), "{:?}", ruler_tick(&at(Unit::Inch), 96.0, true));
    assert!(near(ruler_tick(&at(Unit::Inch), 384.0, true), 0.05), "{:?}", ruler_tick(&at(Unit::Inch), 384.0, true));
    assert!(near(ruler_tick(&at(Unit::Inch), 48.0, true), 0.2), "{:?}", ruler_tick(&at(Unit::Inch), 48.0, true));
    for unit in [Unit::InchFine, Unit::MileFine, Unit::FeetInches] {
        assert!(counts_in_halves(unit), "{unit:?}");
    }
    for unit in [Unit::Inch, Unit::Mile, Unit::Foot, Unit::Yard, Unit::Millimetre] {
        assert!(!counts_in_halves(unit), "{unit:?}");
    }
}

#[test]
fn a_ruler_density_the_rules_do_not_name_reads_as_normal() {
    assert_eq!(ruler_min_points(20.0), ruler_min_points(16.0));
}

#[test]
fn marks_are_capped_and_survive_hostile_numbers() {
    assert_eq!(marks(Marks { pitch: 1e-12, origin: 0.0 }, 0.0, 1e9).count(), MAX_MARKS);
    // A pitch that is not a number reads as the base pitch; an origin that is not a number leaves nothing to count from.
    assert_eq!(marks(Marks { pitch: f64::NAN, origin: 0.0 }, 0.0, 10.0).count(), 81);
    assert_eq!(marks(Marks { pitch: 1.0, origin: f64::NAN }, 0.0, 10.0).count(), 0);
    assert_eq!(marks(Marks { pitch: 1.0, origin: 0.0 }, f64::NAN, 3.0).count(), 4);
}

/// The labels of the ticks, with where each falls.
fn labelled(ticks: &[Tick]) -> Vec<(String, f64)> {
    ticks.iter().filter_map(|t| t.label.clone().map(|l| (l, t.paper))).collect()
}

fn axis(unit: Unit, drawing_scale: f64, origin: f64) -> RulerAxis {
    RulerAxis { unit, drawing_scale, origin }
}

#[test]
fn a_ruler_with_an_origin_reads_whole_numbers_counted_from_it() {
    // The first ruler laid its ticks from the page's edge and printed the origin away from each: with zero 0.37 inch along, 0.63, 1.63.
    // At 96 points to the inch, an eighth is 12 points, over the 8 of the finest ruler: a tick every eighth, a number every inch (a page in fractional inches, as a new
    // US drawing is).
    let ticks = ruler_ticks(axis(Unit::InchFine, 1.0, 0.37), 96.0, 8.0, 0.0, 4.0);
    let labels = labelled(&ticks);
    let words: Vec<&str> = labels.iter().map(|(l, _)| l.as_str()).collect();
    assert_eq!(words, ["0", "1", "2", "3"], "from the ruler's zero, whole inches: {words:?}");
    for (n, (_, paper)) in labels.iter().enumerate() {
        assert!((paper - (0.37 + n as f64)).abs() < 1e-9, "the number {n} falls {paper} inches along");
    }
    // Behind zero the numbers are negative whole inches.
    let behind = ruler_ticks(axis(Unit::InchFine, 1.0, 3.2), 96.0, 8.0, 0.0, 4.0);
    assert_eq!(labelled(&behind).iter().map(|(l, _)| l.as_str()).collect::<Vec<_>>(), ["-3", "-2", "-1", "0"]);
}

#[test]
fn a_page_in_millimetres_counts_millimetres_and_not_inches() {
    // 1 mm is 1/25.4 inch. Zero 1 inch along; at 96 points to the inch a millimetre is 3.78 points, so the 8 point tick is 2.12 mm: ticks every
    // 5 mm, a number every 20.
    let ticks = ruler_ticks(axis(Unit::Millimetre, 1.0, 1.0), 96.0, 8.0, 0.0, 6.0);
    let labels = labelled(&ticks);
    let words: Vec<&str> = labels.iter().map(|(l, _)| l.as_str()).collect();
    assert_eq!(words, ["-20", "0", "20", "40", "60", "80", "100", "120"], "{words:?}");
    let at = |word: &str| labels.iter().find(|(l, _)| l == word).map(|(_, p)| *p).unwrap();
    assert!((at("0") - 1.0).abs() < 1e-9 && (at("20") - (1.0 + 20.0 / 25.4)).abs() < 1e-9, "20 mm along from zero, not 20 inches");
    // The ticks between are 5 mm apart.
    let paper: Vec<f64> = ticks.iter().map(|t| t.paper).collect();
    assert!((paper[1] - paper[0] - 5.0 / 25.4).abs() < 1e-9);
    // Every number is whole.
    assert!(words.iter().all(|w| w.parse::<i64>().is_ok()), "{words:?}");
}

#[test]
fn the_ruler_measures_at_the_drawing_scale() {
    // In feet, with zero 12 drawing inches along, a point 36 drawing inches along reads 2 feet (the origin taken off, then the
    // unit): ignoring the origin gives 3 and ignoring the unit gives 24. With a page scaled 1 inch of paper to 12 of drawing it is
    // 3 inches along the paper.
    let scale = 1.0 / 12.0;
    let ticks = ruler_ticks(axis(Unit::Foot, scale, 12.0), 96.0, 8.0, 0.0, 1.0);
    let labels = labelled(&ticks);
    let at = |word: &str| labels.iter().find(|(l, _)| l == word).map(|(_, p)| *p).unwrap();
    // 2 feet past zero is 12 + 24 = 36 drawing inches, 36 / 12 = 3 paper inches.
    assert!((at("0") - 1.0).abs() < 1e-9, "zero is 12 drawing inches, 1 inch of paper: {}", at("0"));
    let two = ruler_ticks(axis(Unit::Foot, scale, 12.0), 96.0, 8.0, 0.0, 4.0);
    let found = labelled(&two).into_iter().find(|(l, _)| l == "2").map(|(_, p)| p).unwrap();
    assert!((found - 3.0).abs() < 1e-9, "2 ft along from zero is 3 inches of paper: {found}");
}

#[test]
fn numbers_are_whole_at_every_zoom_in_every_unit_that_has_a_unit_step() {
    for unit in [Unit::Inch, Unit::Foot, Unit::Millimetre, Unit::Centimetre, Unit::Metre, Unit::Point] {
        for points_per_inch in [4.0, 24.0, 96.0, 384.0] {
            let ticks = ruler_ticks(axis(unit, 1.0, 0.37), points_per_inch, 8.0, 0.0, 30.0);
            for (label, _) in labelled(&ticks) {
                let n: f64 = label.parse().unwrap();
                assert!(label.len() <= 10, "{unit:?} at {points_per_inch}: {label}");
                // Zoomed in far enough that a unit is wide, a ruler may number halves, quarters or tenths; never a long decimal.
                assert!(label.split('.').nth(1).is_none_or(|d| d.len() <= 3), "{unit:?} at {points_per_inch}: {label} ({n})");
            }
        }
    }
    // At the usual zoom the numbers of a new drawing's ruler, in fractional inches, are all whole.
    let usual = labelled(&ruler_ticks(axis(Unit::InchFine, 1.0, 0.37), 96.0, 8.0, 0.0, 30.0));
    assert!(usual.iter().all(|(l, _)| l.parse::<i64>().is_ok()));
}

#[test]
fn a_ruler_survives_hostile_numbers() {
    let hostile = [f64::NAN, f64::INFINITY, -1.0, 0.0, 1.0e300];
    for a in hostile {
        for b in hostile {
            let _ = ruler_ticks(axis(Unit::Inch, a, b), a, b, a, b);
            let _ = ruler_ticks(axis(Unit::Millimetre, b, a), 96.0, 8.0, a, b);
        }
    }
    assert!(ruler_ticks(axis(Unit::Inch, 1.0, 0.0), 96.0, 8.0, 0.0, 1.0e12).len() <= MAX_MARKS);
    assert!(ruler_ticks(axis(Unit::Inch, 1.0, 0.0), 0.0, 8.0, 0.0, 4.0).is_empty());
}

#[test]
fn ruler_numbers_are_short() {
    assert_eq!(ruler_label(0.0), "0");
    assert_eq!(ruler_label(-0.0004), "0");
    assert_eq!(ruler_label(2.0), "2");
    assert_eq!(ruler_label(0.5), "0.5");
    assert_eq!(ruler_label(0.125), "0.125");
    assert_eq!(ruler_label(-1.25), "-1.25");
}

/// On an unscaled page a ruler in decimal miles or kilometres has ticks a few millionths of the unit apart. Each number written must
/// differ from the others and stand where the tick it names falls.
#[test]
fn a_ruler_in_decimal_miles_or_kilometres_writes_numbers_that_differ() {
    for unit in [Unit::Mile, Unit::Kilometre] {
        let per_unit = diacraft_engine::lengths::inches_per_unit(diacraft_engine::lengths::ruler_unit(unit));
        let found = labelled(&ruler_ticks(axis(unit, 1.0, 0.0), 96.0, 8.0, 0.0, 4.0));
        let words: Vec<&str> = found.iter().map(|(l, _)| l.as_str()).collect();
        assert!(words.len() >= 3, "{unit:?}: {words:?}");
        let mut distinct = words.clone();
        distinct.sort_unstable();
        distinct.dedup();
        assert_eq!(distinct.len(), words.len(), "{unit:?}: {words:?}");
        for (word, paper) in &found {
            let read: f64 = word.parse().unwrap();
            assert!((read - paper / per_unit).abs() * per_unit < 1.0e-3, "{unit:?}: {word} at {paper} inches");
        }
    }
}
