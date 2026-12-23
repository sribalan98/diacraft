//! The eight kinds of target of the Snap & Glue dialog, one at a time: a drag with that kind alone on lands on it, and with it off
//! stays where the pointer is. Guides have their test in `snap_dialog.rs`.

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use diacraft_engine::snap::OPTIONS;
use egui::{Key, Pos2, vec2};
use serde_json::{Map, Value, json};

use crate::edit::guides::guides::{bounds, press_and_drag};
use crate::edit::text::editing::{at, edit_window, key, shape_ids};
use crate::files::saving::ctrl;
use crate::support::{Rest, Window, button, move_to, press, run_command};

const CASES: [Case; 7] = [
    Case { option: "ruler", target: (5.0, 6.0), off: (2.0, 2.0), holds: (true, true) },
    Case { option: "grid", target: (5.0, 6.0), off: (3.0, 3.0), holds: (true, true) },
    // The right side of the first rectangle, level with nothing.
    Case { option: "alignment_box", target: (5.0, 6.1), off: (6.0, 0.0), holds: (true, false) },
    // A place of its right side.
    Case { option: "snap_geometry", target: (5.0, 3.15), off: (5.0, 0.0), holds: (true, false) },
    // Its lower right corner.
    Case { option: "snap_vertices", target: (5.0, 3.0), off: (5.0, 4.0), holds: (true, true) },
    // Where its right side crosses the lower side of the second rectangle.
    Case { option: "intersections", target: (5.0, 3.3), off: (4.0, 3.0), holds: (true, true) },
    // The handle in the middle of its right side.
    Case { option: "snap_handles", target: (5.0, 3.5), off: (5.0, 4.0), holds: (true, true) },
];

/// One kind of target: its option, where the target is, how far off it the pointer stops (screen points) and which of x and y the target holds.
struct Case {
    option: &'static str,
    target: P,
    off: (f32, f32),
    holds: (bool, bool),
}

type P = (f64, f64);

/// Every option off but Snap, Glue and `on`.
fn only(w: &mut Window, on: Option<&str>) {
    let options: Map<String, Value> =
        OPTIONS.iter().map(|o| (o.name.to_owned(), json!(matches!(o.name, "snap" | "glue") || Some(o.name) == on))).collect();
    run_command(w, "snap.set", Value::Object(options));
}

/// A window with two rectangles that cross, (3, 3) to (5, 4) and (4, 3.3) to (6, 5), and a grid of a quarter inch at every zoom.
fn crossing() -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    for (a, b) in [((3.0, 3.0), (5.0, 4.0)), ((4.0, 3.3), (6.0, 5.0))] {
        run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [a, b]}));
    }
    let cell = |name: &str, formula: &str| json!({"page": 1, "cell": name, "formula": formula});
    let grid = [cell("XGridDensity", "0"), cell("YGridDensity", "0"), cell("XGridSpacing", "0.25 in"), cell("YGridSpacing", "0.25 in")];
    run_command(&mut w, "sheet.set_cells", json!({"writes": grid}));
    w
}

/// The place on the page under a place on the screen.
fn page_of(w: &Window, spot: Pos2) -> P {
    let (zero, one) = (at(w, 0.0, 0.0), at(w, 1.0, 1.0));
    (f64::from((spot.x - zero.x) / (one.x - zero.x)), f64::from((spot.y - zero.y) / (one.y - zero.y)))
}

fn end_of(w: &Window, id: u32) -> P {
    let doc = w.state().session().document().unwrap();
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), id).unwrap());
    let number = |cell: &str| {
        let found = Resolver::new(doc).resolve(&sheet, &CellAddr::direct(cell));
        found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())).unwrap()
    };
    (number("EndX"), number("EndY"))
}

/// Draws a line with the Line tool from the far corner of the page to `spot`. → where it ends; the line is taken back.
fn line_to(w: &mut Window, spot: Pos2) -> P {
    key(w, Key::Num6, ctrl());
    let from = at(w, 9.1, 1.1);
    move_to(w, from);
    w.rest();
    button(w, from, true);
    move_to(w, spot);
    w.step();
    button(w, spot, false);
    w.rest();
    let end = end_of(w, *shape_ids(w).last().unwrap());
    run_command(w, "edit.undo", json!({}));
    end
}

/// Each of the seven, under a drawing tool: alone on, the line ends on the target; off, where the pointer is.
#[test]
fn each_kind_of_target_alone_holds_the_end_of_a_line_and_off_it_does_not() {
    let mut w = crossing();
    for Case { option, target, off, holds } in CASES {
        let spot = at(&w, target.0, target.1) + vec2(off.0, off.1);
        let raw = page_of(&w, spot);
        only(&mut w, Some(option));
        let end = line_to(&mut w, spot);
        for (held, landed, target, raw) in [(holds.0, end.0, target.0, raw.0), (holds.1, end.1, target.1, raw.1)] {
            let want = if held { target } else { raw };
            assert!((landed - want).abs() < 1.0e-3, "{option} on: {end:?}, the target at {target:?}, the pointer at {raw:?}");
        }
        assert!((raw.0 - target.0).abs() > 1.0e-2, "the pointer is off the target");
        only(&mut w, None);
        let end = line_to(&mut w, spot);
        assert!((end.0 - raw.0).abs() < 1.0e-3 && (end.1 - raw.1).abs() < 1.0e-3, "{option} off: {end:?}, the pointer at {raw:?}");
    }
}

/// The box of the dialog is what turns a kind on and off, and a shape that is moved is pulled by it too: the grid, the ruler and the alignment box, ticked in the dialog one at a time.
#[test]
fn a_box_ticked_in_the_dialog_pulls_a_shape_that_is_moved() {
    let mut w = crossing();
    let second = shape_ids(&w)[1];
    only(&mut w, None);
    let tick = |w: &mut Window, option: &str| {
        run_command(w, "window.snapGlue", json!({"tab": "General"}));
        press(w, &format!("snapglue.option.{option}"));
        press(w, "snapglue.ok");
        w.rest();
    };
    // The second rectangle goes so that its left side comes to 2 points right of x = 3, a line of the grid, a mark of the ruler and the left side of the first rectangle.
    let moved = |w: &mut Window| -> f64 {
        key(w, Key::Num1, ctrl());
        let from = at(w, 5.5, 4.5);
        let to = at(w, 4.5, 6.6) + vec2(2.0, 0.0);
        press_and_drag(w, from, to);
        button(w, to, false);
        w.rest();
        let left = bounds(w, second).0;
        run_command(w, "edit.undo", json!({}));
        left
    };
    for option in ["ruler", "grid", "alignment_box"] {
        let left = moved(&mut w);
        assert!((left - 3.0).abs() > 1.0e-2 && left < 3.1, "{option} off: {left}");
        tick(&mut w, option);
        let left = moved(&mut w);
        assert!((left - 3.0).abs() < 1.0e-6, "{option} on: {left}");
        tick(&mut w, option);
    }
}
