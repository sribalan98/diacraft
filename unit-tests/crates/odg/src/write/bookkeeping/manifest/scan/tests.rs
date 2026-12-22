use super::super::*;
use crate::write::bookkeeping::manifest::tests::*;

#[test]
fn the_scan_counts_each_tag_and_finds_where_the_root_ends() {
    let text = plain();
    let mut work = WriteWork::default();
    let m = scanned(text.as_bytes(), &mut work);
    assert_eq!(work.elements_walked, 5, "the root and four rows... counted as tags: root open, three rows, root close");
    assert_eq!(m.rows.iter().map(|r| r.path.as_str()).collect::<Vec<_>>(), ["/", "content.xml", "styles.xml"]);
    assert_eq!(m.root_close, text.find("</manifest:manifest>").unwrap_or(0));
    for row in &m.rows {
        assert!(
            text.get(row.lead..row.end).is_some_and(|unit| unit.starts_with("\n <manifest:file-entry") && unit.ends_with("/>")),
            "{:?}",
            text.get(row.lead..row.end)
        );
    }
}

#[test]
fn a_row_with_children_is_one_unit_and_what_is_nested_is_no_row() {
    // The empty elements inside a row (an encrypted entry's `manifest:algorithm`) do not end it: the row ends at its own end tag.
    let text = format!(
        "<manifest:manifest xmlns:manifest=\"{URI}\">\n <manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"m\"/>\n <manifest:file-entry manifest:full-path=\"enc.xml\" manifest:media-type=\"text/xml\">\n  <manifest:encryption-data manifest:checksum-type=\"x\"><manifest:algorithm manifest:algorithm-name=\"a\"/><manifest:file-entry manifest:full-path=\"inner\" manifest:media-type=\"t\"/></manifest:encryption-data>\n </manifest:file-entry>\n</manifest:manifest>"
    );
    let mut work = WriteWork::default();
    let m = scanned(text.as_bytes(), &mut work);
    assert_eq!(m.rows.iter().map(|r| r.path.as_str()).collect::<Vec<_>>(), ["/", "enc.xml"], "a file-entry inside a row is no row");
    let gone = edited(text.as_bytes(), &["enc.xml"], &[]);
    assert_eq!(
        gone,
        format!(
            "<manifest:manifest xmlns:manifest=\"{URI}\">\n <manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"m\"/>\n</manifest:manifest>"
        )
    );
    // A row added to it follows the whole of the last row, its children and its end tag.
    let more = edited(text.as_bytes(), &[], &[("x", "t")]);
    assert!(
        more.contains("</manifest:file-entry>\n <manifest:file-entry manifest:full-path=\"x\"") && more.ends_with("</manifest:manifest>"),
        "{more}"
    );
}

#[test]
fn what_is_not_a_row_of_the_manifest_s_namespace_is_left_where_it_is() {
    let text = format!(
        "<manifest:manifest xmlns:manifest=\"{URI}\" xmlns:o=\"urn:other\">\n <manifest:other manifest:full-path=\"x\" manifest:media-type=\"t\"/>\n <o:file-entry o:full-path=\"y\" o:media-type=\"t\"/>\n <o:file-entry manifest:full-path=\"z\" manifest:media-type=\"t\"/>\n <manifest:file-entry manifest:media-type=\"t\"/>\n <manifest:file-entry manifest:full-path=\"w\"/>\n</manifest:manifest>"
    );
    let mut work = WriteWork::default();
    let m = scanned(text.as_bytes(), &mut work);
    assert_eq!(
        m.rows.iter().map(|r| r.path.as_str()).collect::<Vec<_>>(),
        ["w"],
        "only a file-entry of the manifest's namespace with a path is a row"
    );
    assert!(m.style.is_none(), "a row with no media type gives no style: {}", m.style.is_some());
}
