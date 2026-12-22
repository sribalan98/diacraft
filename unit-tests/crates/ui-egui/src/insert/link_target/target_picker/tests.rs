use super::*;

#[test]
fn a_zoom_is_the_word_zoom_and_a_whole_number_from_10_to_400() {
    for (extra, percent) in [("zoom=10", 10), ("zoom=150", 150), ("zoom=400", 400), ("zoom=050", 50)] {
        assert_eq!(zoom_of(extra), Some(percent), "{extra}");
    }
    for extra in
        ["", "zoom=", "zoom=9", "zoom=401", "zoom=0", "zoom=+150", "zoom=-150", "zoom=1.5", "zoom=150 ", "Zoom=150", "x=41&y=7", "zoom=99999999999"]
    {
        assert_eq!(zoom_of(extra), None, "{extra}");
    }
}

#[test]
fn a_sub_address_is_split_as_the_engine_reads_it() {
    let pages: Vec<String> = ["Page-1", "Page-2", "A/B"].map(str::to_owned).to_vec();
    assert_eq!(split_target("Page-2", &pages), Some((1, "")));
    assert_eq!(split_target("  Page-2/Rectangle ", &pages), Some((1, "Rectangle")));
    assert_eq!(split_target("Page-1/Sheet.7", &pages), Some((0, "Sheet.7")));
    // A page's name that holds a slash is the page, alone or before a shape.
    assert_eq!(split_target("A/B", &pages), Some((2, "")));
    assert_eq!(split_target("A/B/Box/2", &pages), Some((2, "Box/2")));
    for nothing in ["", "Page-3", "Page-3/Rectangle", "/Page-1"] {
        assert_eq!(split_target(nothing, &pages), None, "{nothing}");
    }
}
