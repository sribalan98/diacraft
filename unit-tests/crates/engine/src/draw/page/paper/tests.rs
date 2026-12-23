use std::collections::HashSet;

use super::*;

#[test]
fn the_named_sizes_are_the_standard_ones_in_portrait() {
    let letter = size_preset("LETTER").unwrap();
    assert_eq!((letter.width, letter.height), (8.5, 11.0));
    let a4 = size_preset("a4").unwrap();
    assert!((a4.width - 8.267_716_535).abs() < 1e-8 && (a4.height - 11.692_913_386).abs() < 1e-8, "{a4:?}");
    assert!(SIZES.iter().all(|s| s.width <= s.height && s.width > 0.0), "every size is held portrait");
    let ids: HashSet<&str> = SIZES.iter().map(|s| s.id).collect();
    assert_eq!(ids.len(), SIZES.len(), "ids are unique");
    // A size that names a paper has the paper's size.
    for s in SIZES {
        if let Some(kind) = s.paper_kind {
            let p = paper(kind).unwrap_or_else(|| panic!("{}: paper {kind} is not in the table", s.id));
            assert!((p.width - s.width).abs() < 1e-9 && (p.height - s.height).abs() < 1e-9, "{}: {s:?} against {p:?}", s.id);
        }
    }
}

#[test]
fn a_named_size_that_is_a_paper_of_the_table_sets_that_paper() {
    // A named size with no paper has no size in the table either.
    for s in SIZES.iter().filter(|s| s.paper_kind.is_none()) {
        let same = PAPERS.iter().find(|p| (p.width - s.width).abs() < SIZE_TOLERANCE && (p.height - s.height).abs() < SIZE_TOLERANCE);
        assert_eq!(same, None, "{} is a paper of the table", s.id);
    }
    assert_eq!(["a2", "a6"].map(|id| size_preset(id).and_then(|s| s.paper_kind)), [Some(66), Some(70)]);
}

#[test]
fn the_papers_are_portrait_and_their_codes_are_unique() {
    assert!(PAPERS.iter().all(|p| p.width <= p.height && p.width > 0.0));
    let kinds: HashSet<u32> = PAPERS.iter().map(|p| p.kind).collect();
    assert_eq!(kinds.len(), PAPERS.len());
    assert!(paper(DEFAULT_PAPER).is_some());
    assert!(paper(32767).is_none() && paper(0).is_none(), "a user-defined paper has no size");
}

#[test]
fn a_file_page_of_a_rounded_size_is_a_named_size_in_either_orientation() {
    // The sample files' commonest page sizes: 8.268 by 11.693, 8.5 by 11.
    assert_eq!(size_named(8.268, 11.693).map(|s| s.id), Some("a4"));
    assert_eq!(size_named(11.693, 8.268).map(|s| s.id), Some("a4"));
    assert_eq!(size_named(11.0, 8.5).map(|s| s.id), Some("letter"));
    assert_eq!(size_named(10.0, 7.0), None);
}

#[test]
fn the_scales_hold_the_ratios_they_are_named_for() {
    let inches = |(v, u): (f64, Unit)| u.to_internal(v);
    let ratio = |id: &str| {
        let s = scale_preset(id).unwrap();
        inches(s.drawing) / inches(s.paper)
    };
    assert!((ratio("arch_1_4") - 48.0).abs() < 1e-9, "1/4 in = 1 ft is 48 to 1");
    assert!((ratio("arch_3_32") - 128.0).abs() < 1e-9, "3/32 in = 1 ft: the specifications' own example, 128 to 1");
    assert!((ratio("metric_1_100") - 100.0).abs() < 1e-9);
    assert!((ratio("mech_2_1") - 0.5).abs() < 1e-9);
    assert!((ratio("civil_10") - 120.0).abs() < 1e-9);
    assert!((ratio("none") - 1.0).abs() < 1e-12);
    let ids: HashSet<&str> = SCALES.iter().map(|s| s.id).collect();
    assert_eq!(ids.len(), SCALES.len());
    assert!(SCALES.iter().all(|s| s.paper.0 > 0.0 && s.drawing.0 > 0.0));
}

#[test]
fn the_metric_scales_run_in_the_census_order() {
    let ids: Vec<&str> = SCALES.iter().filter(|s| s.kind == 4).map(|s| s.id).collect();
    assert_eq!(
        ids,
        [
            "metric_1_1000",
            "metric_1_500",
            "metric_1_200",
            "metric_1_100",
            "metric_1_50",
            "metric_1_25",
            "metric_1_20",
            "metric_1_10",
            "metric_1_5",
            "metric_1_2_5",
            "metric_1_2",
            "metric_1_1",
            "metric_10_1",
            "metric_20_1",
            "metric_50_1",
        ]
    );
}

#[test]
fn the_other_scale_families_keep_the_census_order() {
    let ids = |kind: u8| -> Vec<&str> { SCALES.iter().filter(|s| s.kind == kind).map(|s| s.id).collect() };
    assert_eq!(
        ids(1),
        ["arch_3_32", "arch_1_8", "arch_3_16", "arch_1_4", "arch_3_8", "arch_1_2", "arch_3_4", "arch_1", "arch_1_1_2", "arch_3", "arch_1_1",]
    );
    assert_eq!(
        ids(2),
        ["civil_1", "civil_10", "civil_20", "civil_30", "civil_40", "civil_50", "civil_60", "civil_70", "civil_80", "civil_90", "civil_100",]
    );
    assert_eq!(
        ids(5),
        ["mech_1_32", "mech_1_16", "mech_1_8", "mech_1_4", "mech_1_2", "mech_1_1", "mech_2_1", "mech_4_1", "mech_6_1", "mech_8_1", "mech_10_1",]
    );
}

#[test]
fn an_orientation_is_the_way_round_a_rectangle_is() {
    assert_eq!(Orientation::of(11.0, 8.5), Orientation::Landscape);
    assert_eq!(Orientation::of(8.5, 11.0), Orientation::Portrait);
    assert_eq!(Orientation::of(8.5, 8.5), Orientation::Portrait);
    assert_eq!(Orientation::parse(" Landscape "), Some(Orientation::Landscape));
    assert_eq!(Orientation::parse("sideways"), None);
}
