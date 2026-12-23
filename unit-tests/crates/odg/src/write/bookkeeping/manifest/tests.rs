use super::*;
use crate::write::bookkeeping::manifest::scan::MANIFEST_URI;

pub(super) const URI: &str = MANIFEST_URI;

pub(super) fn scanned<'a>(bytes: &'a [u8], work: &mut WriteWork) -> Manifest<'a> {
    match Manifest::scan(bytes, &Limits::default(), work) {
        Ok(m) => m,
        Err(e) => panic!("the manifest did not scan: {e}"),
    }
}

pub(super) fn edited(bytes: &[u8], remove: &[&str], add: &[(&str, &str)]) -> String {
    let mut work = WriteWork::default();
    let remove: HashSet<String> = remove.iter().map(|s| (*s).to_owned()).collect();
    let add: Vec<(String, String)> = add.iter().map(|(p, m)| ((*p).to_owned(), (*m).to_owned())).collect();
    match scanned(bytes, &mut work).edit(&remove, &add, &Limits::default(), &mut work) {
        Ok(out) => String::from_utf8_lossy(&out).into_owned(),
        Err(e) => panic!("the manifest did not edit: {e}"),
    }
}

pub(super) fn plain() -> String {
    format!(
        "<?xml version=\"1.0\"?>\n<manifest:manifest xmlns:manifest=\"{URI}\" manifest:version=\"1.3\">\n <manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"m\"/>\n <manifest:file-entry manifest:full-path=\"content.xml\" manifest:media-type=\"text/xml\"/>\n <manifest:file-entry manifest:full-path=\"styles.xml\" manifest:media-type=\"text/xml\"/>\n</manifest:manifest>\n"
    )
}

#[test]
fn a_row_taken_out_goes_with_the_white_space_before_it_and_a_row_added_follows_the_last() {
    let text = plain();
    let content = " <manifest:file-entry manifest:full-path=\"content.xml\" manifest:media-type=\"text/xml\"/>";
    assert_eq!(edited(text.as_bytes(), &["content.xml"], &[]), text.replace(&format!("\n{content}"), ""));
    assert_eq!(edited(text.as_bytes(), &["content.xml", "styles.xml", "/"], &[]).matches("file-entry").count(), 0);
    assert_eq!(edited(text.as_bytes(), &["nothing"], &[]), text, "no row of that path: nothing changes");
    let last = "<manifest:file-entry manifest:full-path=\"styles.xml\" manifest:media-type=\"text/xml\"/>";
    let new = "\n <manifest:file-entry manifest:full-path=\"a&amp;b.png\" manifest:media-type=\"image/png\"/>";
    assert_eq!(edited(text.as_bytes(), &[], &[("a&b.png", "image/png")]), text.replace(last, &format!("{last}{new}")));
    // Both at once: the rows go and the new one follows the last row that was there.
    let both = edited(text.as_bytes(), &["styles.xml"], &[("a&b.png", "image/png")]);
    assert!(both.contains("a&amp;b.png") && !both.contains("styles.xml"), "{both}");
}

#[test]
fn rows_are_found_by_namespace_and_a_new_row_is_written_as_the_last_one_is() {
    // Another prefix for the manifest's namespace.
    let text = format!("<m:manifest xmlns:m=\"{URI}\">\n\t<m:file-entry m:full-path=\"a\" m:media-type=\"t\"/>\n</m:manifest>");
    assert_eq!(
        edited(text.as_bytes(), &[], &[("b", "u")]),
        format!(
            "<m:manifest xmlns:m=\"{URI}\">\n\t<m:file-entry m:full-path=\"a\" m:media-type=\"t\"/>\n\t<m:file-entry m:full-path=\"b\" m:media-type=\"u\"/>\n</m:manifest>"
        )
    );
    // The elements in the default namespace, the attributes under a prefix.
    let text = format!("<manifest xmlns=\"{URI}\" xmlns:p=\"{URI}\"><file-entry p:full-path=\"a\" p:media-type=\"t\"/></manifest>");
    assert_eq!(
        edited(text.as_bytes(), &[], &[("b", "u")]),
        format!(
            "<manifest xmlns=\"{URI}\" xmlns:p=\"{URI}\"><file-entry p:full-path=\"a\" p:media-type=\"t\"/><file-entry p:full-path=\"b\" p:media-type=\"u\"/></manifest>"
        )
    );
    // No row to take the style from: the conventional names, and the new row goes before the root's end tag.
    let text = format!("<manifest:manifest xmlns:manifest=\"{URI}\"></manifest:manifest>");
    assert_eq!(
        edited(text.as_bytes(), &[], &[("b", "u")]),
        format!(
            "<manifest:manifest xmlns:manifest=\"{URI}\">\n <manifest:file-entry manifest:full-path=\"b\" manifest:media-type=\"u\"/></manifest:manifest>"
        )
    );
}

#[test]
fn the_first_attribute_of_a_name_is_the_path_and_text_before_a_row_is_not_taken_with_it() {
    let text = format!(
        "<manifest:manifest xmlns:manifest=\"{URI}\" xmlns:m=\"{URI}\">note <manifest:file-entry m:full-path=\"a\" manifest:full-path=\"b\" m:media-type=\"t\" manifest:media-type=\"u\"/></manifest:manifest>"
    );
    let mut work = WriteWork::default();
    let m = scanned(text.as_bytes(), &mut work);
    assert_eq!(m.rows.len(), 1);
    assert_eq!(m.rows[0].path, "a", "the first full-path is the path");
    assert_eq!(m.style.as_ref().map(|s| (s.full_path.as_str(), s.media_type.as_str())), Some(("m:full-path", "m:media-type")));
    assert_eq!(
        text.get(m.rows[0].lead..m.rows[0].end),
        Some("<manifest:file-entry m:full-path=\"a\" manifest:full-path=\"b\" m:media-type=\"t\" manifest:media-type=\"u\"/>")
    );
    assert_eq!(
        edited(text.as_bytes(), &["a"], &[]),
        format!("<manifest:manifest xmlns:manifest=\"{URI}\" xmlns:m=\"{URI}\">note </manifest:manifest>")
    );
}

fn stated(bytes: &str, media: &str, remove: &[&str], add: &[(&str, &str)]) -> Result<String, WriteError> {
    let mut work = WriteWork::default();
    let mut manifest = scanned(bytes.as_bytes(), &mut work);
    manifest.state_root_media(media)?;
    let remove: HashSet<String> = remove.iter().map(|s| (*s).to_owned()).collect();
    let add: Vec<(String, String)> = add.iter().map(|(p, m)| ((*p).to_owned(), (*m).to_owned())).collect();
    let out = manifest.edit(&remove, &add, &Limits::default(), &mut work)?;
    Ok(String::from_utf8_lossy(&out).into_owned())
}

/// The root row's media type is put where it lies, whole, in the quote the file wrote it in, and no other byte of the manifest moves.
#[test]
fn the_root_row_s_media_type_is_replaced_where_it_lies_and_nothing_else_moves() {
    let text = format!(
        "<manifest:manifest xmlns:manifest='{URI}'>\n <manifest:file-entry manifest:media-type='old' manifest:full-path='/'/>\n <manifest:file-entry manifest:full-path='a' manifest:media-type='old'/>\n</manifest:manifest>"
    );
    assert_eq!(stated(&text, "new/type", &[], &[]).unwrap(), text.replacen("media-type='old'", "media-type='new/type'", 1));
    // The value is escaped for the quote it sits in, and for that one only.
    assert_eq!(stated(&text, "a\"b'c&d<e", &[], &[]).unwrap(), text.replacen("media-type='old'", "media-type='a\"b&apos;c&amp;d&lt;e'", 1));
    let double = text.replace('\'', "\"");
    assert_eq!(stated(&double, "a\"b'c&d", &[], &[]).unwrap(), double.replacen("media-type=\"old\"", "media-type=\"a&quot;b'c&amp;d\"", 1));
    // An empty value is replaced too.
    let empty = text.replacen("'old'", "''", 1);
    assert_eq!(stated(&empty, "x", &[], &[]).unwrap(), empty.replacen("media-type=''", "media-type='x'", 1));
}

#[test]
fn the_root_row_that_counts_is_the_first_and_is_found_wherever_it_lies() {
    // Two rows for `/`: the first is the one the package layer reads, though others come before it.
    let two = format!(
        "<manifest:manifest xmlns:manifest=\"{URI}\">\n <manifest:file-entry manifest:full-path=\"a\" manifest:media-type=\"t\"/>\n <manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"first\"/>\n <manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"second\"/>\n</manifest:manifest>"
    );
    assert_eq!(stated(&two, "new", &[], &[]).unwrap(), two.replacen("\"first\"", "\"new\"", 1));
    // A row that is not in the manifest's namespace, or has no path, or is nested in a row, is no root row.
    let not_row = format!(
        "<manifest:manifest xmlns:manifest=\"{URI}\" xmlns:o=\"urn:other\">\n <o:file-entry o:full-path=\"/\" o:media-type=\"x\"/>\n <manifest:other manifest:full-path=\"/\" manifest:media-type=\"y\"/>\n <manifest:file-entry manifest:media-type=\"z\"/>\n <manifest:file-entry manifest:full-path=\"a\" manifest:media-type=\"t\"><manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"nested\"/></manifest:file-entry>\n</manifest:manifest>"
    );
    assert!(matches!(stated(&not_row, "new", &[], &[]), Err(WriteError::MediaType(why)) if why.contains("no root entry")));
    // The row for `/` after a row with children.
    let children = format!(
        "<manifest:manifest xmlns:manifest=\"{URI}\">\n <manifest:file-entry manifest:full-path=\"enc\" manifest:media-type=\"e\"><manifest:encryption-data/></manifest:file-entry>\n <manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"old\"/>\n</manifest:manifest>"
    );
    assert_eq!(stated(&children, "new", &[], &[]).unwrap(), children.replacen("\"old\"", "\"new\"", 1));
    // Two media types on the one row (the same namespace under two prefixes): the first, as the package layer reads it.
    let twice = format!(
        "<manifest:manifest xmlns:manifest=\"{URI}\" xmlns:m=\"{URI}\"><manifest:file-entry manifest:full-path=\"/\" m:media-type=\"one\" manifest:media-type=\"two\"/></manifest:manifest>"
    );
    assert_eq!(stated(&twice, "new", &[], &[]).unwrap(), twice.replacen("\"one\"", "\"new\"", 1));
}

#[test]
fn a_manifest_that_cannot_state_a_media_type_is_refused_and_a_root_row_alone_is_enough() {
    // No root row; a root row with no media type (an attribute of another namespace is none).
    let none = format!(
        "<manifest:manifest xmlns:manifest=\"{URI}\">\n <manifest:file-entry manifest:full-path=\"a\" manifest:media-type=\"t\"/>\n</manifest:manifest>"
    );
    assert!(matches!(stated(&none, "x", &[], &[]), Err(WriteError::MediaType(why)) if why.contains("no root entry")));
    let bare = format!(
        "<manifest:manifest xmlns:manifest=\"{URI}\" xmlns:o=\"urn:o\">\n <manifest:file-entry manifest:full-path=\"/\" o:media-type=\"t\"/>\n</manifest:manifest>"
    );
    assert!(matches!(stated(&bare, "x", &[], &[]), Err(WriteError::MediaType(why)) if why.contains("no media type")));
    let only = format!(
        "<manifest:manifest xmlns:manifest=\"{URI}\"><manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"t\"/></manifest:manifest>"
    );
    assert_eq!(stated(&only, "x", &[], &[]).unwrap(), only.replacen("\"t\"", "\"x\"", 1));
}

#[test]
fn the_root_row_s_media_type_and_the_rows_a_save_adds_and_takes_out_are_one_splice() {
    let text = plain();
    let last = "<manifest:file-entry manifest:full-path=\"styles.xml\" manifest:media-type=\"text/xml\"/>";
    let out = stated(&text, "new", &["content.xml"], &[("a.png", "image/png")]).unwrap();
    let expected = text
        .replacen("manifest:full-path=\"/\" manifest:media-type=\"m\"", "manifest:full-path=\"/\" manifest:media-type=\"new\"", 1)
        .replacen("\n <manifest:file-entry manifest:full-path=\"content.xml\" manifest:media-type=\"text/xml\"/>", "", 1)
        .replacen(last, &format!("{last}\n <manifest:file-entry manifest:full-path=\"a.png\" manifest:media-type=\"image/png\"/>"), 1);
    assert_eq!(out, expected);
}

/// The manifest of OpenOffice.org, with its document type declaration, scans as the reader reads it and is edited with the declaration as it was.
#[test]
fn a_manifest_with_the_open_office_document_type_declaration_scans_and_keeps_it() {
    let doctype = "<!DOCTYPE manifest:manifest PUBLIC \"-//OpenOffice.org//DTD Manifest 1.0//EN\" \"Manifest.dtd\">";
    let text = plain().replacen("<manifest:manifest", &format!("{doctype}\n<manifest:manifest"), 1);
    let mut work = WriteWork::default();
    assert_eq!(scanned(text.as_bytes(), &mut work).rows.iter().map(|r| r.path.as_str()).collect::<Vec<_>>(), ["/", "content.xml", "styles.xml"]);
    let out = edited(text.as_bytes(), &["styles.xml"], &[("Thumbnails/thumbnail.png", "image/png")]);
    assert!(out.contains(doctype) && !out.contains("styles.xml") && out.contains("Thumbnails/thumbnail.png"), "{out}");
    // A declaration with an internal subset is still no manifest.
    let subset = plain().replacen("<manifest:manifest", "<!DOCTYPE manifest:manifest [<!ENTITY x \"y\">]>\n<manifest:manifest", 1);
    assert!(Manifest::scan(subset.as_bytes(), &Limits::default(), &mut WriteWork::default()).is_err());
}
