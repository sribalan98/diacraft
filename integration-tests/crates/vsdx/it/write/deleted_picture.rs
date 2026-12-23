//! What a save into a file does with the picture of a shape that was deleted.

use std::sync::Arc;

use diacraft_opc::{Limits, Package};
use diacraft_testkit::package::{OD, PageSpec, Pkg, VsdxBuilder, cell, shape};
use diacraft_vsdx::{OriginalBytes, WriteOptions, write_with};

use crate::read_ok;

#[test]
fn the_picture_of_a_deleted_shape_that_nothing_else_names_is_not_left_in_the_file() {
    let picture = r#"<Shape ID="7" Type="Foreign"><Cell N="PinX" V="6"/><ForeignData ForeignType="Bitmap" CompressionType="PNG"><Rel r:id="rId1"/></ForeignData></Shape>"#;
    let shapes = format!("{}{picture}", shape(6, &cell("PinX", "1")));
    let original = VsdxBuilder::new()
        .page(PageSpec::new(1, "P").shapes(&shapes).rel("rId1", &format!("{OD}image"), "../media/image1.png"))
        .with(Pkg::new().part("/visio/media/image1.png", "image/png", b"\x89PNG a private picture"))
        .build();
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    let gone = Arc::make_mut(edited.pages.get_mut(0).unwrap()).shapes.remove(1).unwrap();
    assert!(gone.foreign.is_some(), "the shape that shows the picture");
    let written = write_with(&edited, Some(&OriginalBytes { bytes: &original, baseline: Some(&doc) }), &WriteOptions::default()).unwrap();
    let package = Package::read(&written.bytes, &Limits::default()).unwrap();
    let media: Vec<&str> = package.parts().filter(|part| part.contains("/media/")).collect();
    assert!(media.is_empty(), "the file still holds {media:?}, and the save says {:?}", written.warnings);
}
