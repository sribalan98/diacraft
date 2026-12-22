use crate::write::*;

#[test]
fn the_tags_written_on_are_checked_in_the_order_of_their_part_page_and_element() {
    let tag = |kind, page, ordinal| EditedTag { kind, page, ordinal, ns: Ns::Svg, local: "x" };
    let mut tags = [
        tag(PartKind::Styles, 0, 1),
        tag(PartKind::Content, 1, 2),
        tag(PartKind::Content, 0, 3),
        tag(PartKind::Content, 1, 1),
        tag(PartKind::Styles, 0, 1),
    ];
    tags.sort_unstable_by_key(EditedTag::key);
    let order: Vec<(bool, usize, u32)> = tags.iter().map(|t| (t.kind == PartKind::Styles, t.page, t.ordinal)).collect();
    assert_eq!(
        order,
        [(false, 0, 3), (false, 1, 1), (false, 1, 2), (true, 0, 1), (true, 0, 1)],
        "content.xml's first, then by page, then by element"
    );
    // The check splits them where `content.xml`'s end, which is where the sort put it.
    assert_eq!(tags.partition_point(|t| t.kind == PartKind::Content), 3);
}
