use super::{UNIT, close, doc, has_point, nominal, part_box, part_id, paths};

/// Left, bottom, right and top in units of the 240 by 130 nominal container, y upwards.
pub(super) fn checks_headers_tabs_and_columns() {
    let (s, c) = nominal("marsh-header");
    close(part_box(doc(&s), c, "header"), (0.0, 130.0 - 23.4, 240.0, 130.0), "Marsh Header: an 18% header, full width");
    close(part_box(doc(&s), c, "body"), (0.0, 0.0, 240.0, 130.0), "Marsh Header: the body");
    let (s, c) = nominal("folio-tab");
    close(part_box(doc(&s), c, "tab"), (0.0, 104.0, 76.8, 130.0), "Folio Tab: a tab 32% wide and 20% high at the top left");
    close(part_box(doc(&s), c, "body"), (0.0, 0.0, 240.0, 104.0), "Folio Tab: the frame under the tab");
    let (s, c) = nominal("quarry-lane");
    close(part_box(doc(&s), c, "column"), (0.0, 0.0, 48.0, 130.0), "Quarry Lane: a 20% label column at the left");
    for y in [130.0 / 3.0, 260.0 / 3.0] {
        assert!(has_point(doc(&s), c, "rules", (0.0, y)) && has_point(doc(&s), c, "rules", (240.0, y)), "Quarry Lane: a lane rule at {y}");
    }
}

/// The right corners are rounded (radius 14), the left ones square.
pub(super) fn checks_corner_radii_and_parts_of_the_middle_designs() {
    let (s, c) = nominal("reed-sleeve");
    close(part_box(doc(&s), c, "strip"), (0.0, 0.0, 28.8, 130.0), "Reed Sleeve: a 12% strip along the left");
    for want in [(226.0, 130.0), (240.0, 116.0), (240.0, 14.0), (226.0, 0.0), (0.0, 0.0), (0.0, 130.0)] {
        assert!(has_point(doc(&s), c, "outline", want), "Reed Sleeve: {want:?}");
    }
    assert!(!has_point(doc(&s), c, "outline", (240.0, 130.0)), "Reed Sleeve: the top right corner is rounded away");
    let (s, c) = nominal("lacuna-rim");
    close(part_box(doc(&s), c, "outline"), (0.0, 0.0, 240.0, 130.0), "Lacuna Rim: the pill");
    for want in [(30.0, 130.0), (210.0, 130.0), (240.0, 100.0), (240.0, 30.0), (210.0, 0.0), (30.0, 0.0), (0.0, 30.0), (0.0, 100.0)] {
        assert!(has_point(doc(&s), c, "outline", want), "Lacuna Rim: radius 30 at {want:?}");
    }
    let rule = part_box(doc(&s), c, "divider");
    assert!(
        (rule.1 - 104.0).abs() < 0.01 && (rule.3 - 104.0).abs() < 0.01 && rule.0 >= 0.0 && rule.0 < 1.0,
        "Lacuna Rim: the rule 20% down: {rule:?}"
    );
    let (s, c) = nominal("sail-canopy");
    for want in [(16.0, 130.0), (224.0, 130.0), (240.0, 104.0), (0.0, 104.0)] {
        assert!(has_point(doc(&s), c, "band", want), "Sail Canopy: the trapezoid {want:?}");
    }
    close(part_box(doc(&s), c, "body"), (0.0, 0.0, 240.0, 104.0), "Sail Canopy: the frame under the band");
    let (s, c) = nominal("pier-posts");
    close(part_box(doc(&s), c, "posts"), (0.0, 0.0, 240.0, 130.0), "Pier Posts: the two posts");
    for want in [(5.0, 0.0), (5.0, 130.0), (235.0, 0.0), (235.0, 130.0)] {
        assert!(has_point(doc(&s), c, "posts", want), "Pier Posts: 5 wide: {want:?}");
    }
    close(part_box(doc(&s), c, "header"), (5.0, 104.0, 235.0, 130.0), "Pier Posts: the mist header between the posts");
    let (s, c) = nominal("dune-pocket");
    close(part_box(doc(&s), c, "tab"), (0.0, 104.0, 100.8, 130.0), "Dune Pocket: a tab 42% wide");
    for want in [(216.0, 0.0), (240.0, 24.0), (0.0, 0.0), (240.0, 104.0)] {
        assert!(has_point(doc(&s), c, "outline", want), "Dune Pocket: the clipped corner {want:?}");
    }
    let (s, c) = nominal("sounding-bay");
    close(part_box(doc(&s), c, "header"), (0.0, 97.5, 240.0, 130.0), "Sounding Bay: a header a quarter high");
    for x in [80.0, 160.0] {
        assert!(has_point(doc(&s), c, "partitions", (x, 0.0)) && has_point(doc(&s), c, "partitions", (x, 97.5)), "Sounding Bay: a partition at {x}");
    }
    let (s, c) = nominal("elm-ledger");
    let ticks = part_id(doc(&s), c, "ticks");
    assert_eq!(paths(doc(&s), ticks).len(), 3, "Elm Ledger: three ticks");
    for x in [8.0, 13.0, 21.0, 26.0, 34.0, 39.0] {
        assert!(
            has_point(doc(&s), c, "ticks", (x, 130.0 - 5.2)) && has_point(doc(&s), c, "ticks", (x, 130.0 - 20.8)),
            "Elm Ledger: a tick edge at {x}"
        );
    }
    close(part_box(doc(&s), c, "divider"), (0.0, 104.0, 240.0, 104.0), "Elm Ledger: the header underline");
    let (s, c) = nominal("harbor-hinge");
    close(part_box(doc(&s), c, "stripe"), (0.0, 0.0, 28.8, 130.0), "Harbor Hinge: a 12% hinge stripe along the left");
    let rivets = part_id(doc(&s), c, "rivets");
    let centres: Vec<(String, f64, f64)> = paths(doc(&s), rivets).into_iter().flatten().collect();
    assert_eq!(centres.len(), 2, "Harbor Hinge: two rivets");
    for want in [(14.4, 114.4), (14.4, 15.6)] {
        assert!(
            centres.iter().any(|(k, x, y)| k == "Ellipse" && (x / UNIT - want.0).abs() < 0.01 && (y / UNIT - want.1).abs() < 0.01),
            "{want:?}: {centres:?}"
        );
    }
    let (s, c) = nominal("tern-nest");
    close(part_box(doc(&s), c, "inner"), (5.0, 5.0, 235.0, 125.0), "Tern Nest: the inner rectangle 5 inside");
    for want in [(10.0, 130.0), (240.0, 120.0), (230.0, 0.0), (0.0, 10.0)] {
        assert!(has_point(doc(&s), c, "outer", want), "Tern Nest: radius 10: {want:?}");
    }
    close(part_box(doc(&s), c, "divider"), (5.0, 104.0, 235.0, 104.0), "Tern Nest: the header divider");
}

/// The top right corner is the radius 36 arc, the others 17.
pub(super) fn checks_coil_frame_silt_terrace_and_polder_rail() {
    let (s, c) = nominal("coil-frame");
    for want in [(204.0, 130.0), (240.0, 94.0), (17.0, 130.0), (240.0, 17.0), (223.0, 0.0)] {
        assert!(has_point(doc(&s), c, "outline", want), "Coil Frame: {want:?}");
    }
    close(part_box(doc(&s), c, "arc"), (204.0, 94.0, 234.0, 124.0), "Coil Frame: the inner arc, radius 30, concentric with the corner");
    let (s, c) = nominal("silt-terrace");
    for want in [(0.0, 104.0), (120.0, 104.0), (120.0, 130.0), (240.0, 130.0), (240.0, 0.0), (0.0, 0.0)] {
        assert!(has_point(doc(&s), c, "outline", want), "Silt Terrace: the stepped edge {want:?}");
    }
    close(part_box(doc(&s), c, "bay"), (120.0, 104.0, 240.0, 130.0), "Silt Terrace: the right header bay");
    let (s, c) = nominal("polder-rail");
    close(part_box(doc(&s), c, "mist"), (0.0, 9.0, 240.0, 121.0), "Polder Rail: the mist between the rails");
    close(part_box(doc(&s), c, "rails"), (0.0, 9.0, 240.0, 121.0), "Polder Rail: the rails");
    close(part_box(doc(&s), c, "endcaps"), (0.0, 0.0, 240.0, 130.0), "Polder Rail: the endcaps");
}
