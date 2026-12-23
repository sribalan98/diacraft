//! Set to Default Size on a page scaled 1:20 and on an ordinary page. A default written as a number is a size on paper and takes the shape's `DropOnPageScale` once; a default a
//! formula already scales takes it no second time.

use serde_json::json;

use super::contract_tests::{RESTORE, blank, drop, run};
use super::effect_tests::{add_row, has_row, set};
use super::testing::declare;
use crate::Session;
use crate::stencil::synthetic::registry::{self, OBSERVED};

fn size(s: &Session, id: u32) -> (f64, f64) {
    let frame = crate::draw::shape_frame(s.document().unwrap(), 1, id).unwrap();
    (frame.width, frame.height)
}

fn same(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6
}

/// A new drawing whose page 1 has the drawing scale 1 : `ratio`.
fn drawing(ratio: u32) -> Session {
    let mut s = blank();
    if ratio != 1 {
        run(&mut s, "page.scale", json!({"page": 1, "paper": 1, "paper_unit": "in", "drawing": ratio, "drawing_unit": "in"}));
    }
    s
}

fn restore(s: &mut Session, id: u32) -> bool {
    run(s, "shape.restore_default_size", json!({"id": id}))["changed"].as_bool().unwrap()
}

/// Makes the shape wider and taller, restores it, and holds it to the size it was dropped at, with no change the second time. `shape.resize` takes inches of paper, and a frame is in the drawing's.
fn goes_back(s: &mut Session, id: u32, ratio: u32, dropped: (f64, f64), what: &str) {
    let k = f64::from(ratio);
    run(s, "shape.resize", json!({"id": id, "x": 1.0, "y": 1.0, "width": dropped.0 / k * 1.25, "height": dropped.1 / k * 1.5}));
    assert!(!same(size(s, id), dropped), "{what}: the resize changed the size");
    assert!(restore(s, id), "{what}");
    assert!(same(size(s, id), dropped), "{what}: dropped {dropped:?}, restored {:?}", size(s, id));
    assert!(!restore(s, id), "{what}: a second run changes nothing");
}

#[test]
fn the_shipped_process_and_decision_go_back_to_their_drop_size_on_a_scaled_and_on_an_ordinary_page() {
    // Process and Decision drop at 1 by 0.75 inch on a US page and hold their default size rows and the hidden Set to Default Size row.
    for (master, width, height) in [("process", 1.0, 0.75), ("decision", 1.0, 0.75)] {
        // The size on paper is what a drop on an ordinary page makes, whatever the catalogue says it is.
        let paper = {
            let mut s = drawing(1);
            let id = drop(&mut s, master, 4.0, 4.0);
            for (section, row) in [("User", "DefaultWidth"), ("User", "DefaultHeight"), ("Actions", "SetDefaultSize")] {
                assert!(has_row(&s, id, section, row), "{master}: {section}.{row}");
            }
            size(&s, id)
        };
        assert!(same(paper, (width, height)), "{master}: {paper:?}");
        let _declared = declare(master, &RESTORE, None);
        for ratio in [1, 20] {
            // A number alone is the size on paper; a formula that reads the factor has the drawing's size already.
            for formula in [false, true] {
                let what = format!("{master} at 1:{ratio}, formula {formula}");
                let mut s = drawing(ratio);
                let id = drop(&mut s, master, 4.0, 4.0);
                let dropped = size(&s, id);
                assert!(same(dropped, (paper.0 * f64::from(ratio), paper.1 * f64::from(ratio))), "{what}: {dropped:?} for {paper:?}");
                for (row, length) in [("DefaultWidth", paper.0), ("DefaultHeight", paper.1)] {
                    let text = if formula { format!("{length} in*IF(DropOnPageScale>0,DropOnPageScale,1)") } else { format!("{length} in") };
                    add_row(&mut s, id, "User", row);
                    set(&mut s, id, &format!("User.{row}.Value"), &text);
                }
                // A row the shape holds disabled is not overridden, whether or not it is also hidden.
                if has_row(&s, id, "Actions", "SetDefaultSize") {
                    set(&mut s, id, "Actions.SetDefaultSize.Disabled", "1");
                    let before = s.revision();
                    let error = s.execute("shape.restore_default_size", &json!({"id": id})).unwrap_err().to_string();
                    assert!(error.contains("disabled"), "{what}: {error}");
                    assert_eq!(s.revision(), before);
                    set(&mut s, id, "Actions.SetDefaultSize.Disabled", "0");
                }
                goes_back(&mut s, id, ratio, dropped, &what);
            }
        }
    }
}

#[test]
fn a_default_the_master_holds_as_a_number_takes_the_drop_scale_once() {
    let _catalogue = registry::install();
    let _declared = declare("syn-reg.observed", &RESTORE, None);
    for ratio in [1, 20] {
        let mut s = drawing(ratio);
        let id = drop(&mut s, OBSERVED, 4.0, 4.0);
        let dropped = size(&s, id);
        goes_back(&mut s, id, ratio, dropped, &format!("inherited default at 1:{ratio}"));
    }
}
