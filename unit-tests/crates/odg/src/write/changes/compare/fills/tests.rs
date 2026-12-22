use super::super::*;
use crate::write::changes::compare::fills::MOST_STYLE_STEPS;
use crate::write::changes::compare::tests::*;
use diacraft_doc::{Cell, Document};
use std::sync::Arc;

/// A style sheet `id` holding `cells`, whose line link is `line` and fill link `fill`.
fn style(id: u32, line: Option<u32>, fill: Option<u32>, cells: &[(&str, f64)]) -> Arc<diacraft_doc::Style> {
    let cells: Vec<(&str, Cell)> = cells.iter().map(|(n, v)| (*n, number(*v))).collect();
    let mut sheet = sheet(&cells);
    sheet.links.line = line;
    sheet.links.fill = fill;
    Arc::new(diacraft_doc::Style { id, sheet: Arc::new(sheet), ..diacraft_doc::Style::default() })
}

#[test]
fn a_line_cell_is_found_through_the_line_links_and_a_fill_cell_through_the_fill_links() {
    let mut document = Document::empty();
    for s in [
        style(0, None, None, &[("LineWeight", 0.01), ("FillPattern", 1.0)]),
        style(5, Some(6), Some(7), &[]),
        style(6, Some(0), Some(0), &[("LineWeight", 0.03)]),
        style(7, Some(0), Some(0), &[("FillPattern", 2.0)]),
        style(8, Some(9), Some(9), &[]),
        style(9, Some(8), Some(8), &[]),
    ] {
        document.styles.push(s);
    }
    let fills = Fills::new(&document);
    let mut on = sheet(&[]);
    on.links.line = Some(5);
    on.links.fill = Some(5);
    let mut steps = 0u64;
    // The weight is the line chain's (5, then 6), the pattern the fill chain's (5, then 7): the two chains are not one.
    assert_eq!(fills.line_number(&on, "LineWeight", &mut steps), Some(0.03));
    assert_eq!(fills.number(&on, "FillPattern", &mut steps), Some(2.0));
    assert_eq!(fills.line_number(&on, "FillPattern", &mut steps), Some(1.0), "the root holds it, at the end of the line chain");
    assert_eq!(fills.number(&on, "LineWeight", &mut steps), Some(0.01), "and the weight at the end of the fill chain");
    // No sheet in the chain holds it; the root is where a chain ends; a link to no sheet ends it.
    assert_eq!(fills.line_number(&on, "BeginArrow", &mut steps), None);
    let mut unlinked = sheet(&[]);
    unlinked.links.line = Some(99);
    assert_eq!(fills.line_number(&unlinked, "LineWeight", &mut steps), None);
    // No link is the root's.
    assert_eq!(fills.line_number(&sheet(&[]), "LineWeight", &mut steps), Some(0.01));
    // A chain that goes round is followed to the cap, and no further.
    let mut round = sheet(&[]);
    round.links.line = Some(8);
    let mut counted = 0u64;
    assert_eq!(fills.line_number(&round, "LineWeight", &mut counted), None);
    assert_eq!(counted, MOST_STYLE_STEPS as u64);
}

#[test]
fn a_palette_index_is_the_colour_the_document_names_by_it() {
    let document = Document::empty();
    let fills = Fills::new(&document);
    let named = fills.palette(0);
    assert!(named.is_some(), "the fixed palette names index 0");
    // The schema's colour is `#` and six hexadecimal digits (`Rgba::hex` gives the six, in capitals, and no hash): the palette hands the writer what it writes.
    let colour = document.color(0).unwrap();
    assert_eq!(named, Some(format!("#{:02x}{:02x}{:02x}", colour.r, colour.g, colour.b)));
    assert!(named.as_deref().is_some_and(|n| n.len() == 7 && n.starts_with('#')));
    assert_eq!(fills.palette(1_000_000), None, "an index no table holds");
}
