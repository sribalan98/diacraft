//! The media cases of the shapes reader: hrefs, inline data, and the media budget.

use super::*;

/// A percent-encoded href, and one with a raw space.
pub(super) fn a_percent_encoded_href_and_one_with_a_raw_space() {
    for href in ["Pictures/my%20pic.png", "Pictures/my pic.png"] {
        let mut d = Drawing::a4().page(&format!(r#"<draw:frame svg:width="1cm" svg:height="1cm"><draw:image xlink:href="{href}"/></draw:frame>"#));
        d.files.push(("Pictures/my pic.png".to_owned(), vec![0x89, b'P', b'N', b'G']));
        let (doc, _) = d.read();
        assert!(only(&doc).foreign.as_ref().and_then(|f| f.picture.as_ref()).is_some(), "{href}");
    }
}

/// An entry whose name holds a literal %: the href as written.
pub(super) fn an_entry_name_with_a_literal_percent_uses_the_href_as_written() {
    let mut d = Drawing::a4().page(r#"<draw:frame svg:width="1cm" svg:height="1cm"><draw:image xlink:href="Pictures/100%25.png"/></draw:frame>"#);
    d.files.push(("Pictures/100%25.png".to_owned(), vec![0x89, b'P', b'N', b'G']));
    assert!(only(&d.read().0).foreign.as_ref().and_then(|f| f.picture.as_ref()).is_some());
}

/// Inline data, base64.
pub(super) fn inline_data_is_base64() {
    let (doc, _) = Drawing::a4()
        .page(
            r#"<draw:frame svg:width="1cm" svg:height="1cm"><draw:image><office:binary-data>iVBORw==</office:binary-data></draw:image></draw:frame>"#,
        )
        .read();
    let media = only(&doc).foreign.as_ref().and_then(|f| f.picture.clone()).expect("inline picture");
    assert_eq!(media.bytes.as_ref(), [0x89, b'P', b'N', b'G']);
    assert_eq!(media.content_type.as_ref(), "image/png");
}

/// Missing, and past the budget.
pub(super) fn missing_pictures_and_past_the_budget() {
    let (doc, report) =
        Drawing::a4().page(r#"<draw:frame svg:width="1cm" svg:height="1cm"><draw:image xlink:href="Pictures/none.png"/></draw:frame>"#).read();
    assert!(only(&doc).foreign.as_ref().is_some_and(|f| f.picture.is_none()));
    assert_eq!((report.warned("picture_missing"), report.kept("picture_missing")), (1, 1));
}

/// The media budget is charged once for each part, whatever the number of frames that name it, and they share its bytes: two frames of
/// one 6-byte part and a 3-byte part fit a budget of 9; a third part of 6 bytes does not, and no picture is left out of a model that is to hold the
/// package's entries: the read is refused, in the class of the budget of pictures, where it left the picture out and went on.
pub(super) fn the_media_budget_is_charged_once_for_each_part_and_frames_share_its_bytes() {
    let frame = |name: &str| format!(r#"<draw:frame svg:width="1cm" svg:height="1cm"><draw:image xlink:href="Pictures/{name}"/></draw:frame>"#);
    let mut d = Drawing::a4().page(&format!("{}{}{}{}", frame("r.png"), frame("r.png"), frame("s.png"), frame("t.png")));
    d.files.push(("Pictures/r.png".to_owned(), vec![0x89, b'P', b'N', b'G', 0, 0]));
    d.files.push(("Pictures/s.png".to_owned(), vec![0xFF, 0xD8, 0]));
    d.files.push(("Pictures/t.png".to_owned(), vec![0x89, b'P', b'N', b'G', 1, 1]));
    match read(&d.bytes(), &Limits { max_media_bytes: 9, ..Limits::default() }) {
        Err(e) => assert_eq!(e.class(), "xml_too_complex", "{e}"),
        Ok(_) => panic!("a picture the budget has no room for was left out of a model that keeps the entries of the package"),
    }
    let (doc, report) = read(&d.bytes(), &Limits { max_media_bytes: 6 + 3 + 6, ..Limits::default() }).unwrap();
    let media = |at: usize| shape(&doc, 0, at).foreign.as_ref().and_then(|f| f.picture.clone());
    let (first, second) = (media(0).expect("fits"), media(1).expect("the same part"));
    assert!(Arc::ptr_eq(&first, &second), "one picture for both frames");
    assert!(media(2).is_some(), "3 more bytes fit");
    assert!(media(3).is_some(), "and 6 more");
    assert_eq!(report.kept("picture_over_budget"), 0);
    assert_eq!(report.work.media_bytes, 6 + 3 + 6);
    assert!(doc.parts.is_empty(), "the pictures a frame shows are pictures and no parts: nothing is held twice");
}

/// Inline data past the budget is refused by its length before it is decoded.
pub(super) fn inline_data_past_the_budget_is_refused_before_decoding() {
    let inline =
        r#"<draw:frame svg:width="1cm" svg:height="1cm"><draw:image><office:binary-data>iVBORw==</office:binary-data></draw:image></draw:frame>"#;
    let (doc, report) = read(&Drawing::a4().page(inline).bytes(), &Limits { max_media_bytes: 3, ..Limits::default() }).unwrap();
    assert!(only(&doc).foreign.as_ref().is_some_and(|f| f.picture.is_none()));
    assert_eq!((report.kept("picture_over_budget"), report.work.media_bytes), (1, 0));
    let (_, report) = read(&Drawing::a4().page(inline).bytes(), &Limits { max_media_bytes: 4, ..Limits::default() }).unwrap();
    assert_eq!((report.kept("picture_over_budget"), report.work.media_bytes), (0, 4));
}
