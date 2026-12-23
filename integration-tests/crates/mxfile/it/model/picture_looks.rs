//! The `opacity` of a picture (and M-LOST).

use crate::model::mapping_vectors::shapes_model::{S, only, read_cells, top, vtx, warning};

const PICTURE: &str =
    "shape=image;image=data:image/svg+xml,%3Csvg xmlns=%22http://www.w3.org/2000/svg%22 width=%2210%22 height=%2210%22%3E%3C/svg%3E;";

#[test]
fn the_opacity_of_a_picture_is_kept_or_counted() {
    let read = read_cells(&vtx("p", "1", &format!("{PICTURE}opacity=40;"), 40.0, 40.0, 100.0, 100.0));
    let shape = only(&read);
    assert!(shape.foreign.as_ref().is_some_and(|f| f.picture.is_some()), "the shape holds the picture");
    let kept = S(&shape).o("Transparency").is_some_and(|t| (t - 0.6).abs() < 1e-9);
    assert!(kept || !read.report.warnings.is_empty(), "the picture is shown at its full strength, and nothing says so");
}

#[test]
fn a_picture_that_is_not_opaque_holds_its_transparency_and_is_counted_and_so_does_the_picture_of_a_label() {
    for style in [format!("{PICTURE}opacity=40;"), format!("shape=label;{}opacity=40;", PICTURE.replacen("shape=image;", "", 1))] {
        let read = read_cells(&vtx("p", "1", &style, 40.0, 40.0, 100.0, 100.0));
        let mut shapes = top(&read);
        let mut pictures = Vec::new();
        while let Some(shape) = shapes.pop() {
            shapes.extend(shape.children.iter().cloned());
            if shape.foreign.as_ref().is_some_and(|f| f.picture.is_some()) {
                pictures.push(S(&shape).o("Transparency"));
            }
        }
        assert_eq!(pictures.len(), 1, "{style}: one picture");
        assert!(pictures[0].is_some_and(|t| (t - 0.6).abs() < 1e-9), "{style}: {pictures:?}");
        assert_eq!(warning(&read, "drawio_effect_dropped").1, ["opacity 1"], "{style}");
    }
}
