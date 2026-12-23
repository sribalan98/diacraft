//! The Protection locks and the container commands (`docs/commands/shapes.md`):
//! what `LockFormat`, `LockDelete`, `LockMoveX` and `LockMoveY` hold of `container.style`, `container.heading`, `swimlane.style`,
//! `swimlane.rotate_label`, `container.disband` and `container.attach_edge`. Lengths are inches.

use diacraft_doc::{Cell, Owner};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::container::container::{add_container, info, members, near, two_in_a_container};
use crate::draw::container::swimlane::{cell_text, codes, ids, made, structure};
use crate::draw::shapes::edit::{doc, drop_shape, num};
use crate::{blank_session, check_session, run, snapshot};

/// What an attach does with a shape a move lock holds.
enum Attached {
    /// It is on the edge, and its pin is here.
    At(f64, f64),
    /// It is refused in words that hold these.
    Refused(&'static str),
}

// ---- helpers ------------------------------------------------------------------------------------------------------------------------------------------------

fn lock(s: &mut Session, id: u32, cell: &str) {
    run(s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": cell, "formula": "1"}));
}

/// The cell `name` as the shape holds it itself.
fn own(s: &Session, id: u32, name: &str) -> Option<Cell> {
    let at = doc(s).find_shape(Owner::Page(1), id).unwrap();
    doc(s).shape(&at).unwrap().sheet.cell(name).cloned()
}

/// The words of a refusal, which changes nothing.
fn refused(s: &mut Session, id: &str, params: &Json) -> String {
    let before = snapshot(s);
    let e = s.execute(id, params).expect_err("the command is refused");
    assert_eq!(snapshot(s), before, "{id}: a refusal changes nothing");
    e.to_string()
}

/// The parts a design drew in the container `id`, by `ID`.
fn drawn(s: &Session, id: u32) -> Vec<u32> {
    let at = doc(s).find_shape(Owner::Page(1), id).unwrap();
    doc(s).shape(&at).unwrap().children.iter().map(|part| part.id).collect()
}

// ---- the lock on the format ---------------------------------------------------------------------------------------------------------------------------------

/// A container's style is no formatting for its lock, whichever of an older style and a design it goes from and to, and the container keeps the lock. A fill is formatting.
#[test]
fn a_container_locked_against_formatting_takes_a_design_and_an_older_style_again_and_no_fill() {
    let (mut s, a, b, c) = two_in_a_container();
    lock(&mut s, c, "LockFormat");
    for style in ["folio-tab", "strip-centre", "folio-tab"] {
        let answer = run(&mut s, "container.style", json!({"ids": [c], "style": style}));
        assert_eq!(answer["styled"], 1, "{style}: {answer}");
        assert_eq!(info(&mut s, &[c])[0]["style"], style);
        assert_eq!(num(doc(&s), c, "LockFormat"), 1.0, "{style}: the container keeps the lock");
        assert_eq!(members(&mut s, c), [a, b], "{style}");
    }
    let words = refused(&mut s, "shape.format", &json!({"ids": [c], "fill": "#FF0000"}));
    assert!(words.contains("locked against formatting"), "{words}");
    assert_eq!(check_session(&s), Ok(()));
}

/// The turn of the lane labels is no formatting for the lock either: held by one lane, by every lane and by the frame.
#[test]
fn lane_labels_turn_with_the_lock_on_the_format_of_a_lane_of_every_lane_or_of_the_frame() {
    for which in ["one lane", "every lane", "the frame"] {
        let (mut s, r) = made("horizontal");
        let lanes = ids(&r["lanes"]);
        let frame = u32::try_from(r["frame"].as_u64().unwrap()).unwrap();
        let locked = match which {
            "one lane" => vec![lanes[0]],
            "every lane" => lanes.clone(),
            _ => vec![frame],
        };
        for id in &locked {
            lock(&mut s, *id, "LockFormat");
        }
        run(&mut s, "swimlane.rotate_label", json!({"ids": [frame]}));
        let now = structure(&mut s);
        for lane in now["lanes"].as_array().unwrap() {
            assert_eq!(lane["heading"], "top", "{which}: {lane}");
        }
        assert!(locked.iter().all(|id| num(doc(&s), *id, "LockFormat") == 1.0), "{which}: the lock stays");
    }
}

/// A style is no formatting for `LockFormat`, on the frame and the lanes and on every other part: it draws what it draws with no lock, which stays on.
#[test]
fn a_structure_locked_against_formatting_takes_a_style_and_keeps_the_lock() {
    let styled = |lock: &str| {
        let (mut s, r) = made("horizontal");
        let one = ["frame", "lane_list", "phase_list"].map(|key| u32::try_from(r[key].as_u64().unwrap()).unwrap());
        let parts: Vec<u32> = one.into_iter().chain(ids(&r["lanes"])).chain(ids(&r["phases"])).collect();
        assert_eq!(parts.len(), 7, "the frame, both lists, two lanes and two phases: {r}");
        let set = |s: &mut Session, to: &str| {
            for id in &parts {
                run(s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "LockFormat", "formula": to}));
            }
        };
        set(&mut s, lock);
        let look = |s: &Session| parts.iter().map(|id| cell_text(doc(s), *id, "FillForegnd")).collect::<Vec<_>>();
        let (before, was) = (snapshot(&s), look(&s));
        assert_eq!(run(&mut s, "swimlane.style", json!({"style": "fill-1"}))["changed"], true, "{lock}");
        assert_ne!(look(&s), was, "{lock}: the look changed");
        assert!(parts.iter().all(|id| cell_text(doc(&s), *id, "LockFormat") == lock), "{lock}: the lock stays as it was");
        assert_eq!((snapshot(&s).undo_steps, s.history().unwrap().next_undo_label()), (before.undo_steps + 1, Some("Apply Style")), "{lock}");
        set(&mut s, "0");
        doc(&s).page(1).unwrap().shapes.clone()
    };
    assert!(styled("1") == styled("0"), "the style draws the same with the lock and without it");
}

// ---- the lock against deletion ------------------------------------------------------------------------------------------------------------------------------

/// A disband of two containers of which one frame is locked against deletion is refused whole, in words that name the frame, and the shapes keep their containers.
#[test]
fn a_disband_that_names_a_frame_locked_against_deletion_is_refused_whole_in_words() {
    let (mut s, a, b, c) = two_in_a_container();
    let other = add_container(&mut s, json!({"x": 4.0, "y": 8.0, "width": 2.0, "height": 1.0, "heading": "Other"}));
    lock(&mut s, c, "LockDelete");
    let words = refused(&mut s, "container.disband", &json!({"ids": [other, c]}));
    assert!(words.contains("locked against deletion") && words.contains("not disbanded"), "{words}");
    assert_eq!(members(&mut s, c), [a, b]);
    run(&mut s, "container.disband", json!({"ids": [other]}));
}

/// A change of the look or of the heading's side draws the parts of a design again. A part locked against deletion refuses it whole, and the side the heading has already is no change.
#[test]
fn a_design_with_a_part_locked_against_deletion_is_not_drawn_again() {
    let (mut s, _a, _b, c) = two_in_a_container();
    run(&mut s, "container.style", json!({"ids": [c], "style": "folio-tab"}));
    let part = drawn(&s, c)[0];
    lock(&mut s, part, "LockDelete");
    for (id, params) in [
        ("container.style", json!({"ids": [c], "style": "strip"})),
        ("container.style", json!({"ids": [c], "style": "elm-ledger"})),
        ("container.heading", json!({"ids": [c], "rotate": true})),
    ] {
        let words = refused(&mut s, id, &params);
        assert!(words.contains("locked against deletion"), "{id} {params}: {words}");
    }
    let side = info(&mut s, &[c])[0]["heading"].clone();
    run(&mut s, "container.heading", json!({"ids": [c], "side": side}));
    run(&mut s, "sheet.set_cell", json!({"id": part, "page": 1, "cell": "LockDelete", "formula": "0"}));
    run(&mut s, "container.style", json!({"ids": [c], "style": "strip"}));
}

// ---- the move locks -----------------------------------------------------------------------------------------------------------------------------------------

/// A container from (2, 2) to (6, 6), and a small shape with its middle at `(x, y)` that the lock `cell` holds, attached to `edge`.
fn attach(cell: &str, edge: &str, (x, y): (f64, f64), want: &Attached) {
    let what = format!("{cell}, the {edge} edge, from ({x}, {y})");
    let mut s = blank_session();
    let c = add_container(&mut s, json!({"x": 4.0, "y": 4.0, "width": 4.0, "height": 4.0}));
    // It keeps its size when a shape is dropped inside it.
    run(&mut s, "container.auto_resize", json!({"ids": [c], "mode": "none"}));
    let id = drop_shape(&mut s, "rectangle", x, y);
    // A pin a formula holds: a cell on the locked axis is not written, so the formula stays.
    let pin = if cell == "LockMoveX" { "PinX" } else { "PinY" };
    let place = if cell == "LockMoveX" { x } else { y };
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": pin, "formula": format!("{place} in+0 in")}));
    lock(&mut s, id, cell);
    let held = own(&s, id, pin);
    let params = json!({"id": id, "container": c, "edge": edge});
    match want {
        Attached::At(to_x, to_y) => {
            let answer = run(&mut s, "container.attach_edge", params);
            let now = (num(doc(&s), id, "PinX"), num(doc(&s), id, "PinY"));
            assert!(near(now.0, *to_x) && near(now.1, *to_y), "{what}: it is at {now:?}: {answer}");
            assert_eq!(own(&s, id, pin), held, "{what}: the cell on the locked axis is not written");
            let code = 7 + u32::try_from(["left", "right", "top", "bottom"].iter().position(|e| *e == edge).unwrap()).unwrap();
            assert_eq!(codes(doc(&s), id).get(&code), Some(&vec![c]), "{what}: it is attached: {:?}", codes(doc(&s), id));
            let went = !(near(now.0, x) && near(now.1, y));
            assert_eq!(answer["moved"], if went { json!([id]) } else { json!([]) }, "{what}: {answer}");
            // The answer names the shape where the lock kept it off the place asked for.
            let on_edge = [(now.0, 2.0), (now.0, 6.0), (now.1, 6.0), (now.1, 2.0)][usize::try_from(code - 7).unwrap()];
            let within = (2.0..=6.0).contains(&now.0) && (2.0..=6.0).contains(&now.1);
            let kept_off = !near(on_edge.0, on_edge.1) || !within;
            assert_eq!(answer.get("says").is_some(), kept_off, "{what}: {answer}");
        }
        Attached::Refused(words) => {
            let said = refused(&mut s, "container.attach_edge", &params);
            assert!(said.contains(cell) && said.contains(words) && said.contains("not attached"), "{what}: {said}");
        }
    }
    assert_eq!(check_session(&s), Ok(()), "{what}");
}

/// A shape that `LockMoveX` holds is attached and keeps its horizontal place when it is at the edge, or within the box along the edge, and else refused.
#[test]
fn a_shape_locked_left_and_right_is_attached_to_an_edge_it_is_at_and_keeps_its_place() {
    use Attached::{At, Refused};
    attach("LockMoveX", "left", (2.05, 4.0), &At(2.05, 4.0));
    attach("LockMoveX", "left", (1.95, 4.0), &At(1.95, 4.0));
    attach("LockMoveX", "right", (6.0, 4.0), &At(6.0, 4.0));
    attach("LockMoveX", "left", (2.75, 4.0), &Refused("away from the left edge"));
    attach("LockMoveX", "right", (3.0, 4.0), &Refused("away from the right edge"));
    // The free axis goes to the edge.
    attach("LockMoveX", "top", (3.0, 5.0), &At(3.0, 6.0));
    attach("LockMoveX", "bottom", (3.0, 5.0), &At(3.0, 2.0));
    // Along the edge, past the end of the box.
    attach("LockMoveX", "top", (6.05, 5.0), &At(6.05, 6.0));
    attach("LockMoveX", "top", (6.75, 5.0), &Refused("past the end of the top edge"));
}

/// The same for `LockMoveY`, with the axes changed over.
#[test]
fn a_shape_locked_up_and_down_is_attached_to_an_edge_it_is_at_and_keeps_its_place() {
    use Attached::{At, Refused};
    attach("LockMoveY", "bottom", (4.0, 2.05), &At(4.0, 2.05));
    attach("LockMoveY", "top", (4.0, 6.05), &At(4.0, 6.05));
    attach("LockMoveY", "top", (4.0, 5.25), &Refused("away from the top edge"));
    attach("LockMoveY", "bottom", (4.0, 2.75), &Refused("away from the bottom edge"));
    attach("LockMoveY", "left", (3.0, 5.0), &At(2.0, 5.0));
    attach("LockMoveY", "right", (3.0, 5.0), &At(6.0, 5.0));
    attach("LockMoveY", "left", (3.0, 6.05), &At(2.0, 6.05));
    attach("LockMoveY", "left", (3.0, 1.25), &Refused("past the end of the left edge"));
}

/// An attach names one shape: another shape on the container's edge that a lock keeps a little off it stays where it is.
#[test]
fn a_shape_attached_to_an_edge_leaves_the_other_shapes_on_the_edges_where_they_are() {
    let mut s = blank_session();
    let c = add_container(&mut s, json!({"x": 4.0, "y": 4.0, "width": 4.0, "height": 4.0}));
    // It keeps its size when a shape is dropped inside it.
    run(&mut s, "container.auto_resize", json!({"ids": [c], "mode": "none"}));
    let first = drop_shape(&mut s, "rectangle", 2.05, 4.0);
    lock(&mut s, first, "LockMoveX");
    run(&mut s, "container.attach_edge", json!({"id": first, "container": c, "edge": "left"}));
    let second = drop_shape(&mut s, "rectangle", 4.0, 5.0);
    let answer = run(&mut s, "container.attach_edge", json!({"id": second, "container": c, "edge": "top"}));
    assert_eq!(answer["moved"], json!([second]), "{answer}");
    assert!(near(num(doc(&s), first, "PinX"), 2.05), "the first is at {}", num(doc(&s), first, "PinX"));
}
