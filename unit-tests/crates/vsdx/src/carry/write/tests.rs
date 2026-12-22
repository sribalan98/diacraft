use super::*;

#[test]
fn a_part_is_too_large_from_one_byte_over_the_cap_of_a_part() {
    let cap = usize::try_from(MAX_PART_BYTES).unwrap();
    assert_eq!(cap, 256 << 20);
    assert!(!too_large(0) && !too_large(cap - 1) && !too_large(cap));
    assert!(too_large(cap + 1) && too_large(usize::MAX));
}

/// A drawing of one page whose one shape holds `levels` levels of shapes, its own counted, each with something that rides.
fn nested(levels: usize) -> Document {
    let mut below: Option<Shape> = None;
    for id in (1..=u32::try_from(levels).unwrap()).rev() {
        let mut shape = Shape::new(id);
        shape.ext.make_mut().odf.kept.kept.push(0, RawNode::Text(Arc::from("x")));
        if let Some(member) = below {
            shape.children.push(Arc::new(member));
        }
        below = Some(shape);
    }
    let mut page = diacraft_doc::Page::new(1, "Page-1");
    page.shapes.push(Arc::new(below.unwrap()));
    let mut doc = Document::new_blank();
    doc.pages = diacraft_doc::SharedVec::new();
    doc.pages.push(Arc::new(page));
    doc
}

#[test]
fn shapes_deeper_than_the_level_cap_are_left_out_with_a_warning() {
    let deeper = |built: &Built| built.warnings.iter().any(|warning| warning.contains("nested deeper"));
    let at_cap = build(&nested(MAX_SHAPE_DEPTH), MacroRule::Carry, &Natively::default()).unwrap();
    assert!(!deeper(&at_cap) && at_cap.items.len() >= MAX_SHAPE_DEPTH);
    let over = build(&nested(MAX_SHAPE_DEPTH + 1), MacroRule::Carry, &Natively::default()).unwrap();
    assert!(deeper(&over));
    assert_eq!(over.items.len(), at_cap.items.len());
}
