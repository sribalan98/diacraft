//! (a person can set the Protection locks):
//! `shape.protection` reads the 25 locks of the `Protection` section of each shape named, and `shape.protect` sets and clears them, in one undo
//! step named "Protection". The catalogue lists the 25 cells, so `sheet.set_cell` can make one on a shape that holds none.

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use diacraft_engine::{EngineError, Session};
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::native_common::Dir;
use crate::{bad_params_msg, blank_session, run, snapshot};

/// The 25 locks: the word a command takes for each and its cell.
const TABLE: &str = include_str!("protection.tsv");

fn rows() -> Vec<diacraft_testkit_base::tsv::Row> {
    let rows = diacraft_testkit_base::tsv::rows(TABLE);
    assert_eq!(rows.len(), 25);
    rows
}

fn steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

/// The value of the cell `cell` of shape `id` of page 1 as it resolves now (its own, its master's, a style's), 0 when nothing holds it.
fn cell(s: &Session, id: u32, cell: &str) -> f64 {
    let d = doc(s);
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}")));
    let res = Resolver::new(d);
    res.resolve(&sheet, &CellAddr::direct(cell)).and_then(|found| found.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
}

/// The locks `shape.protection` says shape `id` has.
fn locks_of(s: &mut Session, id: u32) -> Value {
    let answer = run(s, "shape.protection", json!({"ids": [id]}));
    let shapes = answer["shapes"].as_array().unwrap_or_else(|| panic!("no shapes: {answer}"));
    assert_eq!(shapes.len(), 1, "{answer}");
    assert_eq!(shapes[0]["id"], id, "{answer}");
    shapes[0]["locks"].clone()
}

/// The brief's first test: a shape of a new drawing holds no `Protection` cell, and `sheet.set_cell` makes `LockMoveX` on it, as the ShapeSheet window does.
#[test]
fn sheet_set_cell_makes_lock_move_x_on_a_shape_that_holds_no_protection_cell() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 2.0, 3.0);
    assert_eq!(cell(&s, id, "LockMoveX"), 0.0);
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "LockMoveX", "formula": "1"}));
    assert_eq!(cell(&s, id, "LockMoveX"), 1.0);
    // Every one of the 25 is made the same way.
    for row in rows() {
        let name = row.get("cell");
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": name, "formula": "1"}));
        assert_eq!(cell(&s, id, name), 1.0, "{name}");
    }
}

/// `shape.protection` names all 25 locks of each shape, each true or false.
#[test]
fn shape_protection_reads_all_twenty_five_locks() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 2.0, 3.0);
    let before = snapshot(&s);
    let locks = locks_of(&mut s, id);
    let map = locks.as_object().unwrap_or_else(|| panic!("locks is no object: {locks}"));
    assert_eq!(map.len(), 25, "{locks}");
    for row in rows() {
        let word = row.get("word");
        assert_eq!(locks[word], false, "{word}: {locks}");
    }
    assert_eq!(snapshot(&s), before, "a query changes nothing");
    // A lock is on when its value is not 0, whatever the number.
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "LockHeight", "formula": "4"}));
    assert_eq!(locks_of(&mut s, id)["height"], true);
}

/// The writes: `shape.protect` sets the locks it is given on every shape named, leaves the others, and is one undo step named "Protection"; undo takes it back.
#[test]
fn shape_protect_sets_and_clears_locks_in_one_undo_step() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 2.0, 3.0);
    let b = drop_shape(&mut s, "rectangle", 5.0, 3.0);
    let before = steps(&s);
    let answer = run(&mut s, "shape.protect", json!({"ids": [a, b], "locks": {"width": true, "move_x": true, "theme_fonts": true}}));
    assert_eq!(answer["changed"], 2, "{answer}");
    assert_eq!(steps(&s), before + 1, "one undo step");
    assert_eq!(s.history().and_then(|h| h.next_undo_label()), Some("Protection"));
    for id in [a, b] {
        for row in rows() {
            let (word, name) = (row.get("word"), row.get("cell"));
            let want = if matches!(word, "width" | "move_x" | "theme_fonts") { 1.0 } else { 0.0 };
            assert_eq!(cell(&s, id, name), want, "shape {id}: {name}");
        }
    }
    // Clearing one leaves the others.
    run(&mut s, "shape.protect", json!({"ids": [a], "locks": {"width": false}}));
    assert_eq!((cell(&s, a, "LockWidth"), cell(&s, a, "LockMoveX"), cell(&s, b, "LockWidth")), (0.0, 1.0, 1.0));
    assert_eq!(steps(&s), before + 2);
    // Undo takes back one step at a time.
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(cell(&s, a, "LockWidth"), 1.0);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!((cell(&s, a, "LockWidth"), cell(&s, b, "LockMoveX")), (0.0, 0.0));
    assert_eq!(steps(&s), before);
}

/// A call that asks for what the shapes hold already writes nothing and is no undo step.
#[test]
fn a_call_that_changes_nothing_is_no_undo_step() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 2.0, 3.0);
    let before = snapshot(&s);
    let answer = run(&mut s, "shape.protect", json!({"ids": [id], "locks": {"width": false, "delete": false}}));
    assert_eq!(answer["changed"], 0, "{answer}");
    assert_eq!(snapshot(&s).document, before.document);
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps);
    run(&mut s, "shape.protect", json!({"ids": [id], "locks": {"delete": true}}));
    let steps_now = steps(&s);
    assert_eq!(run(&mut s, "shape.protect", json!({"ids": [id], "locks": {"delete": true}}))["changed"], 0);
    assert_eq!(steps(&s), steps_now);
}

/// A lock the shape takes from its master reads on; clearing it writes a 0 of the shape's own, which outranks the master's 1.
#[test]
fn a_lock_from_the_master_reads_on_and_a_clear_overrides_it() {
    const MASTER: &str = concat!(
        r#"<Shape ID="5" Type="Shape"><Cell N="PinX" V="0.5"/><Cell N="PinY" V="0.25"/><Cell N="Width" V="1"/><Cell N="Height" V="0.5"/>"#,
        r#"<Cell N="LocPinX" V="0.5" F="Width*0.5"/><Cell N="LocPinY" V="0.25" F="Height*0.5"/><Cell N="LockRotate" V="1"/></Shape>"#,
    );
    const SHAPES: &str = r#"<Shape ID="1" Master="2" Type="Shape"><Cell N="PinX" V="3"/><Cell N="PinY" V="1"/></Shape>"#;
    let bytes = VsdxBuilder::new().master(MasterSpec::new(2, "Box").shapes(MASTER)).page(PageSpec::new(1, "P").shapes(SHAPES)).build();
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.write("master-lock.vsdx", &bytes)}));
    assert_eq!(locks_of(&mut s, 1)["rotate"], true, "the master's lock");
    run(&mut s, "shape.protect", json!({"ids": [1], "locks": {"rotate": false}}));
    assert_eq!(locks_of(&mut s, 1)["rotate"], false);
    assert_eq!(cell(&s, 1, "LockRotate"), 0.0);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(locks_of(&mut s, 1)["rotate"], true);
}

/// A lock whose formula is guarded is kept as it is, and the answer names it; the other locks are still written.
#[test]
fn a_guarded_lock_is_kept_and_named() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 2.0, 3.0);
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "LockWidth", "formula": "GUARD(1)"}));
    let answer = run(&mut s, "shape.protect", json!({"ids": [id], "locks": {"width": false, "height": true}}));
    assert_eq!(cell(&s, id, "LockWidth"), 1.0, "the guarded lock is kept");
    assert_eq!(cell(&s, id, "LockHeight"), 1.0);
    assert_eq!(answer["changed"], 1, "{answer}");
    assert_eq!(answer["guarded"], json!([{"id": id, "lock": "width"}]), "{answer}");
}

/// A lock may be named by its cell too, and the words and cells are the only keys: an unknown key, a value that is not true or false, and no lock at all are refused, and nothing
/// changes.
#[test]
fn the_locks_are_named_by_word_or_cell_and_anything_else_is_refused() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 2.0, 3.0);
    run(&mut s, "shape.protect", json!({"ids": [id], "locks": {"LockVtxEdit": true}}));
    assert_eq!(cell(&s, id, "LockVtxEdit"), 1.0);
    let before = snapshot(&s);
    for (params, words) in [
        (json!({"ids": [id], "locks": {"wings": true}}), "wings"),
        (json!({"ids": [id], "locks": {"width": 1}}), "true or false"),
        (json!({"ids": [id], "locks": {}}), "at least one"),
        (json!({"ids": [id]}), "locks"),
        (json!({"ids": [id], "locks": [true]}), "locks"),
        (json!({"locks": {"width": true}}), "ids"),
    ] {
        let e = s.execute("shape.protect", &params).unwrap_err();
        assert!(matches!(e, EngineError::BadParams { .. }), "{params}: {e:?}");
        assert!(bad_params_msg(&e).contains(words), "{params}: {}", bad_params_msg(&e));
        assert_eq!(snapshot(&s), before, "{params}");
    }
    // A shape that is not on the page refuses the whole call.
    assert!(s.execute("shape.protect", &json!({"ids": [id, 999], "locks": {"width": true}})).is_err());
    assert_eq!(snapshot(&s), before);
}

/// The locks a person sets are kept in a VSDX file DiaCraft writes, and read back the same.
#[test]
fn the_locks_survive_a_vsdx_save_and_reopen() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 2.0, 3.0);
    let b = drop_shape(&mut s, "rectangle", 5.0, 3.0);
    run(&mut s, "shape.protect", json!({"ids": [a], "locks": {"width": true, "move_x": true, "select": true, "theme_index": true}}));
    run(&mut s, "shape.protect", json!({"ids": [b], "locks": {"delete": true, "crop": true}}));
    let dir = Dir::new();
    let path = dir.path("locks.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({"path": path}));
    for (id, on) in [(a, &["width", "move_x", "select", "theme_index"][..]), (b, &["delete", "crop"][..])] {
        let locks = locks_of(&mut back, id);
        for row in rows() {
            let word = row.get("word");
            assert_eq!(locks[word], on.contains(&word), "shape {id}: {word}: {locks}");
        }
    }
}
