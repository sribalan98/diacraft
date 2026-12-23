use diacraft_doc::Page;

use super::*;

/// A drawing with style sheets of the `ID`s `styles` and a page of each of `backgrounds`.
fn drawing(styles: &[u32], backgrounds: &[bool]) -> Document {
    let mut doc = Document::empty();
    doc.styles = SharedVec::from_vec(
        styles.iter().map(|id| Arc::new(Style { id: *id, name: Some(Arc::from(format!("S{id}"))), ..Style::default() })).collect(),
    );
    for (at, background) in backgrounds.iter().enumerate() {
        let id = u32::try_from(at).unwrap();
        doc.pages.push(Arc::new(Page { background: *background, ..Page::new(id, &format!("p{id}")) }));
    }
    doc
}

fn style_ids(doc: &Document) -> Vec<u32> {
    doc.styles.iter().map(|style| style.id).collect()
}

#[test]
fn a_drawing_with_its_root_first_and_its_backgrounds_last_is_in_the_form_of_a_file() {
    assert!(file_form(&drawing(&[0, 1, 7], &[false, true])).is_none());
    assert!(file_form(&drawing(&[0], &[])).is_none());
}

#[test]
fn a_drawing_with_no_style_sheet_is_given_a_root_that_states_what_the_program_assumes_of_text() {
    let formed = file_form(&drawing(&[], &[false])).unwrap();
    assert_eq!(style_ids(&formed), [0]);
    let root = formed.styles.get(0).unwrap();
    assert_eq!((root.name.as_deref(), root.name_u.as_deref()), (Some("No Style"), Some("No Style")));
    assert!(diacraft_doc::root_text::missing(root, Scope::Whole).is_empty());
    assert!(
        root.sheet.cell("LineWeight").is_none() && root.sheet.cell("FillForegnd").is_none(),
        "a look the drawing does not state is not stated for it"
    );
    // The same drawing gives the same root: a second save finds no edit.
    assert_eq!(file_form(&drawing(&[], &[false])).unwrap().styles.get(0), Some(root));
}

#[test]
fn a_list_without_a_root_or_with_its_root_further_on_has_it_first_and_keeps_the_order_of_the_others() {
    let gained = file_form(&drawing(&[4, 2, 9], &[false])).unwrap();
    assert_eq!(style_ids(&gained), [0, 4, 2, 9]);
    let moved = file_form(&drawing(&[4, 0, 9], &[false])).unwrap();
    assert_eq!(style_ids(&moved), [0, 4, 9]);
    assert_eq!(moved.styles.get(0).unwrap().name.as_deref(), Some("S0"), "the root is the drawing's own");
}

#[test]
fn the_pages_are_put_in_order_whether_or_not_the_root_is_there() {
    let order = |doc: &Document| doc.pages.iter().map(|page| page.id).collect::<Vec<_>>();
    assert_eq!(order(&file_form(&drawing(&[0], &[true, false])).unwrap()), [1, 0]);
    let both = file_form(&drawing(&[], &[true, false])).unwrap();
    assert_eq!((order(&both), style_ids(&both)), (vec![1, 0], vec![0]));
}
