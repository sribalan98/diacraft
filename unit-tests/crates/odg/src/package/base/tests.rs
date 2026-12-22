use super::*;
use crate::package::Package;
use crate::{Limits, copy_unchanged, read, sniff};

fn letter() -> BaseLayout {
    BaseLayout { variant: Variant::Template, width: 11.0, height: 8.5, margins: [0.0; 4], landscape: true, stated: true }
}

fn package() -> Vec<u8> {
    compose_base(&letter()).unwrap()
}

/// `mimetype` is the first entry, stored, with no extra field, and says the media type at the fixed offsets, so that a program that tells a package by its
/// first bytes tells a template.
#[test]
fn the_media_type_is_the_first_entry_stored_with_no_extra_field_at_the_fixed_offsets() {
    let bytes = package();
    let media = Variant::Template.media_type();
    assert_eq!(&bytes[..2], b"PK");
    assert_eq!(&bytes[26..30], &[8, 0, 0, 0], "a name of 8 bytes and no extra field");
    assert_eq!(&bytes[8..10], &[0, 0], "stored (method 0)");
    assert_eq!(&bytes[30..38], b"mimetype");
    assert_eq!(&bytes[38..38 + media.len()], media.as_bytes());
}

/// The package says what kind it is in both places, lists its parts in the order the rule gives (the root row first, `mimetype` and the manifest
/// never listed), holds no `Configurations2/` and says `office:version="1.4"` in every XML part. A drawing says it in the same two places.
#[test]
fn the_package_is_what_the_package_rules_ask_of_a_new_drawing() {
    for variant in [Variant::Template, Variant::Drawing] {
        let bytes = compose_base(&BaseLayout { variant, ..letter() }).unwrap();
        assert_eq!(sniff(&bytes), Some(variant));
        let package = Package::read(&bytes, &Limits::default()).unwrap();
        assert_eq!(package.media_type(), Some(variant.media_type()));
        assert!(package.mimetype_regular() && package.warnings().is_empty(), "{:?}", package.warnings());
        let rows: Vec<(&str, Option<&str>)> = package.manifest().entries.iter().map(|e| (e.full_path.as_str(), e.media_type.as_deref())).collect();
        assert_eq!(
            rows,
            [
                ("/", Some(variant.media_type())),
                ("content.xml", Some("text/xml")),
                ("styles.xml", Some("text/xml")),
                ("meta.xml", Some("text/xml")),
                ("settings.xml", Some("text/xml")),
            ]
        );
        let names: Vec<&str> = package.parts().collect();
        assert_eq!(names, ["mimetype", "content.xml", "styles.xml", "meta.xml", "settings.xml", "META-INF/manifest.xml"]);
        assert_eq!(package.folders().count(), 0, "no Configurations2/");
        for part in ["content.xml", "styles.xml", "meta.xml", "settings.xml"] {
            let text = std::str::from_utf8(package.part(part).unwrap()).unwrap();
            assert!(text.contains("office:version=\"1.4\""), "{part}");
        }
    }
}

/// The package reads as one page of the size it was composed for, the master page and the layers the page needs, and nothing odd, and the reader's own copy of it,
/// unedited, is the file byte for byte.
#[test]
fn the_package_reads_as_a_drawing_with_the_page_and_copies_unchanged() {
    let bytes = package();
    let (doc, report) = read(&bytes, &Limits::default()).unwrap();
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    assert_eq!(report.variant, Some(Variant::Template));
    assert_eq!((doc.pages.len(), report.stats.pages), (1, 1));
    let page = doc.pages.get(0).unwrap();
    assert_eq!(&*page.name, PAGE_NAME);
    let number = |name: &str| page.sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).unwrap();
    assert_eq!((number("PageWidth"), number("PageHeight")), (11.0, 8.5));
    assert_eq!(number("PrintPageOrientation"), 2.0, "landscape, stated");
    assert_eq!(report.generator.as_deref(), Some(GENERATOR));
    assert_eq!(report.office_version.as_deref(), Some("1.4"));
    assert_eq!(copy_unchanged(&bytes, &Limits::default()).unwrap(), bytes, "an unedited save of it is the file");
}

/// The layout says the way the paper is held only when it is asked to: a blank page's does not (the model's blank page has no such cell), a template's does, and both ways
/// round.
#[test]
fn the_layout_states_the_orientation_only_when_asked() {
    let cell = |layout: BaseLayout| {
        let (doc, _) = read(&compose_base(&layout).unwrap(), &Limits::default()).unwrap();
        doc.pages.get(0).unwrap().sheet.cell("PrintPageOrientation").and_then(|c| c.value.as_ref()?.number())
    };
    assert_eq!(cell(BaseLayout { stated: false, ..letter() }), None);
    assert_eq!(cell(letter()), Some(2.0));
    assert_eq!(cell(BaseLayout { width: 8.5, height: 11.0, landscape: false, ..letter() }), Some(1.0));
}

/// The layout holds the page's print margins, and they read back.
#[test]
fn the_margins_are_written_and_read_back() {
    let bytes = compose_base(&BaseLayout { margins: [0.25, 0.5, 0.75, 1.0], ..letter() }).unwrap();
    let (doc, _) = read(&bytes, &Limits::default()).unwrap();
    let page = doc.pages.get(0).unwrap();
    let number = |name: &str| page.sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).unwrap();
    assert_eq!(["PageLeftMargin", "PageRightMargin", "PageTopMargin", "PageBottomMargin"].map(number), [0.25, 0.5, 0.75, 1.0]);
}

/// A page with no size is no page: a size that is not above 0 or not finite is refused in words, and nothing is made.
#[test]
fn a_size_that_is_no_length_is_refused() {
    for (width, height) in [(0.0, 8.5), (11.0, 0.0), (-1.0, 8.5), (f64::NAN, 8.5), (11.0, f64::INFINITY), (f64::NEG_INFINITY, 1.0)] {
        let refused = compose_base(&BaseLayout { width, height, ..letter() }).unwrap_err();
        assert_eq!(refused, WriteError::Unsupported(NO_SIZE), "{width} x {height}");
    }
    // The smallest a person could ask for is a length: the reader's own limits judge it.
    assert!(compose_base(&BaseLayout { width: 0.001, height: 0.001, stated: false, ..letter() }).is_ok());
}

/// No clock is read and nothing varies: a package is the same bytes each time it is made, and a size is written as the shortest decimal that reads back.
#[test]
fn a_package_is_the_same_bytes_each_time_and_a_size_reads_back_exactly() {
    assert_eq!(package(), package());
    for width in [11.0, 8.5, 8.268, 0.1 + 0.2, 33.1, 1.0 / 3.0] {
        let bytes = compose_base(&BaseLayout { width, height: 5.0, stated: false, ..letter() }).unwrap();
        let (doc, _) = read(&bytes, &Limits::default()).unwrap();
        let read = doc.pages.get(0).unwrap().sheet.cell("PageWidth").and_then(|c| c.value.as_ref()?.number()).unwrap();
        assert_eq!(read, width, "{width}");
    }
}
