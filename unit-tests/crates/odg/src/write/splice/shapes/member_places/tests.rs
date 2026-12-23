use super::*;

/// A flat drawing of two groups on a page, each a rectangle and a member whose pin is a formula and has a record.
const TWO_GROUPS: &str = concat!(
    r#"<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
    r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" "#,
    r#"xmlns:dcx="urn:app.diacraft:extension" office:mimetype="application/vnd.oasis.opendocument.graphics" office:version="1.3"><office:automatic-styles>"#,
    r#"<style:style style:name="one" style:family="graphic"><style:graphic-properties dcx:version="1" dcx:id="7" "#,
    r#"dcx:cells="&lt;Sheet>&lt;Cell N=&quot;PinX&quot; F=&quot;Width*2&quot; V=&quot;2&quot; U=&quot;IN&quot;/>&lt;/Sheet>" dcx:member-positions="1 2 - - - - -"/></style:style>"#,
    r#"<style:style style:name="two" style:family="graphic"><style:graphic-properties dcx:member-positions="1 2 - - - - -" dcx:version="1" dcx:id="8" "#,
    r#"dcx:cells="&lt;Sheet>&lt;Cell N=&quot;PinX&quot; F=&quot;Width*2&quot; V=&quot;2&quot; U=&quot;IN&quot;/>&lt;/Sheet>"/></style:style>"#,
    r#"</office:automatic-styles><office:body><office:drawing><draw:page draw:name="Page1"><draw:g><draw:rect svg:x="1in" svg:y="1in" svg:width="1in" svg:height="1in"/>"#,
    r#"<draw:rect draw:style-name="one" svg:x="2.5in" svg:y="1in" svg:width="1in" svg:height="1in"/></draw:g><draw:g><draw:rect svg:x="1in" svg:y="4in" svg:width="1in" svg:height="1in"/>"#,
    r#"<draw:rect draw:style-name="two" svg:x="2.5in" svg:y="4in" svg:width="1in" svg:height="1in"/></draw:g></draw:page></office:drawing></office:body></office:document>"#
);

/// A refusal over a cap the memory left lowered says that the read does not fit that memory, and nothing of the file; the same refusal under the caller's own caps is the read's.
#[test]
fn a_refusal_over_a_cap_the_memory_lowered_is_no_fault_of_the_file() {
    let limits = Limits::default();
    let lowered = Limits { max_read_xml_nodes: 10, max_items: 10, ..Limits::default() };
    let nodes = OdgError::Xml { part: "content.xml".to_owned(), error: XmlError::TooManyNodes { limit: 10 } };
    assert!(refusal(nodes.clone(), &lowered, &limits).is_none(), "{nodes:?}");
    assert!(matches!(refusal(nodes.clone(), &limits, &limits), Some(WriteError::Original(_))), "{nodes:?}");
    assert!(refusal(OdgError::Limit { kind: LimitKind::Items, max: 10 }, &lowered, &limits).is_none());
    // The media budget is never lowered: memory that does not hold the pictures refuses the read before it starts.
    let pictures = OdgError::TooComplex { what: "bytes of pictures", max: 10 };
    assert!(matches!(refusal(pictures.clone(), &lowered, &limits), Some(WriteError::Original(_))), "{pictures:?}");
}

/// **A file of more items than any read takes is past what a save may take**: the save is then written again with fewer outlines, and is not refused.
#[test]
fn a_refusal_over_the_readers_own_items_is_a_limit_of_the_save() {
    let limits = Limits::default();
    let own = refusal(OdgError::Limit { kind: LimitKind::Items, max: limits.max_items as u64 }, &limits, &limits).unwrap();
    assert!(matches!(own, WriteError::Limit { what, max } if what == LimitKind::Items.what() && max == limits.max_items as u64), "{own:?}");
    assert!(budget::past_what_a_save_may_take(&own));
}

/// The stamping of [`TWO_GROUPS`] after a change of its first group, as `work` lets it.
fn stamp_the_first_of_two(limits: &Limits, work: WriteWork) -> Result<Stamped, WriteError> {
    let (doc, read) = crate::read(TWO_GROUPS.as_bytes(), &Limits::default()).unwrap();
    let mut work = WriteWork { member_positions: true, ..work };
    work.member_group_edits.insert((0, doc.pages.get(0).unwrap().shapes.get(0).unwrap().id));
    stamp(TWO_GROUPS.as_bytes(), true, &doc, &read.index, &[], limits, &mut work)
}

/// **Where the memory left does not hold the read, the member of the changed group has no record, not even the old one, and the member of the other group keeps its own.** The memory is given back.
#[test]
fn members_that_are_not_measured_lose_their_record_and_every_other_keeps_it() {
    for memory_room in [0, 1_000, 60_000] {
        let stamped = stamp_the_first_of_two(&Limits::default(), WriteWork { memory_room, ..WriteWork::default() }).unwrap();
        assert!(stamped.left_out, "{memory_room}");
        let expected = TWO_GROUPS.replacen(r#" dcx:member-positions="1 2 - - - - -""#, "", 1);
        assert_eq!(String::from_utf8(stamped.bytes.unwrap()).unwrap(), expected, "{memory_room}");
    }
    let measured = stamp_the_first_of_two(&Limits::default(), WriteWork::default()).unwrap();
    assert!(!measured.left_out);
}

/// A second pass that has not the memory for the read is refused, for the first file is kept, which has the records. So is a file that may be more than a read takes, which nothing would have found.
#[test]
fn a_second_pass_and_a_file_that_may_not_read_again_are_refused_where_the_read_does_not_fit() {
    let none = || WriteWork { memory_room: 0, ..WriteWork::default() };
    let formats = [((0, 7), crate::ext::fingerprint::Fp::parse("0123456789abcdef").unwrap())].into_iter().collect();
    let refused = stamp_the_first_of_two(&Limits::default(), WriteWork { formats, ..none() });
    assert!(matches!(refused, Err(WriteError::Limit { max, .. }) if max == Limits::default().max_write_memory), "{refused:?}");
    let (_, read) = crate::read(TWO_GROUPS.as_bytes(), &Limits::default()).unwrap();
    let items = usize::try_from(read.index.read_cost().items).unwrap();
    let few = |max_items: usize| Limits { max_items, ..Limits::default() };
    assert!(matches!(stamp_the_first_of_two(&few(items), none()), Err(WriteError::Limit { .. })), "no margin");
    assert!(stamp_the_first_of_two(&few(items + items / 32), none()).unwrap().left_out);
}

/// The member position pass sees the newly emitted markup before the file is committed. An unedited marker requires no splice.
#[test]
fn a_refused_first_member_position_edit_is_reported_and_can_be_retried() {
    let original = concat!(
        r#"<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
        r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" "#,
        r#"xmlns:dcx="urn:app.diacraft:extension" xmlns:q="urn:example:kept" office:mimetype="application/vnd.oasis.opendocument.graphics" office:version="1.3">"#,
        r#"<office:automatic-styles><style:style style:name="pos" style:family="graphic"><style:graphic-properties q:keep="untouched" dcx:version="1" dcx:id="7" "#,
        r#"dcx:cells="&lt;Sheet>&lt;Cell N=&quot;PinX&quot; F=&quot;Width*2&quot; V=&quot;2&quot; U=&quot;IN&quot;/>&lt;/Sheet>" dcx:member-positions="1 2 - - - - -"/></style:style></office:automatic-styles>"#,
        r#"<office:body><office:drawing><draw:page draw:name="Page1"><draw:g><draw:rect svg:x="1in" svg:y="1in" svg:width="1in" svg:height="1in"/>"#,
        r#"<draw:rect draw:style-name="pos" svg:x="2.5in" svg:y="1in" svg:width="1in" svg:height="1in"/></draw:g></draw:page></office:drawing></office:body></office:document>"#
    );
    let limits = Limits::default();
    let (doc, read) = crate::read(original.as_bytes(), &limits).unwrap();
    let group = doc.pages.get(0).unwrap().shapes.get(0).unwrap();
    let measure = |xml: &str| {
        let mut work = WriteWork { member_positions: true, ..WriteWork::default() };
        work.member_group_edits.insert((0, group.id));
        stamp(xml.as_bytes(), true, &doc, &read.index, &[], &limits, &mut work).map(|stamped| stamped.bytes)
    };

    // Moving only the group's left edge changes the other member's relative X from 2 to 1.5 inches.
    let changed = original.replace(r#"svg:x="1in""#, r#"svg:x="1.5in""#);
    crate::fault::arm_refuse_next_edit(true);
    assert!(measure(original).unwrap().is_none());
    assert!(crate::fault::edit_refused(), "the unchanged drawing requested no edit");
    let refused = measure(&changed);
    assert!(!crate::fault::refuse_next_edit(), "the changed drawing attempted the edit");
    assert!(matches!(refused, Err(WriteError::Limit { what: "memory for the edits to a part", max: 0 })), "{refused:?}");

    let expected = changed.replace("1 2 - - - - -", "1 1.5e0 - - - - -");
    assert_eq!(measure(&changed).unwrap().unwrap(), expected.as_bytes());
    assert!(measure(&expected).unwrap().is_none());
}
