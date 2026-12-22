use super::*;

/// The part with its generator written, or `None` when the part cannot be edited.
fn written(part: &str) -> Option<String> {
    match with_generator(part.as_bytes(), None, &Limits::default(), &mut WriteWork::default()) {
        Ok(Some(bytes)) => Some(String::from_utf8_lossy(&bytes).into_owned()),
        _ => None,
    }
}

/// A `meta.xml` whose root declares `declarations` and holds `body`.
fn part(declarations: &str, body: &str) -> String {
    format!("<office:document-meta xmlns:office=\"{OFFICE_URI}\"{declarations}>{body}</office:document-meta>")
}

fn meta_ns() -> String {
    format!(" xmlns:meta=\"{META_URI}\"")
}

fn generator() -> String {
    format!("<meta:generator>{GENERATOR}</meta:generator>")
}

#[test]
fn a_generator_is_replaced_where_there_is_one_and_added_where_there_is_not() {
    let ns = meta_ns();
    let g = generator();
    // Replaced, in either form of an element; nothing else of the part moves.
    let old =
        part(&ns, "<office:meta><meta:keyword>k</meta:keyword><meta:generator>Other/9</meta:generator><meta:keyword>j</meta:keyword></office:meta>");
    assert_eq!(
        written(&old),
        Some(part(&ns, &format!("<office:meta><meta:keyword>k</meta:keyword>{g}<meta:keyword>j</meta:keyword></office:meta>")))
    );
    let empty = part(&ns, "<office:meta><meta:generator/></office:meta>");
    assert_eq!(written(&empty), Some(part(&ns, &format!("<office:meta>{g}</office:meta>"))));
    let spaced = part(&ns, "<office:meta><meta:generator a=\"1\" /></office:meta>");
    assert_eq!(written(&spaced), Some(part(&ns, &format!("<office:meta><meta:generator a=\"1\">{GENERATOR}</meta:generator></office:meta>"))));
    // Added at the start of `office:meta`, in the prefix the file binds, or into an empty `office:meta`.
    let none = part(&ns, "<office:meta><meta:keyword>k</meta:keyword></office:meta>");
    assert_eq!(written(&none), Some(part(&ns, &format!("<office:meta>{g}<meta:keyword>k</meta:keyword></office:meta>"))));
    let bare = part(&ns, "<office:meta/>");
    assert_eq!(written(&bare), Some(part(&ns, &format!("<office:meta>{g}</office:meta>"))));
    let other_prefix = part(&format!(" xmlns:z=\"{META_URI}\""), "<office:meta></office:meta>");
    assert_eq!(
        written(&other_prefix),
        Some(part(&format!(" xmlns:z=\"{META_URI}\""), &format!("<office:meta><z:generator>{GENERATOR}</z:generator></office:meta>")))
    );
}

#[test]
fn the_prefix_of_an_added_generator_is_the_least_one_bound_to_the_namespace_or_a_free_one_declared_on_it() {
    let body = "<office:meta></office:meta>";
    let declared = |prefix: &str| format!("<{prefix}:generator xmlns:{prefix}=\"{META_URI}\">{GENERATOR}</{prefix}:generator>");
    // The least of the prefixes bound to the namespace, and never the default namespace's.
    let two = format!(" xmlns:b=\"{META_URI}\" xmlns:a=\"{META_URI}\"");
    assert_eq!(written(&part(&two, body)), Some(part(&two, &format!("<office:meta><a:generator>{GENERATOR}</a:generator></office:meta>"))));
    let default = format!(" xmlns=\"{META_URI}\"");
    assert_eq!(written(&part(&default, body)), Some(part(&default, &format!("<office:meta>{}</office:meta>", declared("meta")))));
    // None bound: `meta`, declared on the element; or `meta1` when `meta` is bound to another namespace in force there, `meta2` after it.
    assert_eq!(written(&part("", body)), Some(part("", &format!("<office:meta>{}</office:meta>", declared("meta")))));
    let taken = " xmlns:meta=\"urn:other\"";
    assert_eq!(written(&part(taken, body)), Some(part(taken, &format!("<office:meta>{}</office:meta>", declared("meta1")))));
    let taken2 = " xmlns:meta=\"urn:other\" xmlns:meta1=\"urn:another\"";
    assert_eq!(written(&part(taken2, body)), Some(part(taken2, &format!("<office:meta>{}</office:meta>", declared("meta2")))));
    // A binding of `meta` that is out of force where `office:meta` is, because the element that made it is closed, takes nothing: the empty
    // element and the one with an end tag, and the one the other is nested in.
    for sibling in [
        "<x:s xmlns:x=\"urn:x\" xmlns:meta=\"urn:other\"/>",
        "<x:s xmlns:x=\"urn:x\" xmlns:meta=\"urn:other\"></x:s>",
        "<x:s xmlns:x=\"urn:x\" xmlns:meta=\"urn:other\"><x:t xmlns:meta=\"urn:third\"/></x:s>",
    ] {
        let text = part("", &format!("{sibling}{body}"));
        assert_eq!(written(&text), Some(part("", &format!("{sibling}<office:meta>{}</office:meta>", declared("meta")))), "{sibling}");
    }
    // A binding made on `office:meta` itself is in force inside it.
    let on_meta = part("", "<office:meta xmlns:meta=\"urn:other\"></office:meta>");
    assert_eq!(written(&on_meta), Some(part("", &format!("<office:meta xmlns:meta=\"urn:other\">{}</office:meta>", declared("meta1")))));
}

#[test]
fn it_is_the_first_office_meta_below_the_root_and_the_first_generator_in_it_that_count() {
    let ns = meta_ns();
    let g = generator();
    // A sibling before it, an `office:meta` nested in another element, and a second `office:meta` after it are none of them the one.
    let text = part(&ns, "<x:s xmlns:x=\"urn:x\"><office:meta></office:meta></x:s><office:meta></office:meta><office:meta></office:meta>");
    assert_eq!(
        written(&text),
        Some(part(
            &ns,
            &format!("<x:s xmlns:x=\"urn:x\"><office:meta></office:meta></x:s><office:meta>{g}</office:meta><office:meta></office:meta>")
        ))
    );
    let sibling = part(&ns, "<x:s xmlns:x=\"urn:x\"/><office:meta></office:meta>");
    assert_eq!(written(&sibling), Some(part(&ns, &format!("<x:s xmlns:x=\"urn:x\"/><office:meta>{g}</office:meta>"))));
    // The first generator, at the depth of `office:meta`'s children and in the meta namespace; a deeper one or another namespace's is not it.
    let text = part(
        &ns,
        "<office:meta><x:generator xmlns:x=\"urn:x\"/><meta:other><meta:generator>deep</meta:generator></meta:other><meta:generator>one</meta:generator><meta:generator>two</meta:generator></office:meta>",
    );
    assert_eq!(
        written(&text),
        Some(part(
            &ns,
            &format!(
                "<office:meta><x:generator xmlns:x=\"urn:x\"/><meta:other><meta:generator>deep</meta:generator></meta:other>{g}<meta:generator>two</meta:generator></office:meta>"
            )
        ))
    );
    // A generator outside `office:meta`, after it, is not one of its children.
    let outside = part(&ns, "<office:meta></office:meta><meta:generator>out</meta:generator>");
    assert_eq!(written(&outside), Some(part(&ns, &format!("<office:meta>{g}</office:meta><meta:generator>out</meta:generator>"))));
}

#[test]
fn a_part_that_cannot_be_edited_is_left_as_it_is() {
    let ns = meta_ns();
    assert_eq!(written(&part(&ns, "<office:body/>")), None, "no office:meta");
    assert_eq!(written(&part(&ns, "<office:meta><meta:keyword></office:meta>")), None, "not well formed");
    let text = part(&ns, "<office:meta></office:meta>");
    // The reader's cap on a small part is no cap on the edit: a part past it is edited, and one past what a save may scan is refused.
    let tight = Limits { max_small_part_bytes: text.len() as u64 - 1, ..Limits::default() };
    assert!(matches!(with_generator(text.as_bytes(), None, &tight, &mut WriteWork::default()), Ok(Some(_))), "past the small-part cap");
    let room = Limits { max_write_bytes: 2 * text.len() as u64 + 100, ..Limits::default() };
    assert!(matches!(with_generator(text.as_bytes(), None, &room, &mut WriteWork::default()), Ok(Some(_))), "room to scan it and to copy it made");
    let less = Limits { max_write_bytes: text.len() as u64 - 1, ..Limits::default() };
    assert!(
        matches!(with_generator(text.as_bytes(), None, &less, &mut WriteWork::default()), Err(WriteError::Limit { .. })),
        "a part past what a save may scan"
    );
    // The scan is charged: bytes scanned and the events walked.
    let mut work = WriteWork::default();
    assert!(with_generator(text.as_bytes(), None, &Limits::default(), &mut work).is_ok());
    assert_eq!(work.scan_bytes, text.len() as u64);
    assert_eq!(work.elements_walked, 5, "the root, office:meta, its end, the root's end, and the end of the input");
    assert_eq!(work.package.scan_events, 5);
}

/// The part with its generator and its date written, or `None` when the part cannot be edited.
fn stamped(part: &str) -> Option<String> {
    let when = "2031-03-07T20:05:09Z";
    match with_generator(part.as_bytes(), Some(when), &Limits::default(), &mut WriteWork::default()) {
        Ok(Some(bytes)) => Some(String::from_utf8_lossy(&bytes).into_owned()),
        _ => None,
    }
}

#[test]
fn the_time_of_the_save_replaces_the_date_there_is_and_is_added_where_there_is_none() {
    let ns = meta_ns();
    let g = generator();
    let dc = format!(" xmlns:dc=\"{DC_URI}\"");
    let new = "<dc:date>2031-03-07T20:05:09Z</dc:date>";
    // Replaced, in either form of an element, with nothing else of the part moved.
    let old = part(&format!("{ns}{dc}"), &format!("<office:meta>{g}<dc:date>2001-02-03T04:05:06</dc:date></office:meta>"));
    assert_eq!(stamped(&old), Some(part(&format!("{ns}{dc}"), &format!("<office:meta>{g}{new}</office:meta>"))));
    let empty = part(&format!("{ns}{dc}"), &format!("<office:meta>{g}<dc:date/></office:meta>"));
    assert_eq!(stamped(&empty), Some(part(&format!("{ns}{dc}"), &format!("<office:meta>{g}{new}</office:meta>"))));
    // Added, with the generator, in one edit: an empty `office:meta` is replaced whole.
    let bare = part(&format!("{ns}{dc}"), "<office:meta/>");
    assert_eq!(stamped(&bare), Some(part(&format!("{ns}{dc}"), &format!("<office:meta>{g}{new}</office:meta>"))));
    // A part that binds no prefix to Dublin Core has one declared on its root: the reader takes the date only from an element with no attribute.
    let unbound = part(&ns, &format!("<office:meta>{g}</office:meta>"));
    assert_eq!(stamped(&unbound), Some(part(&format!("{ns}{dc}"), &format!("<office:meta>{new}{g}</office:meta>"))));
    // A new part holds it, declared the same way.
    let made = new_meta(Some("1.3"), Some("2031-03-07T20:05:09Z"));
    assert!(made.contains(&dc) && made.contains(new), "{made}");
}

#[test]
fn a_meta_part_made_for_a_package_that_has_none_holds_the_generator_and_the_version() {
    let text = new_meta(Some("1.3"), None);
    assert!(text.contains("office:version=\"1.3\"") && text.contains(&generator()), "{text}");
    assert!(new_meta(Some("1.\"2"), None).contains("office:version=\"1.&quot;2\""), "the version is escaped");
    assert!(!new_meta(None, None).contains("office:version"), "a drawing that declares none gets a part that declares none");
    assert_eq!(written(&text).map(|t| t.contains(&generator())), Some(true), "and is a part the writer reads again");
}

#[test]
fn a_thumbnail_is_a_png_of_at_most_the_limit() {
    let limits = Limits { max_thumbnail_bytes: 12, ..Limits::default() };
    let mut png = PNG_SIGNATURE.to_vec();
    png.extend_from_slice(&[1, 2, 3, 4]);
    assert!(check_thumbnail(&png, &limits).is_ok(), "twelve bytes at a limit of twelve");
    png.push(5);
    assert!(matches!(check_thumbnail(&png, &limits), Err(WriteError::Limit { max: 12, .. })));
    assert!(matches!(check_thumbnail(b"GIF89a....", &limits), Err(WriteError::Thumbnail(_))));
    assert!(matches!(check_thumbnail(&PNG_SIGNATURE[..7], &limits), Err(WriteError::Thumbnail(_))), "a signature cut short");
    assert!(check_thumbnail(&PNG_SIGNATURE, &limits).is_ok());
}
