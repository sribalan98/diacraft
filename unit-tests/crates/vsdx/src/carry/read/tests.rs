use diacraft_doc::{Ext, ForeignData, HeldStyleValue, Kept, OdfParagraph, OdfText, OdfTextStyle, Text, TextPart};

use super::*;

/// A shape whose text holds `paragraphs` paragraphs of the other format's data, two values each: a text a crafted model makes dear to copy.
fn shape_with_a_text_of(paragraphs: usize) -> Shape {
    let mut text = Text::default();
    text.parts.push(TextPart::Chars(Arc::from("a")));
    let value = HeldStyleValue { group: diacraft_doc::TextGroup::Size, stamp: None, attrs: Default::default(), kept: Default::default() };
    let paragraph = OdfParagraph { style: OdfTextStyle { held: vec![value; 2], ..OdfTextStyle::default() }, ..OdfParagraph::default() };
    text.ext.make_mut().odf = OdfText { paragraphs: vec![paragraph; paragraphs], ..OdfText::default() };
    let mut shape = Shape::new(1);
    shape.text = Some(Arc::new(text));
    shape
}

/// The shell of an item that puts a part among the parts of the text and data in the slot of the text.
fn shell_that_puts_on_the_text() -> Shape {
    let mut text = Text { parts: vec![TextPart::OdfRaw(Box::new(diacraft_doc::RawNode::Text(Arc::from("x"))))], ext: Ext::default() };
    text.ext.make_mut().odf.kept = Kept { raw: diacraft_doc::RawAttrs::from_pairs([("a", "1")]), ..Kept::default() };
    let mut shell = Shape::new(1);
    shell.text = Some(Arc::new(text));
    shell
}

#[test]
fn every_item_that_puts_on_a_big_shared_text_is_charged_its_parts_and_the_paragraphs_of_its_slot() {
    let target = shape_with_a_text_of(1_000);
    let shell = shell_that_puts_on_the_text();
    let mut stamps = SheetStamps::default();
    // One item: the part, the 1,000 paragraphs of 1 + (1 + 2) each, the slot's other sides, and the shape.
    let copies = shape_copies(&target, &shell);
    let (steps, bytes) = copy_cost(&mut stamps, &copies);
    let paragraphs = 1_000 * 4 + 1 + 1 + 1;
    assert!(steps >= paragraphs && steps <= paragraphs + 8, "{steps}");
    assert!(bytes >= steps * COPY_BYTES, "each node is charged to the pool: {bytes}");
    // The text is walked once, and every item is charged its copy: fifty items are fifty times the steps.
    let before = stamp::steps();
    let total: u64 = (0..50).map(|_| copy_cost(&mut stamps, &shape_copies(&target, &shell)).0).sum();
    assert_eq!(total, 50 * steps);
    assert_eq!(stamp::steps(), before, "the cost of the text is known: it is not walked again for each item");
}

#[test]
fn a_put_that_adds_nothing_to_the_text_or_the_foreign_data_is_charged_nothing_for_them() {
    let target = shape_with_a_text_of(1_000);
    // A shell with no text, no foreign data and no slot of the shape: the shape alone.
    let (steps, _) = copy_cost(&mut SheetStamps::default(), &shape_copies(&target, &Shape::new(1)));
    assert_eq!(steps, 1);
    // A shell with a text whose slot carries data and no part: the slot is copied, and the parts are not.
    let mut shell = Shape::new(1);
    let mut text = Text::default();
    text.ext.make_mut().odf.kept = Kept { raw: diacraft_doc::RawAttrs::from_pairs([("a", "1")]), ..Kept::default() };
    shell.text = Some(Arc::new(text));
    let (steps, _) = copy_cost(&mut SheetStamps::default(), &shape_copies(&target, &shell));
    assert!(steps > 4_000, "the slot's paragraphs: {steps}");
    // Foreign data: its slot is charged by the same function, when the shell has data for it.
    let mut foreign_target = Shape::new(1);
    let mut foreign = ForeignData::default();
    for i in 0..300 {
        foreign.ext.make_mut().vsdx.0.push((Arc::from(format!("k{i}")), Kept::default()));
    }
    foreign_target.foreign = Some(Arc::new(foreign));
    let mut put = ForeignData::default();
    put.ext.make_mut().odf.raw = diacraft_doc::RawAttrs::from_pairs([("a", "1")]);
    let mut shell = Shape::new(1);
    shell.foreign = Some(Arc::new(put));
    let (steps, _) = copy_cost(&mut SheetStamps::default(), &shape_copies(&foreign_target, &shell));
    assert!(steps >= 300, "the entries of the foreign data's slot: {steps}");
    assert_eq!(copy_cost(&mut SheetStamps::default(), &shape_copies(&foreign_target, &Shape::new(1))).0, 1, "and nothing when the shell has none");
}
