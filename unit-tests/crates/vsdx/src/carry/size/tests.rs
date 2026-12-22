use std::sync::Arc;

use super::*;

#[test]
fn a_slot_is_sized_by_the_elements_of_the_lists_it_holds() {
    assert_eq!(slot(&Ext::<OdfShape>::default()), 0, "no slot costs nothing");
    let mut shape: Ext<OdfShape> = Ext::default();
    shape.make_mut().odf.style_name = Some(Arc::from("gr1"));
    assert_eq!(slot(&shape), 3, "the shape's own data, the VSDX side and the unknown side");
    for _ in 0..4 {
        shape.make_mut().odf.held.push(Held {
            group: diacraft_doc::HeldGroup::Fill,
            stamp: None,
            attrs: Default::default(),
            kept: Default::default(),
        });
    }
    shape.make_mut().vsdx.0.push((Arc::from("k"), Kept::default()));
    assert_eq!(slot(&shape), 1 + 4 + (1 + 1) + 1, "each held value and each entry of the VSDX side");
}

#[test]
fn the_paragraphs_of_a_text_are_sized_with_their_runs_levels_and_values() {
    let mut text: Ext<OdfText> = Ext::default();
    let paragraph = OdfParagraph {
        style: OdfTextStyle {
            name: None,
            stamp: None,
            held: vec![HeldStyleValue { group: diacraft_doc::TextGroup::Size, stamp: None, attrs: Default::default(), kept: Default::default() }; 2],
        },
        characters: None,
        runs: vec![OdfRun { from: 0, to: 1, style: OdfTextStyle::default(), element: None }; 3],
        element: None,
        levels: vec![OdfListLevel::default(); 2],
    };
    // 1 paragraph + (1 + 2 values) of its style + 3 runs of (1 + 1) each + 2 levels.
    assert_eq!(paragraph.weigh(), 1 + 3 + 6 + 2);
    text.make_mut().odf.paragraphs = vec![paragraph; 5];
    assert_eq!(slot(&text), (1 + 5 * 12) + 1 + 1);
}
