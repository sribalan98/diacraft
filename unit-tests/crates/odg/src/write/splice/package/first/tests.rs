use diacraft_container::zip::{ArchiveWriter, Method};

use super::super::super::package::first::*;
use crate::package::DRAWING_MEDIA_TYPE;

const PNG: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

/// A package whose manifest lists `rows` and that holds `entry` as the thumbnail, when there is one.
fn package(rows: &[&str], entry: Option<&[u8]>) -> Vec<u8> {
    let listed: String =
        rows.iter().map(|r| format!("<manifest:file-entry manifest:full-path=\"{r}\" manifest:media-type=\"image/png\"/>")).collect();
    let manifest = format!(
        "<manifest:manifest xmlns:manifest=\"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0\"><manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"{DRAWING_MEDIA_TYPE}\"/>{listed}</manifest:manifest>"
    );
    let mut w = ArchiveWriter::new();
    w.add("mimetype", DRAWING_MEDIA_TYPE.as_bytes(), Method::Stored).unwrap();
    w.add("content.xml", b"<a/>", Method::Deflated).unwrap();
    if let Some(bytes) = entry {
        w.add(THUMBNAIL, bytes, Method::Deflated).unwrap();
    }
    w.add(MANIFEST_PATH, manifest.as_bytes(), Method::Deflated).unwrap();
    w.finish().unwrap()
}

fn checked(bytes: &[u8], thumbnail: &[u8]) -> Result<(), WriteError> {
    check_made(bytes, thumbnail, &Limits::default(), &mut WriteWork::default())
}

/// The check of the package a first save made: the thumbnail is in it with the size it was given, and the manifest lists it; each fault alone is found, and
/// a manifest that lists it twice is the file's own and is let be.
#[test]
fn the_package_a_first_save_made_is_checked_for_its_thumbnail_and_the_row_that_lists_it() {
    let listed = [THUMBNAIL];
    assert!(checked(&package(&listed, Some(&PNG)), &PNG).is_ok());
    assert!(checked(&package(&[THUMBNAIL, THUMBNAIL], Some(&PNG)), &PNG).is_ok(), "two rows are the file's own");
    for (what, bytes) in [
        ("the entry is missing", package(&listed, None)),
        ("the row is missing", package(&[], Some(&PNG))),
        ("the entry is of another size", package(&listed, Some(&PNG[..7]))),
    ] {
        let refused = checked(&bytes, &PNG);
        assert!(matches!(&refused, Err(WriteError::SelfCheck(why)) if why.contains("thumbnail")), "{what}: {refused:?}");
    }
    assert!(matches!(checked(b"not a package", &PNG), Err(WriteError::SelfCheck(why)) if why.contains("not_zip")));
}
