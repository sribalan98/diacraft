use super::*;

/// Each pattern of the table as ODF says it for a round or projecting cap (from the table in the specification, not from the code's own): `(pattern, dots1, length1, dots2,
/// length2, distance)`.
const ROUND: [(u8, u32, u32, u32, u32, u32); 22] = [
    (2, 1, 700, 0, 0, 500),
    (3, 1, 0, 0, 0, 500),
    (4, 1, 700, 1, 0, 500),
    (5, 1, 700, 2, 0, 500),
    (6, 2, 700, 1, 0, 500),
    (7, 1, 1900, 1, 700, 500),
    (8, 1, 1900, 2, 700, 500),
    (9, 1, 300, 0, 0, 300),
    (10, 1, 0, 0, 0, 300),
    (11, 1, 300, 1, 0, 300),
    (12, 1, 300, 2, 0, 300),
    (13, 2, 300, 1, 0, 300),
    (14, 1, 900, 1, 300, 300),
    (15, 1, 900, 2, 300, 300),
    (16, 1, 1500, 0, 0, 900),
    (17, 1, 0, 0, 0, 900),
    (18, 1, 1500, 1, 0, 900),
    (19, 1, 1500, 2, 0, 900),
    (20, 2, 1500, 1, 0, 900),
    (21, 1, 3900, 1, 1500, 900),
    (22, 1, 3900, 2, 1500, 900),
    (23, 1, 100, 0, 0, 200),
];

fn form(pattern: u8, flat: bool) -> (u32, u32, u32, u32, u32) {
    let f = DashKey { pattern, flat }.form().unwrap_or_else(|| panic!("no form for {pattern}"));
    (f.dots1, f.length1, f.dots2, f.length2, f.distance)
}

#[test]
fn every_pattern_of_the_table_is_its_runs_in_percent_of_the_weight() {
    for (n, d1, l1, d2, l2, gap) in ROUND {
        assert_eq!(form(n, false), (d1, l1, d2, l2, gap), "pattern {n}");
    }
}

#[test]
fn the_flat_form_makes_each_mark_a_weight_longer_and_each_gap_a_weight_shorter() {
    for (n, d1, l1, d2, l2, gap) in ROUND {
        // A second kind of mark is only there when the pattern has one; a dot of 0 is one weight long under a flat cap.
        let want = (d1, l1 + 100, d2, if d2 > 0 { l2 + 100 } else { 0 }, gap - 100);
        assert_eq!(form(n, true), want, "pattern {n}, flat");
    }
    // The cases prints: 8, 4 for 7, 5; 4, 2 for 3, 3; 1, 4 for 0, 5; 2, 1 for 1, 2.
    assert_eq!(form(2, true), (1, 800, 0, 0, 400));
    assert_eq!(form(9, true), (1, 400, 0, 0, 200));
    assert_eq!(form(3, true), (1, 100, 0, 0, 400));
    assert_eq!(form(23, true), (1, 200, 0, 0, 100));
}

#[test]
fn a_form_read_back_as_runs_is_the_row_of_the_table() {
    // The marks in the order ODF draws them (the first kind, then the second) and the gap after each are the table's list, read around its cycle.
    for (n, table) in PATTERNS {
        for flat in [false, true] {
            let f = DashKey { pattern: n, flat }.form().unwrap();
            let mut runs = Vec::new();
            for _ in 0..f.dots1 {
                runs.extend([f64::from(f.length1) / 100.0, f64::from(f.distance) / 100.0]);
            }
            for _ in 0..f.dots2 {
                runs.extend([f64::from(f.length2) / 100.0, f64::from(f.distance) / 100.0]);
            }
            let back = |i: usize, v: f64| {
                if !flat {
                    v
                } else if i.is_multiple_of(2) {
                    v - 1.0
                } else {
                    v + 1.0
                }
            };
            assert_eq!(runs.len(), table.len(), "pattern {n}");
            for (i, (got, want)) in runs.iter().zip(table.iter()).enumerate() {
                assert!((back(i, *got) - want).abs() < 1e-9, "pattern {n} flat {flat} run {i}: {got} for {want}");
            }
        }
    }
}

#[test]
fn a_name_is_made_from_the_key_and_the_key_from_the_name() {
    for pattern in 2..=23u8 {
        for flat in [false, true] {
            let key = DashKey { pattern, flat };
            assert_eq!(DashKey::of_name(&key.name()), Some(key), "{}", key.name());
            assert_eq!(key.display_name(), key.name().replace("_20_", " "));
        }
    }
    assert_eq!(DashKey { pattern: 5, flat: false }.name(), "DiaCraft_20_dash_20_5");
    assert_eq!(DashKey { pattern: 5, flat: true }.display_name(), "DiaCraft dash 5 flat");
    for bad in [
        "DiaCraft_20_dash_20_1",
        "DiaCraft_20_dash_20_24",
        "DiaCraft_20_dash_20_05",
        "DiaCraft_20_dash_20_+5",
        "DiaCraft_20_dash_20_5_20_flat_20_flat",
        "DiaCraft_20_dash_20_",
        "DiaCraft_20_dash_20_5 ",
        "Dash_20_5",
        "",
    ] {
        assert_eq!(DashKey::of_name(bad), None, "{bad:?}");
    }
    // A name of a file may be as long as the file: a long run of digits, or of the flat suffix, is no dash and costs one pass over it.
    let long = "0".repeat(1 << 20);
    for bad in
        [format!("{DASH_PREFIX}{long}5"), format!("{DASH_PREFIX}5{}", FLAT_SUFFIX.repeat(1 << 16)), format!("{DASH_PREFIX}{}", "9".repeat(1 << 20))]
    {
        assert_eq!(DashKey::of_name(&bad), None, "a name of {} bytes", bad.len());
    }
}

#[test]
fn only_a_whole_number_of_the_table_has_a_dash() {
    for ok in [2.0, 3.0, 22.0, 23.0] {
        assert!(DashKey::of_pattern(ok, false).is_some(), "{ok}");
    }
    for bad in [0.0, 1.0, 1.5, 2.5, 23.5, 24.0, 254.0, -3.0, f64::NAN, f64::INFINITY, 1e300] {
        assert_eq!(DashKey::of_pattern(bad, false), None, "{bad}");
    }
    assert_eq!(DashKey::of_pattern(7.0, true), Some(DashKey { pattern: 7, flat: true }));
}

#[test]
fn the_element_says_the_name_the_lengths_and_no_second_kind_for_a_pattern_that_has_one() {
    let one = DashKey { pattern: 2, flat: false }.element("draw", "");
    assert_eq!(
        one,
        "<draw:stroke-dash draw:name=\"DiaCraft_20_dash_20_2\" draw:display-name=\"DiaCraft dash 2\" draw:style=\"rect\" draw:dots1=\"1\" draw:dots1-length=\"700%\" draw:distance=\"500%\"/>"
    );
    let two = DashKey { pattern: 5, flat: true }.element("d", " xmlns:d=\"urn:x\"");
    assert_eq!(
        two,
        "<d:stroke-dash xmlns:d=\"urn:x\" d:name=\"DiaCraft_20_dash_20_5_20_flat\" d:display-name=\"DiaCraft dash 5 flat\" d:style=\"rect\" d:dots1=\"1\" d:dots1-length=\"800%\" d:dots2=\"2\" d:dots2-length=\"100%\" d:distance=\"400%\"/>"
    );
    assert_eq!(DashKey { pattern: 99, flat: false }.element("draw", ""), "", "a key outside the table has no element");
}
