//! Kani proofs of the rotation of a connector's labels, for **every** angle the style reader lets through (10,000,000 degrees either way):
//! - `Style::connector_label_style`: the rotation is the child's own, or 0 without one, whichever of the edge and the child formats the text;
//! - `Style::label_shape_rotation`: the rotation is the label's own, an explicit 0 too; without one it is 0 for a vertex and the parent's for a plain
//!   label.

use super::{Arc, Key, Style, Val};

// The resolved style's two relevant keys, in Key order. The style reader bounds numbers to ±10,000,000 by default.
fn label_style(rotation: Option<f64>, inherit: bool) -> Style {
    let mut vals = vec![(Key::InheritText, Val::Flag(inherit))];
    if let Some(degrees) = rotation {
        vals.push((Key::Rotation, Val::Num(degrees)));
    }
    Style { source: Arc::from(""), vals: vals.into_boxed_slice() }
}

fn degrees() -> f64 {
    let value: f64 = kani::any();
    kani::assume((-10_000_000.0..=10_000_000.0).contains(&value));
    value
}

#[kani::proof]
#[kani::unwind(5)]
fn connector_label_selects_child_rotation_independently_of_text_formatting() {
    let angle = degrees();
    let inherit: bool = kani::any();
    let edge = label_style(Some(91.0), false);
    let child = label_style(Some(angle), inherit);
    let (formatting, rotation) = edge.connector_label_style(Some(&child));
    assert_eq!(rotation.to_bits(), angle.to_bits());
    assert!(std::ptr::eq(formatting, if inherit { &edge } else { &child }));
    let unrotated = label_style(None, inherit);
    assert_eq!(edge.connector_label_style(Some(&unrotated)).1, 0.0);
    let (formatting, rotation) = edge.connector_label_style(None);
    assert!(std::ptr::eq(formatting, &edge) && rotation == 0.0);
    kani::cover!(inherit & (angle == -32.5), "a rotated child inheriting its text");
    kani::cover!(!inherit & (angle == 75.0), "a rotated child with its own text formatting");
    kani::cover!(!inherit & (angle == 40.0), "the second positive rotation");
}

#[kani::proof]
#[kani::unwind(5)]
fn additional_label_selects_authored_rotation_or_its_parent_frame() {
    let angle = degrees();
    let parent = degrees();
    let vertex: bool = kani::any();
    let child = label_style(Some(angle), false);
    assert_eq!(child.label_shape_rotation(vertex, parent).to_bits(), angle.to_bits());
    let unrotated = label_style(None, false);
    assert_eq!(unrotated.label_shape_rotation(vertex, parent).to_bits(), if vertex { 0.0_f64.to_bits() } else { parent.to_bits() });
    kani::cover!(!vertex & (angle == 0.0) & (parent != 0.0), "explicit zero differs from an absent rotation on a plain label");
    kani::cover!(vertex & (parent != 0.0), "the sized vertex keeps its own default rotation");
}
