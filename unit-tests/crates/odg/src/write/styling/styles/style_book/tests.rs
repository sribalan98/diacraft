use super::*;

#[test]
fn the_references_scan_charges_the_bytes_of_each_start_tag_it_reads_and_none_for_an_end_tag() {
    // `<r>` is 3 bytes, `<a x="1"/>` 10, `<b y="gr1">` 11; `</b>` and `</r>` are not charged.
    let mut work = WriteWork::default();
    let (refs, _, _) = count_refs(br#"<r><a x="1"/><b y="gr1"></b></r>"#, &[], &HashSet::new(), &Limits::default(), &mut work).unwrap();
    assert!(refs.is_empty());
    assert_eq!(work.attribute_bytes, 3 + 10 + 11);
}
