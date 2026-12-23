//! What an edited save does with the thumbnails of a file that names two.

use std::sync::Arc;

use diacraft_opc::{Limits, Package};
use diacraft_testkit::package::{PK, PageSpec, Pkg, VsdxBuilder, cell, shape};
use diacraft_vsdx::{OriginalBytes, WriteOptions, write_with};

use crate::read_ok;

#[test]
fn an_edited_save_leaves_no_thumbnail_behind_that_nothing_names() {
    let thumbnail = format!("{PK}thumbnail");
    let extra = Pkg::new()
        .part("/docProps/thumbnail.emf", "image/x-emf", [3u8, 3, 3, 3])
        .rel("/", "rId10", &thumbnail, "docProps/thumbnail.emf")
        .part("/docProps/small.emf", "image/x-emf", [4u8, 4, 4, 4])
        .rel("/", "rId11", &thumbnail, "docProps/small.emf");
    let original = VsdxBuilder::new().page(PageSpec::new(1, "A").shapes(&shape(1, &cell("PinX", "1")))).with(extra).build();
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    Arc::make_mut(edited.pages.get_mut(0).unwrap()).shapes.remove(0).unwrap();
    let written = write_with(&edited, Some(&OriginalBytes { bytes: &original, baseline: Some(&doc) }), &WriteOptions::default()).unwrap();
    let package = Package::read(&written.bytes, &Limits::default()).unwrap();
    assert_eq!(package.rels("/").unwrap().of_type(&thumbnail).count(), 0, "the relationships to the thumbnails");
    let left: Vec<&str> = package.parts().filter(|part| part.ends_with(".emf")).collect();
    assert!(left.is_empty(), "nothing names a thumbnail, and the file holds {left:?}");
}
