use std::sync::Arc;

use diacraft_doc::{ForeignData, Media, RowKey};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use serde_json::json;

use crate::Session;

/// The SVG the picture shows: one red square, which the reader converts.
const SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><rect x="1" y="1" width="2" height="2" fill="red"/></svg>"#;

/// A page holding the picture `Picture`, 5 by 5, with `rows` Shape Data rows.
fn picture_with(rows: u32) -> diacraft_doc::Document {
    let mut picture =
        ShapeBuilder::new(100).named("Picture", "Picture").cell("PinX", "2.5").cell("PinY", "2.5").cell("Width", "5").cell("Height", "5").foreign(
            ForeignData {
                picture: Some(Arc::new(Media {
                    part: Arc::from("/visio/media/image1.svg"),
                    content_type: Arc::from("image/svg+xml"),
                    bytes: Arc::from(SVG),
                })),
                ..ForeignData::default()
            },
        );
    for ix in 0..rows {
        picture = picture.row_cell("Property", None, RowKey::Ix(ix), "Value", "x");
    }
    DocBuilder::new().page(1, PageBuilder::new().shape(picture)).build()
}

/// A picture with more Shape Data rows than a group carries is refused in words that name the picture and the most, and the drawing is as it was.
#[test]
fn a_picture_with_more_shape_data_rows_than_the_group_carries_is_refused_in_words() {
    let mut s = Session::new();
    s.replace_document("test", picture_with(1_025)).unwrap();
    let before = s.document().unwrap().clone();
    let refused = s.execute("shape.convert_to_group", &json!({"ids": [100]})).unwrap_err().to_string();
    assert!(refused.contains("Picture"), "{refused}");
    assert!(refused.contains("1024"), "{refused}");
    assert_eq!(s.document().unwrap(), &before, "the drawing is as it was");
}
