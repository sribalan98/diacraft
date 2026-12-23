//! What a save does with the thumbnail and the signature of a file when the title is all that changed.

use std::sync::Arc;

use diacraft_opc::{Limits, Package};
use diacraft_testkit::package::{PK, PageSpec, Pkg, VsdxBuilder};
use diacraft_vsdx::{OriginalBytes, WriteOptions, write_with};

use crate::read_ok;

#[test]
fn a_title_alone_is_an_edit_that_ends_the_signature_and_the_thumbnail() {
    let signature = "http://schemas.openxmlformats.org/package/2006/relationships/digital-signature/origin";
    let extra = Pkg::new()
        .part("/docProps/thumbnail.emf", "image/x-emf", [3u8, 3, 3, 3])
        .rel("/", "rId10", &format!("{PK}thumbnail"), "docProps/thumbnail.emf")
        .part("/_xmlsignatures/origin.sigs", "application/vnd.openxmlformats-package.digital-signature-origin", [0u8])
        .rel("/", "rId11", signature, "_xmlsignatures/origin.sigs");
    let original = VsdxBuilder::new().page(PageSpec::new(1, "A")).with(extra).build();
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    edited.title = Arc::from("Plan");
    let written = write_with(&edited, Some(&OriginalBytes { bytes: &original, baseline: Some(&doc) }), &WriteOptions::default()).unwrap();
    assert_eq!(&*read_ok(&written.bytes).0.title, "Plan");
    assert!(written.warnings.iter().any(|words| words.contains("signature no longer holds")), "the save says {:?}", written.warnings);
    let package = Package::read(&written.bytes, &Limits::default()).unwrap();
    assert!(package.part("/docProps/thumbnail.emf").is_none(), "the thumbnail shows the drawing as it was before the edit");
}
