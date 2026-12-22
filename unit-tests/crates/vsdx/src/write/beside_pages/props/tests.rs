use super::*;

fn el(name: &str, attrs: &[(&str, &str)], children: Vec<RawNode>) -> RawElement {
    RawElement { name: Arc::from(name), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children }
}

fn node(name: &str, attrs: &[(&str, &str)], children: Vec<RawNode>) -> RawNode {
    RawNode::Element(el(name, attrs, children))
}

fn titles(prefix: &str, names: &[&str]) -> RawElement {
    let items = names.iter().map(|n| node(&format!("{prefix}:lpstr"), &[], vec![RawNode::Text(Arc::from(*n))])).collect();
    el("TitlesOfParts", &[], vec![node(&format!("{prefix}:vector"), &[("size", &names.len().to_string()), ("baseType", "lpstr")], items)])
}

fn texts(titles: &RawElement) -> Vec<String> {
    let Some(RawNode::Element(vector)) = titles.children.first() else { return Vec::new() };
    vector.children.iter().filter_map(|n| element_of(n, "lpstr")).map(|e| e.text()).collect()
}

fn size(titles: &RawElement) -> Option<String> {
    let Some(RawNode::Element(vector)) = titles.children.first() else { return None };
    vector.attrs.get("size").map(str::to_owned)
}

fn strings(names: &[&str]) -> Vec<String> {
    names.iter().map(|n| (*n).to_owned()).collect()
}

#[test]
fn the_titles_of_a_range_are_replaced_and_the_size_follows() {
    let mut t = titles("vt", &["A", "B", "Box"]);
    assert!(rewrite_titles(&mut t, (0, 2), &strings(&["X", "Y", "Z"])).is_some());
    assert_eq!(texts(&t), ["X", "Y", "Z", "Box"]);
    assert_eq!(size(&t).as_deref(), Some("4"));
    // A range that ends where the titles do is a range that is there (the last title).
    let mut t = titles("vt", &["A", "Box"]);
    assert!(rewrite_titles(&mut t, (1, 2), &strings(&["M"])).is_some());
    assert_eq!(texts(&t), ["A", "M"]);
    // The new titles are written with the prefix the old ones had.
    let mut t = titles("q", &["A"]);
    assert!(rewrite_titles(&mut t, (0, 1), &strings(&["B"])).is_some());
    let Some(RawNode::Element(vector)) = t.children.first() else { panic!() };
    assert!(matches!(vector.children.first(), Some(RawNode::Element(e)) if &*e.name == "q:lpstr"));
}

#[test]
fn a_range_that_is_empty_or_past_the_titles_leaves_them_as_they_were() {
    for (range, why) in [((1, 1), "empty"), ((2, 1), "backwards"), ((0, 3), "past the end"), ((3, 4), "all past the end")] {
        let mut t = titles("vt", &["A", "B"]);
        assert!(rewrite_titles(&mut t, range, &strings(&["X"])).is_none(), "{why}");
        assert_eq!(texts(&t), ["A", "B"], "{why}");
        assert_eq!(size(&t).as_deref(), Some("2"), "{why}");
    }
    // No vector at all.
    let mut none = el("TitlesOfParts", &[], vec![]);
    assert!(rewrite_titles(&mut none, (0, 1), &strings(&["X"])).is_none());
    // The size is made when the vector had none.
    let mut t = titles("vt", &["A"]);
    if let Some(RawNode::Element(vector)) = t.children.first_mut() {
        vector.attrs = RawAttrs::new();
    }
    assert!(rewrite_titles(&mut t, (0, 1), &strings(&["X", "Y"])).is_some());
    assert_eq!(size(&t).as_deref(), Some("2"));
}

fn heading(counts: &[(&str, &str)]) -> RawElement {
    let mut items = Vec::new();
    for (label, count) in counts {
        items.push(node("vt:variant", &[], vec![node("vt:lpstr", &[], vec![RawNode::Text(Arc::from(*label))])]));
        let kind = if count.starts_with('~') { "vt:int" } else { "vt:i4" };
        items.push(node("vt:variant", &[], vec![node(kind, &[], vec![RawNode::Text(Arc::from(count.trim_start_matches('~')))])]));
    }
    el("HeadingPairs", &[], vec![node("vt:vector", &[("size", &items.len().to_string()), ("baseType", "variant")], items)])
}

fn counted(heading: &RawElement) -> Vec<String> {
    let Some(RawNode::Element(vector)) = heading.children.first() else { return Vec::new() };
    vector
        .children
        .iter()
        .filter_map(|n| element_of(n, "variant"))
        .filter_map(|v| v.children.iter().find_map(|c| element_of(c, "i4").or_else(|| element_of(c, "int"))))
        .map(|e| e.text())
        .collect()
}

#[test]
fn the_count_of_the_numbered_group_is_made_the_count_and_a_group_that_is_not_there_changes_nothing() {
    let mut h = heading(&[("Pages", "2"), ("Masters", "~3")]);
    assert!(rewrite_count(&mut h, 0, 5).is_some());
    assert_eq!(counted(&h), ["5", "3"]);
    // The second group is numbered one, and its count is an `int`.
    assert!(rewrite_count(&mut h, 1, 7).is_some());
    assert_eq!(counted(&h), ["5", "7"]);
    // A group that is not there.
    assert!(rewrite_count(&mut h, 2, 9).is_none());
    assert_eq!(counted(&h), ["5", "7"]);
    // No vector.
    assert!(rewrite_count(&mut el("HeadingPairs", &[], vec![]), 0, 1).is_none());
}

#[test]
fn a_variant_that_holds_no_count_is_not_a_group() {
    // The labels are variants of a string and the counts variants of a number: only the numbered ones are the groups.
    let mut h = heading(&[("Pages", "2"), ("Masters", "3")]);
    assert!(rewrite_count(&mut h, 1, 4).is_some(), "the second group, whatever labels come between");
    assert_eq!(counted(&h), ["2", "4"]);
}

fn rest(heading: RawElement, titles: RawElement) -> Kept {
    let mut kept = Kept::default();
    kept.kept.push(0, RawNode::Element(heading));
    kept.kept.push(0, RawNode::Element(titles));
    kept
}

fn changed_titles(titles: Titles) -> Option<Vec<String>> {
    match titles {
        Titles::Changed(kept) => kept.kept.iter().find_map(|p| element_of(&p.node, "TitlesOfParts").map(texts)),
        _ => None,
    }
}

#[test]
fn lists_that_do_not_agree_with_themselves_are_left_and_lists_that_agree_are_read() {
    let pages = strings(&["A"]);
    let masters = strings(&["Box"]);
    // The counts say three titles and there are two.
    let kept = rest(heading(&[("Pages", "2"), ("Masters", "1")]), titles("vt", &["A", "Box"]));
    assert!(matches!(update_page_names(&kept, &strings(&["B"]), &masters), Titles::Left));
    // No `TitlesOfParts`, no `HeadingPairs`.
    let mut only_titles = Kept::default();
    only_titles.kept.push(0, RawNode::Element(titles("vt", &["A"])));
    assert!(matches!(update_page_names(&only_titles, &pages, &masters), Titles::Left));
    let mut only_heading = Kept::default();
    only_heading.kept.push(0, RawNode::Element(heading(&[("Pages", "1")])));
    assert!(matches!(update_page_names(&only_heading, &pages, &masters), Titles::Left));
    // A heading with no vector; titles with no vector.
    let kept = rest(el("HeadingPairs", &[], vec![]), titles("vt", &["A"]));
    assert!(matches!(update_page_names(&kept, &pages, &[]), Titles::Left));
    let kept = rest(heading(&[("Pages", "1")]), el("TitlesOfParts", &[], vec![]));
    assert!(matches!(update_page_names(&kept, &pages, &[]), Titles::Left));
    // The lists agree, and the pages are the model's: nothing changes; they are not: the pages' group follows.
    let kept = rest(heading(&[("Pages", "1"), ("Masters", "1")]), titles("vt", &["A", "Box"]));
    assert!(matches!(update_page_names(&kept, &pages, &masters), Titles::Same));
    assert_eq!(changed_titles(update_page_names(&kept, &strings(&["B", "C"]), &masters)), Some(strings(&["B", "C", "Box"])));
    // Three groups cannot be told: they are left.
    let kept = rest(heading(&[("A", "1"), ("B", "1"), ("C", "1")]), titles("vt", &["A", "Box", "Z"]));
    assert!(matches!(update_page_names(&kept, &strings(&["B"]), &masters), Titles::Left));
    // One group of the pages, in a model with no masters.
    let kept = rest(heading(&[("Pages", "1")]), titles("vt", &["A"]));
    assert_eq!(changed_titles(update_page_names(&kept, &strings(&["B"]), &[])), Some(strings(&["B"])));
    assert!(
        matches!(update_page_names(&kept, &strings(&["B"]), &masters), Titles::Left),
        "a model with masters does not say the one group is the pages'"
    );
}

/// The text of a time, chrono to jiff, at the ends of the calendar, pinned before the change (what chrono wrote) and unchanged by it. A year before 1 is a minus
/// sign and four digits (`-0001`), the way W3CDTF and XML Schema write one.
#[test]
fn a_time_is_w3cdtf_text_at_the_ends_of_the_calendar_as_it_was() {
    for (seconds, want) in [
        (0, "1970-01-01T00:00:00Z"),
        (1_700_000_000, "2023-11-14T22:13:20Z"),
        (-1, "1969-12-31T23:59:59Z"),
        (253_402_207_200, "9999-12-30T22:00:00Z"),
        (253_402_207_201, "9999-12-30T22:00:01Z"),
        (253_402_300_799, "9999-12-31T23:59:59Z"),
        (-62_167_219_200, "0000-01-01T00:00:00Z"),
        (-62_167_219_201, "-0001-12-31T23:59:59Z"),
        (-62_135_596_800, "0001-01-01T00:00:00Z"),
        (-377_705_116_800, "-9999-01-01T00:00:00Z"),
        (951_782_400, "2000-02-29T00:00:00Z"),
    ] {
        assert_eq!(format_time(seconds).as_deref(), Some(want), "{seconds}");
    }
}

/// A time past the years a W3CDTF text can hold has no text and no panic. chrono wrote `+10000-01-01T00:00:00Z` for the first of them, which is no W3CDTF; jiff holds -9999 to
/// 9999, and the writer leaves the property out.
#[test]
fn a_time_past_the_years_the_text_can_hold_has_none() {
    for seconds in [253_402_300_800, -377_705_116_801, 265_990_566_232, -8_334_601_228_800, i64::MAX, i64::MIN] {
        assert_eq!(format_time(seconds), None, "{seconds}");
    }
}

/// A model's property keeps its number unless one before it holds it, and is then given one above the largest before it; none is given past the largest `xsd:int`.
#[test]
fn a_taken_number_is_given_one_above_the_largest_before_it() {
    assert_eq!(numbers(&[2, 3], &[Some(2)]), Some(vec![Some(4)]));
    assert_eq!(numbers(&[2, 3], &[Some(7), Some(7), None]), Some(vec![Some(7), Some(8), None]));
    assert_eq!(numbers(&[], &[Some(5), Some(2)]), Some(vec![Some(5), Some(2)]));
    let top = i32::MAX.unsigned_abs();
    assert_eq!(numbers(&[top - 1], &[Some(top - 1)]), Some(vec![Some(top)]));
    assert_eq!(numbers(&[top], &[Some(top)]), None, "no number is left past the largest xsd:int");
}

#[test]
fn a_count_that_does_not_fit_a_number_is_no_count() {
    // Counts that add up past what a count holds are not a sum.
    let huge = usize::MAX.to_string();
    let kept = rest(heading(&[("Pages", &huge), ("Masters", "2")]), titles("vt", &["A"]));
    assert!(matches!(update_page_names(&kept, &strings(&["A"]), &[]), Titles::Left));
}
