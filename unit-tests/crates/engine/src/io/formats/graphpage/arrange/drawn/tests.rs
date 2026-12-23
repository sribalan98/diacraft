use super::super::*;
use super::*;

use super::super::tests::drawing;

#[test]
fn a_drawing_at_its_margins_leaves_the_fit_nothing_to_carry() {
    let drawing = drawing();
    let drawn = Drawn::default();
    let mut away = drawing.clone();
    let page = draw::page_mut(&mut away, 1).unwrap();
    page.shapes = ShapeList::from_vec(page.shapes.iter().map(|shape| moved(shape, (-7.5, 11.25))).collect());
    let off = |doc: &Document| draw::plan_around(doc, 1, None, None, Some(0.0)).unwrap().unwrap().moved;
    assert!((off(&away).0 - off(&drawing).0 - 7.5).abs() < 1.0e-6);
    to_margins(&mut away, 1, &drawn, 0.0);
    work_out(&mut away, 1).unwrap();
    assert!(off(&away).0.abs() < 1.0e-6 && off(&away).1.abs() < 1.0e-6, "{:?}", off(&away));
}
