use std::sync::Arc;

use diacraft_doc::{Document, KeptStyle, Master, RawAttrs, RawElement, Shape};

use super::unwritten;
use crate::write::WriteWork;

/// An automatic style that only a shape of a master page names is named: a save from the model that does not write it says so.
#[test]
fn an_automatic_style_that_only_a_shape_of_a_master_page_names_is_told_as_left_out() {
    let mut doc = Document::new_blank();
    // (A style that holds its names and nothing else has nothing to lose, so this one has a parent.)
    let attrs = RawAttrs::from_pairs([("style:parent-style-name", "standard")]);
    let element = Arc::new(RawElement { name: Arc::from("style:style"), attrs, children: Vec::new() });
    doc.ext.make_mut().odf.styles.push(KeptStyle { family: Arc::from("auto:graphic"), name: Arc::from("gr9"), element });
    let mut shape = Shape::new(1);
    shape.ext.make_mut().odf.style_name = Some(Arc::from("gr9"));
    let mut master = Master { id: 1, ..Master::default() };
    master.shapes.push(Arc::new(shape));
    doc.add_master(master).unwrap();
    let mut work = WriteWork { step_cap: u64::MAX, ..WriteWork::default() };
    assert_eq!(unwritten(&doc, &mut work).unwrap(), (0, 1));
}
