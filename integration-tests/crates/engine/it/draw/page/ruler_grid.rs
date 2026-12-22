//! The page commands behind the Ruler & Grid dialog, `page.ruler_grid_settings`
//! and `page.ruler_grid`. They read and write the page's ten `Ruler & Grid` cells: the grid's kind, minimum spacing and
//! origin and the rulers' subdivisions and zero, each per axis. Lengths are paper inches, as in the other editing commands; the cells hold drawing inches.

use diacraft_doc::{CellAddr, Document, Resolver, SheetRef};
use diacraft_engine::{EngineError, Session};
use serde_json::{Value, json};

use crate::{blank_session, check_session, run, snapshot};

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-9
}

/// The cell `name` of page 1 as it resolves: the number and the unit of the cell that holds it, or `None` when no sheet on the way holds it.
fn cell(d: &Document, name: &str) -> Option<(f64, Option<String>)> {
    let found = Resolver::new(d).resolve(&SheetRef::Page(1), &CellAddr::direct(name))?;
    let held = found.value.cell?;
    Some((held.value.as_ref()?.number()?, held.unit.as_deref().map(str::to_owned)))
}

fn number(d: &Document, name: &str) -> Option<f64> {
    cell(d, name).map(|(n, _)| n)
}

fn doc(s: &Session) -> &Document {
    s.document().expect("a document")
}

fn refused(s: &mut Session, params: Value) -> String {
    let before = snapshot(s);
    match s.execute("page.ruler_grid", &params) {
        Err(EngineError::BadParams { msg, .. }) => {
            assert_eq!(snapshot(s), before, "a refusal leaves the session as it was: {params}");
            msg
        }
        other => panic!("{params} was not refused as bad params: {other:?}"),
    }
}

/// A page that holds none of the cells reads the root's: both grids Fine (8), no spacing, origins 0, both rulers Fine (32), zeros 0;
/// the unit of a new page's `DrawingScale`, fractional inches.
#[test]
fn a_new_page_reads_fine_grids_and_rulers_and_zeros() {
    let mut s = blank_session();
    let got = run(&mut s, "page.ruler_grid_settings", json!({}));
    assert_eq!(got["page"], 1, "{got}");
    assert_eq!(got["unit"], "IN_F", "{got}");
    assert!(near(got["units_per_inch"].as_f64().unwrap(), 1.0), "{got}");
    for axis in ["x", "y"] {
        let a = &got[axis];
        assert_eq!(a["grid"], "fine", "{got}");
        assert_eq!(a["grid_density"], 8.0, "{got}");
        assert_eq!(a["subdivisions"], "fine", "{got}");
        assert_eq!(a["ruler_density"], 32.0, "{got}");
        for length in ["min_spacing", "grid_origin", "ruler_zero"] {
            assert!(near(a[length].as_f64().unwrap(), 0.0), "{axis}.{length}: {got}");
        }
    }
}

/// The brief's vector: the horizontal grid made Fixed with a spacing of 0.5 in writes `XGridDensity` 0 and `XGridSpacing` 0.5 as one undo step, and leaves
/// the vertical grid's cells as they were; undo takes both back.
#[test]
fn a_fixed_horizontal_grid_of_half_an_inch_is_two_cells_in_one_undo_step() {
    let mut s = blank_session();
    let (steps, revision) = (snapshot(&s).undo_steps, s.revision());
    let got = run(&mut s, "page.ruler_grid", json!({"grid_x": "fixed", "min_spacing_x": 0.5}));
    assert_eq!(got["written"], 2, "{got}");
    assert_eq!(got["x"]["grid"], "fixed", "{got}");
    assert!(near(got["x"]["min_spacing"].as_f64().unwrap(), 0.5), "{got}");
    assert_eq!(got["y"]["grid"], "fine", "the vertical grid is left alone: {got}");
    assert_eq!(number(doc(&s), "XGridDensity"), Some(0.0));
    assert_eq!(number(doc(&s), "XGridSpacing"), Some(0.5));
    assert!(number(doc(&s), "YGridDensity").is_none_or(|n| near(n, 8.0)), "the vertical kind is not written");
    let after = snapshot(&s);
    assert_eq!(after.undo_steps, steps + 1, "one undo step for both cells");
    assert_eq!(after.next_undo.as_deref(), Some("Ruler & Grid"));
    assert!(s.revision() > revision);
    check_session(&s).unwrap();
    run(&mut s, "edit.undo", json!({}));
    let read = run(&mut s, "page.ruler_grid_settings", json!({}));
    assert_eq!(read["x"]["grid"], "fine", "{read}");
    assert!(near(read["x"]["min_spacing"].as_f64().unwrap(), 0.0), "{read}");
}

/// The ten cells, each from its own key, in the cell's own words: Fine, Normal, Coarse and Fixed are 8, 4, 2 and 0 for a grid, Fine, Normal
/// and Coarse 32, 16 and 8 for a ruler; the origins and zeros may be negative.
#[test]
fn every_field_writes_its_own_cell() {
    let mut s = blank_session();
    run(
        &mut s,
        "page.ruler_grid",
        json!({
            "grid_x": "coarse", "grid_y": "normal",
            "min_spacing_x": 0.25, "min_spacing_y": 0.125,
            "grid_origin_x": 0.3, "grid_origin_y": -1.5,
            "subdivisions_x": "coarse", "subdivisions_y": "normal",
            "ruler_zero_x": 3.0, "ruler_zero_y": 2.0,
        }),
    );
    let d = doc(&s);
    for (name, want) in [
        ("XGridDensity", 2.0),
        ("YGridDensity", 4.0),
        ("XGridSpacing", 0.25),
        ("YGridSpacing", 0.125),
        ("XGridOrigin", 0.3),
        ("YGridOrigin", -1.5),
        ("XRulerDensity", 8.0),
        ("YRulerDensity", 16.0),
        ("XRulerOrigin", 3.0),
        ("YRulerOrigin", 2.0),
    ] {
        let got = number(d, name);
        assert!(got.is_some_and(|n| near(n, want)), "{name}: {got:?}, want {want}");
    }
    assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Ruler & Grid"));
    let read = run(&mut s, "page.ruler_grid_settings", json!({"page": 1}));
    assert_eq!((read["x"]["grid"].as_str(), read["y"]["grid"].as_str()), (Some("coarse"), Some("normal")), "{read}");
    assert_eq!((read["x"]["subdivisions"].as_str(), read["y"]["subdivisions"].as_str()), (Some("coarse"), Some("normal")), "{read}");
    assert!(near(read["y"]["grid_origin"].as_f64().unwrap(), -1.5), "{read}");
}

/// A value the page holds already writes nothing: no undo step, no new revision, and the answer says no cell was written.
#[test]
fn a_value_the_page_holds_already_writes_nothing() {
    let mut s = blank_session();
    let (before, revision) = (snapshot(&s), s.revision());
    let got = run(&mut s, "page.ruler_grid", json!({"grid_x": "fine", "subdivisions_y": "fine", "ruler_zero_x": 0.0, "min_spacing_y": 0.0}));
    assert_eq!(got["written"], 0, "{got}");
    let after = snapshot(&s);
    assert_eq!(
        (after.document, after.undo_steps, after.redo_steps),
        (before.document, before.undo_steps, before.redo_steps),
        "no undo step and no change"
    );
    assert_eq!(s.revision(), revision);
    // Only what differs is written: the spacing held is left, the kind is written.
    run(&mut s, "page.ruler_grid", json!({"grid_x": "fixed", "min_spacing_x": 0.5}));
    let steps = snapshot(&s).undo_steps;
    let got = run(&mut s, "page.ruler_grid", json!({"grid_x": "normal", "min_spacing_x": 0.5}));
    assert_eq!(got["written"], 1, "{got}");
    assert_eq!(snapshot(&s).undo_steps, steps + 1);
}

/// Out-of-range values are refused in words, and the refusal leaves the session as it was: a word that is no kind, a ruler that would be Fixed (the dialog's list
/// is Fine, Normal and Coarse), a negative or absurd spacing, a fixed grid with no spacing, a place past the drawing's
/// reach, a page that is not there, and nothing to set.
#[test]
fn out_of_range_values_are_refused_in_words() {
    let mut s = blank_session();
    let msg = refused(&mut s, json!({"grid_x": "medium"}));
    assert!(msg.contains("grid_x") && msg.contains("fine, normal, coarse or fixed"), "{msg}");
    let msg = refused(&mut s, json!({"subdivisions_y": "fixed"}));
    assert!(msg.contains("subdivisions_y") && msg.contains("fine, normal or coarse"), "{msg}");
    let msg = refused(&mut s, json!({"min_spacing_x": -0.25}));
    assert!(msg.contains("min_spacing_x") && msg.contains("0 or more"), "{msg}");
    let msg = refused(&mut s, json!({"min_spacing_y": 1.0e9}));
    assert!(msg.contains("min_spacing_y") && msg.contains("too large"), "{msg}");
    let msg = refused(&mut s, json!({"grid_x": "fixed"}));
    assert!(msg.contains("min_spacing_x") && msg.contains("more than 0 for a fixed grid"), "{msg}");
    let msg = refused(&mut s, json!({"grid_y": "fixed", "min_spacing_y": 0}));
    assert!(msg.contains("min_spacing_y") && msg.contains("more than 0 for a fixed grid"), "{msg}");
    let msg = refused(&mut s, json!({"ruler_zero_x": -2.0e9}));
    assert!(msg.contains("ruler_zero_x") && msg.contains("too large"), "{msg}");
    let msg = refused(&mut s, json!({"grid_origin_y": "two"}));
    assert!(msg.contains("grid_origin_y"), "{msg}");
    let msg = refused(&mut s, json!({"page": 77, "grid_x": "fine"}));
    assert!(msg.contains("77"), "{msg}");
    let msg = refused(&mut s, json!({}));
    assert!(msg.contains("give"), "{msg}");
    let msg = refused(&mut s, json!({"grid_z": "fine"}));
    assert!(msg.contains("grid_z"), "{msg}");
}

/// A fixed grid whose spacing the page already holds may change its other cells; a fixed grid with no spacing (from a file) is refused only where a call
/// touches its kind or its spacing.
#[test]
fn a_fixed_grid_with_no_spacing_from_a_file_refuses_only_what_touches_it() {
    let mut s = blank_session();
    run(&mut s, "sheet.set_cells", json!({"writes": [{"page": 1, "cell": "XGridDensity", "formula": "0"}]}));
    let got = run(&mut s, "page.ruler_grid", json!({"ruler_zero_x": 1.0, "grid_origin_x": 0.5}));
    assert_eq!(got["written"], 2, "{got}");
    assert_eq!(got["x"]["grid"], "fixed", "{got}");
    let msg = refused(&mut s, json!({"min_spacing_x": 0.0, "grid_x": "fixed"}));
    assert!(msg.contains("more than 0 for a fixed grid"), "{msg}");
    run(&mut s, "page.ruler_grid", json!({"min_spacing_x": 0.2}));
    assert_eq!(number(doc(&s), "XGridSpacing"), Some(0.2));
}

/// A density no list names reads as Normal (for a ruler's 20), and is kept while a call does not name its field.
#[test]
fn a_density_no_list_names_reads_as_normal_and_is_kept() {
    let mut s = blank_session();
    let w = |cell: &str, formula: &str| json!({"page": 1, "cell": cell, "formula": formula});
    run(&mut s, "sheet.set_cells", json!({"writes": [w("XGridDensity", "10"), w("YRulerDensity", "20"), w("YGridDensity", "0.2")]}));
    let got = run(&mut s, "page.ruler_grid_settings", json!({}));
    assert_eq!(got["x"]["grid"], "normal", "{got}");
    assert_eq!(got["x"]["grid_density"], 10.0, "{got}");
    assert_eq!(got["y"]["subdivisions"], "normal", "{got}");
    assert_eq!(got["y"]["grid"], "fixed", "0.2 rounds to 0, as the grid is drawn: {got}");
    run(&mut s, "page.ruler_grid", json!({"ruler_zero_y": 1.0}));
    assert_eq!(number(doc(&s), "XGridDensity"), Some(10.0));
    assert_eq!(number(doc(&s), "YRulerDensity"), Some(20.0));
}

/// Lengths are paper inches; the cells hold drawing inches, in the drawing's unit: at 1 in to 1 ft, a spacing of 0.25 paper inch is 3 drawing inches, shown as
/// feet, and the settings read it back in paper inches.
#[test]
fn lengths_are_paper_inches_and_the_cells_hold_the_drawings_unit() {
    let mut s = blank_session();
    run(&mut s, "page.scale", json!({"paper": 1, "paper_unit": "in", "drawing": 1, "drawing_unit": "ft"}));
    let read = run(&mut s, "page.ruler_grid_settings", json!({}));
    assert_eq!(read["unit"], "FT", "{read}");
    assert!(near(read["units_per_inch"].as_f64().unwrap(), 12.0), "{read}");
    run(&mut s, "page.ruler_grid", json!({"grid_y": "fixed", "min_spacing_y": 0.25, "ruler_zero_x": 0.5}));
    let (spacing, unit) = cell(doc(&s), "YGridSpacing").unwrap();
    assert!(near(spacing, 3.0), "{spacing}");
    assert_eq!(unit.as_deref(), Some("FT"));
    assert!(near(number(doc(&s), "XRulerOrigin").unwrap(), 6.0));
    let read = run(&mut s, "page.ruler_grid_settings", json!({}));
    assert!(near(read["y"]["min_spacing"].as_f64().unwrap(), 0.25), "{read}");
    assert!(near(read["x"]["ruler_zero"].as_f64().unwrap(), 0.5), "{read}");
}

/// The page named is the one written; a background page has its own cells.
#[test]
fn the_page_named_is_the_one_written() {
    let mut s = blank_session();
    let added = run(&mut s, "page.add", json!({}));
    let second = u32::try_from(added["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "page.ruler_grid", json!({"page": second, "subdivisions_x": "coarse"}));
    let first = run(&mut s, "page.ruler_grid_settings", json!({"page": 1}));
    let other = run(&mut s, "page.ruler_grid_settings", json!({"page": second}));
    assert_eq!(first["x"]["subdivisions"], "fine", "{first}");
    assert_eq!(other["x"]["subdivisions"], "coarse", "{other}");
}
