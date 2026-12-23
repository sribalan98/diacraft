//! Repeated presses of an arrow key with the Snap switch on: each press goes strictly ahead, also from a place the selection is already on. The
//! drawing is a new metric one, with the grid and the ruler on (the defaults), a rectangle whose pin is at 67.5 by 220 mm, and the zoom of the window.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::{blank_session, run};

/// 96 screen points to a paper inch at 100% zoom, as the window counts them.
const POINTS_PER_INCH: f64 = 96.0;

const MM: f64 = 1.0 / 25.4;

/// A new metric drawing with a `w` by `h` mm rectangle whose pin is at (`x`, `y`) mm; → the session and the shape's id.
fn drawing(w: f64, h: f64, x: f64, y: f64) -> (Session, u32) {
    let mut s = blank_session();
    run(&mut s, "file.new", json!({"units": "metric"}));
    let (x0, y0) = ((x - w / 2.0) * MM, (y - h / 2.0) * MM);
    let out = run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[x0, y0], [x0 + w * MM, y0 + h * MM]]}));
    let id = u32::try_from(out["id"].as_u64().or_else(|| out["ids"][0].as_u64()).unwrap()).unwrap();
    (s, id)
}

/// The pin in mm.
fn pin(s: &Session, id: u32) -> (f64, f64) {
    let b = diacraft_engine::snap::box_of(s.document().unwrap(), 1, &[id]).unwrap();
    ((b.x0 + b.x1) / 2.0 / MM, (b.y0 + b.y1) / 2.0 / MM)
}

/// One press of an arrow key, as the window sends it: `dx` and `dy` give the direction, and the tick is the ruler's at the zoom.
fn press(s: &mut Session, id: u32, (dx, dy): (f64, f64), zoom: f64, scaling: f64) -> Value {
    let tick = 0.125;
    run(
        s,
        "shape.move",
        json!({"ids": [id], "dx": dx * tick, "dy": dy * tick, "page": 1, "keys": true,
               "snap": {"zoom": zoom * POINTS_PER_INCH, "scaling": scaling, "nudge": {"tick": tick}}}),
    )
}

#[test]
fn every_press_moves_the_shape_on_at_44_and_100_percent_zoom() {
    let mut failures = Vec::new();
    for zoom in [0.44, 1.0] {
        for scaling in [1.0, 1.25, 1.5] {
            for w in [10.0, 20.0, 25.0, 30.0] {
                let (mut s, id) = drawing(w, 20.0, 67.5, 220.0);
                let mut seen = vec![pin(&s, id)];
                for dir in [(1.0, 0.0), (1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, -1.0), (0.0, -1.0)] {
                    press(&mut s, id, dir, zoom, scaling);
                    seen.push(pin(&s, id));
                }
                for (i, pair) in seen.windows(2).enumerate() {
                    let (before, after) = (pair[0], pair[1]);
                    let moved = if i < 3 { after.0 - before.0 } else { before.1 - after.1 };
                    if moved <= 1.0e-3 {
                        failures.push(format!("zoom {zoom} scaling {scaling} w {w}: press {i} moved {moved} mm; pins {seen:?}"));
                        break;
                    }
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A side that is a rounding distance (under a millionth of an inch) from a grid line is on it, as a file with rounded numbers puts it: the press goes to the next
/// place, not the rounding amount to the line it is on already (which would be an undo step that shows nothing).
#[test]
fn a_press_from_a_rounding_distance_off_a_line_goes_to_the_next_place() {
    for (dir, off) in [((1.0, 0.0), (-4.0e-7, 0.0)), ((0.0, -1.0), (0.0, 4.0e-7))] {
        let (mut s, id) = drawing(20.0, 20.0, 67.5, 220.0);
        // Onto the grid, then a rounding distance short of the line it came to.
        press(&mut s, id, dir, 0.44, 1.0);
        run(&mut s, "shape.move", json!({"ids": [id], "dx": off.0, "dy": off.1, "page": 1}));
        let before = pin(&s, id);
        press(&mut s, id, dir, 0.44, 1.0);
        let after = pin(&s, id);
        let moved = if dir.0 > 0.0 { after.0 - before.0 } else { before.1 - after.1 };
        assert!(moved > 1.0, "{dir:?}: the press moved {moved} mm, from {before:?} to {after:?}");
    }
}

/// The window sends a drawn or dropped shape's places rounded to a millionth of an inch, so on a metric page a side that snapped to a grid line stands a rounding
/// distance off it (the bottom of a shape at 210 mm, 8.267716... in, is sent as 8.267717): the first press toward the line goes on to the next place.
#[test]
fn the_first_press_down_moves_a_rectangle_drawn_as_the_window_sends_it() {
    let mut s = blank_session();
    run(&mut s, "file.new", json!({"units": "metric"}));
    let sent = |mm: f64| (mm * MM * 1.0e6).round() / 1.0e6;
    let points = [[sent(57.5), sent(210.0)], [sent(77.5), sent(230.0)]];
    let out = run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": points}));
    let id = u32::try_from(out["id"].as_u64().unwrap()).unwrap();
    let before = pin(&s, id);
    press(&mut s, id, (0.0, -1.0), 0.44, 1.0);
    let moved = before.1 - pin(&s, id).1;
    assert!(moved > 1.0, "the press moved {moved} mm");
}
