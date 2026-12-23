//! **The answer of a drop says the size the shape has**, in paper inches: a drop beyond the range of the scales writes the master's size times the factor, and the answer says
//! that size, the thickness of a one-dimensional figure with it.

use serde_json::json;

use crate::draw::shapes::edit::{doc, id_of, num};
use crate::{blank_session, run};

/// A wall is designed at 1:100: on an unscaled page it is a hundredth of its master, and on a page at its own scale it is the master's.
#[test]
fn the_answer_of_a_wall_drop_says_the_size_the_shape_has() {
    for drawing in [1.0, 100.0] {
        let mut s = blank_session();
        run(&mut s, "page.scale", json!({"paper": 1.0, "drawing": drawing}));
        let r = run(&mut s, "shape.drop", json!({"stencil": "walls-doors-windows", "master": "wall", "page": 1, "x": 4, "y": 4}));
        let (d, id) = (doc(&s), id_of(&r));
        let k = diacraft_engine::draw::units_per_inch(d, 1);
        for (key, cell) in [("height", "Height"), ("width", "Width")] {
            let (said, held) = (r[key].as_f64().unwrap() * k, num(d, id, cell));
            assert!((said - held).abs() < 1.0e-9 * held.abs().max(1.0), "at 1:{drawing}: the answer's {key} is {said}, the cell {cell} holds {held}");
        }
    }
}
