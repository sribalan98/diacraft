use super::*;

fn attrs(pairs: &[(&str, &str)]) -> RawAttrs {
    RawAttrs::from_pairs(pairs.iter().copied())
}

fn part(name: &str, media: &str, other: &[(&str, &str)]) -> Part {
    Part {
        format: diacraft_doc::Format::Odf,
        name: Arc::from(name),
        media_type: Arc::from(media),
        role: diacraft_doc::PartRole::Other,
        manifest: attrs(other),
        rels: Arc::new(Vec::new()),
        bytes: Arc::from(&b""[..]),
    }
}

/// The media type's attribute is told by its local name, whatever prefix the root binds.
#[test]
fn the_media_type_attribute_is_told_by_its_local_name() {
    for name in ["manifest:media-type", "m:media-type", "media-type"] {
        assert!(is_media_type(name), "{name}");
    }
    for name in ["manifest:media-types", "manifest:full-path", "media-type:x", ""] {
        assert!(!is_media_type(name), "{name}");
    }
    assert_eq!((local("m:version"), local("version"), local("a:b:c")), ("version", "version", "c"));
}

/// A row's attributes: the held ones in their order with the media type kept, forced or added, and the defaults and the media type when none are held.
#[test]
fn a_rows_attributes_are_the_held_ones_with_the_media_type_where_it_belongs() {
    let held = attrs(&[("manifest:size", "9"), ("manifest:media-type", "a/b"), ("manifest:x", "1")]);
    let pairs = |v: Vec<(String, String)>| v.into_iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>();
    assert_eq!(pairs(row_attrs(Some(&held), "text/xml", false, &[])), ["manifest:size=9", "manifest:media-type=a/b", "manifest:x=1"]);
    assert_eq!(pairs(row_attrs(Some(&held), "text/xml", true, &[])), ["manifest:size=9", "manifest:media-type=text/xml", "manifest:x=1"]);
    let none = attrs(&[("manifest:x", "1")]);
    assert_eq!(pairs(row_attrs(Some(&none), "text/xml", false, &[])), ["manifest:x=1", "manifest:media-type=text/xml"]);
    assert_eq!(pairs(row_attrs(None, "text/xml", false, &[("manifest:version", "1.4")])), ["manifest:version=1.4", "manifest:media-type=text/xml"]);
    // Two media types held: the first is the one, the second is kept as it is.
    let twice = attrs(&[("manifest:media-type", "a"), ("m:media-type", "b")]);
    assert_eq!(pairs(row_attrs(Some(&twice), "t", true, &[])), ["manifest:media-type=t", "m:media-type=b"]);
}

/// The row of a package entry: its media type or the one its name says, and the other attributes held; an entry under `META-INF/` that no row ever listed has none.
#[test]
fn a_part_has_a_row_unless_it_is_one_the_manifest_never_listed() {
    let row = part_row(&part("Pictures/a.png", "", &[])).unwrap();
    assert_eq!((row.path.as_str(), row.attrs), ("Pictures/a.png", vec![("manifest:media-type".to_owned(), "image/png".to_owned())]));
    let held = part_row(&part("Object 1/", "application/x", &[("manifest:version", "1.3"), ("manifest:media-type", "dropped")])).unwrap();
    assert_eq!(held.attrs, [("manifest:media-type".to_owned(), "application/x".to_owned()), ("manifest:version".to_owned(), "1.3".to_owned())]);
    assert!(part_row(&part("META-INF/documentsignatures.xml", "", &[])).is_none());
    assert!(part_row(&part("META-INF/documentsignatures.xml", "text/xml", &[])).is_some(), "one the manifest listed");
    assert!(part_row(&part("manifest.rdf", "", &[])).is_some());
}

/// The root row says the kind and the version the package says, over whatever the model holds.
#[test]
fn the_root_row_says_the_kind_and_the_version_of_the_package() {
    let mut doc = Document::empty();
    let odf = &mut doc.ext.make_mut().odf;
    odf.manifest_rows.push((Arc::from("/"), attrs(&[("manifest:version", "1.2"), ("manifest:media-type", "wrong")])));
    let held = rows(&doc, "application/x-kind", std::iter::empty());
    let root = &held.first().unwrap().attrs;
    assert_eq!(*root, [("manifest:version".to_owned(), "1.4".to_owned()), ("manifest:media-type".to_owned(), "application/x-kind".to_owned())]);
    assert_eq!(held.iter().map(|r| r.path.as_str()).collect::<Vec<_>>(), ["/", "content.xml", "styles.xml", "meta.xml", "settings.xml"]);
    // A model that holds no root row gets the default, in the same order.
    let bare = rows(&Document::empty(), "k", std::iter::empty());
    assert_eq!(bare[0].attrs, [("manifest:version".to_owned(), "1.4".to_owned()), ("manifest:media-type".to_owned(), "k".to_owned())]);
}
