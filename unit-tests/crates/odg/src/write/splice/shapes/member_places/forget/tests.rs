use super::*;

const RECORD: &str = r#" dcx:member-positions="1 2 - - - - -""#;

/// A flat drawing with a group on its page and one on its master page, each of a rectangle and a member with a record.
fn page_and_master() -> String {
    let style = |name: &str, id: u32| {
        format!(
            r#"<style:style style:name="{name}" style:family="graphic"><style:graphic-properties dcx:version="1" dcx:id="{id}"{RECORD}/></style:style>"#
        )
    };
    let group = |style: &str| {
        format!(
            r#"<draw:g><draw:rect svg:x="1in" svg:y="1in" svg:width="1in" svg:height="1in"/><draw:rect draw:style-name="{style}" svg:x="2.5in" svg:y="1in" svg:width="1in" svg:height="1in"/></draw:g>"#
        )
    };
    format!(
        concat!(
            r#"<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
            r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" "#,
            r#"xmlns:dcx="urn:app.diacraft:extension" office:mimetype="application/vnd.oasis.opendocument.graphics" office:version="1.3">"#,
            r#"<office:automatic-styles>{}{}</office:automatic-styles><office:master-styles><style:master-page style:name="M">{}</style:master-page></office:master-styles>"#,
            r#"<office:body><office:drawing><draw:page draw:name="Page1" draw:master-page-name="M">{}</draw:page></office:drawing></office:body></office:document>"#
        ),
        style("mine", 7),
        style("masters", 8),
        group("masters"),
        group("mine")
    )
}

fn without(xml: &str, selected: &[(PageSource, u32)]) -> Option<String> {
    let selected: Members = selected.iter().copied().collect();
    let made = forget(xml.as_bytes(), None, &selected, &Limits::default(), &mut WriteWork::default()).unwrap();
    made.map(|bytes| String::from_utf8(bytes).unwrap())
}

/// The record of `style`'s member gone, and every other byte as it was.
fn cut(xml: &str, style: &str) -> String {
    let (before, after) = xml.split_at(xml.find(&format!(r#"style:name="{style}""#)).unwrap());
    before.to_owned() + &after.replacen(RECORD, "", 1)
}

#[test]
fn a_group_and_a_member_alone_name_the_record_that_goes_on_a_page_and_on_a_master_page() {
    let xml = page_and_master();
    // The group is the first element of its page, its rectangle the second and the member the third.
    for (source, style) in [(PageSource::Page(0), "mine"), (PageSource::MasterPage(0), "masters")] {
        for ordinal in [1, 3] {
            assert_eq!(without(&xml, &[(source, ordinal)]).as_deref(), Some(cut(&xml, style).as_str()), "{style} by {ordinal}");
        }
        assert_eq!(without(&xml, &[(source, 2)]), None, "{style}: the rectangle has no style and no record");
    }
    let both = without(&xml, &[(PageSource::Page(0), 1), (PageSource::MasterPage(0), 1)]);
    assert_eq!(both, Some(xml.replace(RECORD, "")));
}

#[test]
fn a_file_with_no_record_is_left_as_it_is() {
    let xml = page_and_master().replace(RECORD, "");
    assert_eq!(without(&xml, &[(PageSource::Page(0), 1), (PageSource::MasterPage(0), 1)]), None);
}
