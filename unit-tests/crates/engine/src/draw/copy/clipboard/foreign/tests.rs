use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::Document;

use crate::draw::arrange::Rect;
use crate::memory::Hold;

use super::super::{Clipboard, Contents};
use super::Foreign;

#[test]
fn a_selection_stands_on_a_copy_only_when_it_names_exactly_the_shapes_the_copy_was_asked_for() {
    let clip = |named: Vec<u32>, foreign: bool| {
        let contents = Contents {
            entries: vec![],
            connects: vec![],
            masters: vec![],
            page: 1,
            bounds: Rect { x0: 0.0, y0: 0.0, x1: 1.0, y1: 1.0 },
            shapes: 0,
            pictures: false,
            named,
            from: Arc::new(Document::empty()),
            foreign: foreign.then(|| Arc::new(Foreign { masters: HashMap::new(), _hold: Hold::new(0) })),
            taken: None,
            links: vec![],
        };
        Clipboard { contents: Arc::new(contents), pastes: 0, last: None, source: None }
    };
    let two = clip(vec![3, 7], false);
    assert!(two.stands_on(&[3, 7]) && two.stands_on(&[7, 3]) && two.stands_on(&[7, 3, 7]), "in any order, with repeats");
    assert!(!two.stands_on(&[3]) && !two.stands_on(&[3, 7, 8]) && !two.stands_on(&[3, 8]) && !two.stands_on(&[]), "no other list");
    assert!(!clip(vec![], false).stands_on(&[]), "nothing is not the originals");
    assert!(!clip(vec![3, 7], true).stands_on(&[3, 7]), "a copy of another drawing has no originals here");
    // The copy that a paste made names the same originals.
    assert!(two.pasted_at((1.0, -1.0)).stands_on(&[3, 7]));
}
