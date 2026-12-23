//! The helpers of the walk that need no drawing; the comparison itself is tested through `drawing.compare` (`integration-tests/crates/engine/it/diff/compare_drawings.rs`).

use super::walk::longest_increasing;

/// The steps the comparisons of names below are held to: plenty for twenty shapes whose names are short.
const STEPS: u64 = 60_000;

#[test]
fn the_run_that_keeps_its_order_is_the_longest_and_the_rest_are_the_ones_put_elsewhere() {
    // Nothing moved: every place is in the run.
    assert_eq!(longest_increasing(&[0, 1, 2, 3]), vec![true; 4]);
    // The last shape was brought to the front: it alone is out of the run.
    assert_eq!(longest_increasing(&[3, 0, 1, 2]), vec![false, true, true, true]);
    // The first was sent to the back.
    assert_eq!(longest_increasing(&[1, 2, 3, 0]), vec![true, true, true, false]);
    // Reversed: one stays.
    assert_eq!(longest_increasing(&[2, 1, 0]).iter().filter(|kept| **kept).count(), 1);
    assert_eq!(longest_increasing(&[]), Vec::<bool>::new());
}

#[test]
fn a_long_list_is_walked_once() {
    let seq: Vec<usize> = (0..100_000).collect();
    assert!(longest_increasing(&seq).iter().all(|kept| *kept));
}

/// A drawing of `n` rectangles in a row, each one inch wide, on the test page.
fn row(n: u32, shift: f64) -> crate::Session {
    use serde_json::json;
    let mut s = crate::Session::with_test_document(crate::snap::blank_drawing()).unwrap_or_else(|e| panic!("{e}"));
    for i in 0..n {
        s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 1.0 + f64::from(i % 8) + shift, "y": 1.0 + f64::from(i / 8)}))
            .unwrap_or_else(|e| panic!("{e}"));
    }
    s
}

#[test]
fn a_walk_that_runs_out_of_steps_stops_and_says_so() {
    let (older, newer) = (row(20, 0.0), row(20, 0.25));
    let (this, other) = (newer.document().unwrap(), older.document().unwrap());
    let request = super::Request::default();
    let whole = super::compare(this, other, ("this", "other"), &request);
    assert!(!whole.cut && whole.total >= 20, "every rectangle was moved: {}", whole.total);
    let cut = super::compare_within(this, other, ("this", "other"), &request, 30);
    assert!(cut.cut, "30 steps are not enough for twenty shapes");
    assert!(!cut.same, "a comparison that stopped has not found the drawings the same");
    assert!(cut.notes.iter().any(|n| n.contains("too large")), "{:?}", cut.notes);
}

#[test]
fn the_same_drawing_is_the_same_and_the_list_is_cut_at_the_limit() {
    let (older, newer) = (row(30, 0.0), row(30, 0.25));
    let (this, other) = (newer.document().unwrap(), older.document().unwrap());
    let same = super::compare(this, this, ("a", "b"), &super::Request::default());
    assert!(same.same && same.total == 0 && same.items.is_empty() && !same.cut);
    let request = super::Request { limit: 5, ..Default::default() };
    let few = super::compare(this, other, ("this", "other"), &request);
    assert_eq!(few.items.len(), 5);
    assert!(few.cut && few.total >= 30, "counts hold every change that was found: {}", few.total);
    let counted: usize = few.counts.iter().map(|(_, n)| *n).sum();
    assert_eq!(counted, few.total);
}

/// Whether the comparison of two rows of twenty rectangles, the newer moved, stops within [`STEPS`] once each drawing is what `drawing` makes of it.
fn stops(drawing: impl Fn(crate::Session) -> diacraft_doc::Document) -> bool {
    let (other, this) = (drawing(row(20, 0.0)), drawing(row(20, 0.25)));
    let answer = super::compare_within(&this, &other, ("this", "other"), &super::Request::default(), STEPS);
    answer.notes.iter().any(|n| n.contains("too large"))
}

/// The drawing with `layers` layers whose names are `length` characters, and every rectangle on all of them.
fn on_layers(mut s: crate::Session, layers: usize, length: usize) -> diacraft_doc::Document {
    use serde_json::json;
    for i in 0..layers {
        s.execute("layer.add", &json!({"page": 1, "name": format!("{i:0>length$}")})).unwrap_or_else(|e| panic!("{e}"));
    }
    let ids: Vec<u32> = s.document().unwrap().pages.iter().flat_map(|p| p.shapes.iter().map(|shape| shape.id)).collect();
    s.execute("layer.assign", &json!({"page": 1, "ids": ids, "layers": (0..layers).collect::<Vec<_>>()})).unwrap_or_else(|e| panic!("{e}"));
    s.document().unwrap().clone()
}

#[test]
fn the_names_of_the_layers_of_a_shape_are_charged_as_long_as_they_are() {
    assert!(!stops(|s| on_layers(s, 200, 4)), "short names are read within the steps");
    assert!(stops(|s| on_layers(s, 200, 255)), "each of twenty shapes reads two hundred names of 255 characters on each side");
}

#[test]
fn a_layer_that_a_shape_lists_many_times_is_one_name() {
    use diacraft_doc::{Cell, CellName, Value};
    let listed_often = |s: crate::Session| {
        let mut doc = on_layers(s, 1, 255);
        for at in 0..20 {
            let shape = crate::draw::shape_mut(&mut doc, 1, &[at]).unwrap();
            let cells = &mut std::sync::Arc::make_mut(&mut shape.sheet).cells;
            cells.insert(CellName::new("LayerMember"), Cell::constant(Value::from_text(&"0;".repeat(1_000))));
        }
        doc
    };
    assert!(!stops(listed_often), "a thousand times one layer is one name of 255 characters, not a thousand of them");
}

#[test]
fn the_names_of_the_styles_and_the_master_of_a_shape_are_charged_as_long_as_they_are() {
    // Every rectangle follows the first style for its line, and is an instance of the first master.
    let named = |style: usize, master: usize| {
        move |s: crate::Session| {
            let mut doc = s.document().unwrap().clone();
            let first = std::sync::Arc::make_mut(doc.styles.get_mut(0).unwrap());
            first.name_u = Some("s".repeat(style).into());
            let id = first.id;
            std::sync::Arc::make_mut(doc.masters.get_mut(0).unwrap()).name_u = Some("m".repeat(master).into());
            for at in 0..20 {
                std::sync::Arc::make_mut(&mut crate::draw::shape_mut(&mut doc, 1, &[at]).unwrap().sheet).links.line = Some(id);
            }
            doc
        }
    };
    assert!(!stops(named(8, 8)), "short names are read within the steps");
    assert!(stops(named(100_000, 8)), "each of twenty shapes reads the name of its style on each side");
    assert!(stops(named(8, 100_000)), "each of twenty shapes reads the name of its master on each side");
}
