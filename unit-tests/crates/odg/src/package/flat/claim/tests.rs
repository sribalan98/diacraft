use super::super::*;
use crate::Variant;
use crate::package::flat::tests::*;

#[test]
fn only_an_attribute_of_the_office_namespace_called_mimetype_is_the_media_type() {
    let media = "application/vnd.oasis.opendocument.graphics-template";
    let root =
        |attrs: &str| head(format!("<office:document xmlns:office=\"{O}\" xmlns:x=\"urn:x\"{attrs}></office:document>").as_bytes()).expect("a root");
    // In another namespace, unprefixed, or the declaration of a prefix called `mimetype`: none.
    for attrs in [
        format!(" x:mimetype=\"{media}\""),
        format!(" mimetype=\"{media}\""),
        format!(" xmlns:mimetype=\"{media}\""),
        format!(" office:mime=\"{media}\""),
    ] {
        let h = root(&attrs);
        assert_eq!((h.claim, h.mimetype), (Claim::Absent, None), "{attrs}");
    }
    // The one of the office namespace, wherever it stands among the others.
    let h = root(&format!(" x:mimetype=\"no\" office:version=\"1.4\" office:mimetype=\"{media}\""));
    assert_eq!(h.claim, Claim::Template);
    assert!(h.mimetype.is_some());
}

#[test]
fn what_the_root_says_is_sorted() {
    let with = |m: &str| doc(&format!("<office:document xmlns:office=\"{O}\" office:mimetype=\"{m}\">"));
    let claim = |text: String| head(text.as_bytes()).map(|h| h.claim);
    assert_eq!(claim(with("application/vnd.oasis.opendocument.text")), Some(Claim::Other("application/vnd.oasis.opendocument.text".into())));
    assert_eq!(
        claim(with("application/vnd.oasis.opendocument.spreadsheet-template")),
        Some(Claim::Other("application/vnd.oasis.opendocument.spreadsheet-template".into()))
    );
    assert_eq!(claim(with("application/vnd.oasis.opendocument.graphics-flat-xml")), Some(Claim::Unrecognised));
    assert_eq!(claim(with("application/vnd.oasis.opendocument.graphcis")), Some(Claim::Unrecognised));
    assert_eq!(claim(doc(&format!("<office:document xmlns:office=\"{O}\">"))), Some(Claim::Absent));
    assert_eq!(Claim::Absent.variant(), Some(Variant::Drawing));
    assert_eq!(Claim::Other(String::new()).variant(), None);
}
