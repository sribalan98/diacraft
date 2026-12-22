//! Crow's Foot Database Notation: the eight masters, the line end each cardinality word gives at either end, the defaults of a new relationship, the identifying
//! pattern, the entity that grows with its attribute lines and is resized by its width, the header band that follows the theme, the Quick Shapes, the search words and the template.
//! The catalogue's invariants and the five per-stencil checks (`integration-tests/crates/engine/it/stencil/families/stencils2_crows_foot.rs`) run on every master beside these.

use diacraft_doc::{CellAddr, Document, FormulaSlot, Owner, Resolver, SheetRef};
use serde_json::{Value, json};

use super::{MASTERS, end_number};
use crate::Session;
use crate::stencil::MasterSpec;

// ---- what the design lists -----------------------------------------------------------------------------------------------------------

/// The four cardinality words and the line end each gives (the table: exactly one 25, zero or one 30, one or many 28, zero or many 29).
const WORDS: [(&str, f64); 4] = [("Exactly one", 25.0), ("Zero or one", 30.0), ("One or many", 28.0), ("Zero or many", 29.0)];

// ---- the Quick Shapes, the search --------------------------------------------------------------------------------------------------------

// ---- what the ends look like -------------------------------------------------------------------------------------------------------------

const PPI: f64 = 200.0;

fn master(id: &str) -> &'static MasterSpec {
    MASTERS.iter().find(|m| m.id == id).unwrap_or_else(|| panic!("no master {id}"))
}

fn session() -> Session {
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s
}

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

/// Drops a master of the session's drawing at (x, y): its `ID`.
fn put(s: &mut Session, id: &str, (x, y): (f64, f64)) -> u32 {
    let dropped = run(s, "shape.drop", json!({ "master": id, "page": 1, "x": x, "y": y }));
    u32::try_from(dropped["id"].as_u64().unwrap()).unwrap()
}

/// What a cell of the shape `id` reads, through its master.
fn number(doc: &Document, id: u32, cell: &str) -> f64 {
    let at = doc.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), &CellAddr::direct(cell)).unwrap_or_else(|| panic!("no cell {cell}"));
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or_else(|| panic!("no number in {cell} of shape {id}"))
}

fn ends_of(s: &Session, id: u32) -> (f64, f64, f64) {
    let doc = s.document().unwrap();
    (number(doc, id, "BeginArrow"), number(doc, id, "EndArrow"), number(doc, id, "LinePattern"))
}

fn set(s: &mut Session, id: u32, row: &str, value: &str) {
    run(s, "shapedata.set", json!({ "id": id, "row": row, "value": value }));
}

// ---- the catalogue --------------------------------------------------------------------------------------------------------------------

// ---- the line ends ---------------------------------------------------------------------------------------------------------------------

#[test]
fn end_number_gives_the_four_words_their_numbers_and_every_other_text_none() {
    for (word, number) in WORDS {
        assert_eq!(f64::from(end_number(word)), number, "{word}");
    }
    // The enum, the list the Shape Data holds and the table of this test are the same four words, in the same order.
    assert_eq!(super::Cardinality::ALL.map(super::Cardinality::word), WORDS.map(|(word, _)| word));
    assert_eq!(super::Cardinality::ALL.map(super::Cardinality::word).join(";"), super::CARDINALITIES);
    for other in ["", "None", "exactly one", "Exactly  one", "Many", "Zero or more", "Exactly one ", "0", &"x".repeat(40_000)] {
        assert_eq!(end_number(other), 0, "`{}` draws no mark", other.chars().take(20).collect::<String>());
    }
}

#[test]
fn each_cardinality_word_gives_its_line_end_at_either_end() {
    // The four numbers, at the begin and at the end, and the other end and the pattern stay as they were.
    for (word, number) in WORDS {
        let mut s = session();
        let line = put(&mut s, "crows-foot.relationship", (5.0, 5.0));
        let (begin, end, pattern) = ends_of(&s, line);
        assert_eq!((begin, end, pattern), (29.0, 25.0, 1.0), "a new relationship");
        set(&mut s, line, "BeginCardinality", word);
        assert_eq!(ends_of(&s, line), (number, end, pattern), "{word} at the begin");
        let mut s = session();
        let line = put(&mut s, "crows-foot.relationship", (5.0, 5.0));
        set(&mut s, line, "EndCardinality", word);
        assert_eq!(ends_of(&s, line), (begin, number, pattern), "{word} at the end");
    }
    // One or many at the begin and Zero or one at the end are 28 and 30.
    let mut s = session();
    let line = put(&mut s, "crows-foot.relationship", (5.0, 5.0));
    set(&mut s, line, "BeginCardinality", "One or many");
    set(&mut s, line, "EndCardinality", "Zero or one");
    assert_eq!(ends_of(&s, line), (28.0, 30.0, 1.0));
    // One undo takes the last word back, and the end is the one before it.
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(ends_of(&s, line), (28.0, 25.0, 1.0));
}

#[test]
fn a_cardinality_that_matches_no_word_draws_no_end_and_a_huge_one_is_bounded() {
    // The Shape Data window refuses a text that is no item of the list, in words. A file or a formula can still hold one: the fixed list set to text no item matches shows no variant,
    // here no mark, and a value of 32,768 characters is a bounded text.
    let mut s = session();
    let line = put(&mut s, "crows-foot.relationship", (5.0, 5.0));
    let refused = s.execute("shapedata.set", &json!({ "id": line, "row": "BeginCardinality", "value": "Many" })).unwrap_err().to_string();
    assert!(refused.contains("is not one of the items of this list"), "{refused}");
    assert_eq!(ends_of(&s, line), (29.0, 25.0, 1.0), "the refusal changed nothing");
    run(&mut s, "sheet.set_cell", json!({ "id": line, "cell": "Prop.BeginCardinality", "formula": "\"Many\"" }));
    assert_eq!(ends_of(&s, line), (0.0, 25.0, 1.0), "no word, no mark, and the other end is as it was");
    let huge = format!("\"{}\"", "Zero or many".repeat(2_731));
    let wrote = s.execute("sheet.set_cell", &json!({ "id": line, "cell": "Prop.EndCardinality", "formula": huge }));
    if wrote.is_ok() {
        assert_eq!(ends_of(&s, line).1, 0.0, "a text that only holds a word is no word");
    }
    let doc = s.document().unwrap();
    let view = diacraft_render::View::fit_page(doc, 1, 50.0).unwrap();
    let mut renderer = diacraft_render::Renderer::new();
    renderer.set_paper(None);
    let frame = renderer.render(doc, 1, &view);
    assert!(frame.skipped.is_empty(), "{:?}", frame.skipped);
}

#[test]
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the line-end numbers are whole numbers from 0 to 30")]
fn a_new_relationship_has_zero_or_many_at_the_begin_and_exactly_one_at_the_end() {
    // The defaults 29 and 25, solid; the three shortcuts differ only in the words they start with; the note link has no ends and is dashed.
    let expected = [
        ("crows-foot.relationship", (29.0, 25.0, 1.0), ("Zero or many", "Exactly one")),
        ("crows-foot.one-to-one", (25.0, 25.0, 1.0), ("Exactly one", "Exactly one")),
        ("crows-foot.one-to-many", (25.0, 29.0, 1.0), ("Exactly one", "Zero or many")),
        ("crows-foot.many-to-many", (29.0, 29.0, 1.0), ("Zero or many", "Zero or many")),
    ];
    for (id, ends, (begin, end)) in expected {
        let mut s = session();
        let line = put(&mut s, id, (5.0, 5.0));
        assert_eq!(ends_of(&s, line), ends, "{id}");
        let fields = run(&mut s, "shapedata.list", json!({ "id": line }));
        let value = |row: &str| fields["fields"].as_array().unwrap().iter().find(|f| f["row"] == row).map(|f| f["value"].clone());
        assert_eq!(
            (value("BeginCardinality"), value("EndCardinality")),
            (Some(json!(begin)), Some(json!(end))),
            "{id}: the Shape Data says the words"
        );
        assert_eq!(value("Identifying"), Some(json!("1")), "{id}: identifying until a person says otherwise");
        // The master says the same numbers to a window that draws its tile.
        assert_eq!(master(id).look().map(|l| l.numbers()), Some((ends.0 as u8, ends.1 as u8, 1)), "{id}: the master's own numbers");
    }
    let mut s = session();
    let link = put(&mut s, "crows-foot.note-link", (5.0, 5.0));
    assert_eq!(ends_of(&s, link), (0.0, 0.0, 2.0), "a note link has no ends and is dashed");
}

#[test]
fn a_non_identifying_relationship_is_dashed() {
    // `Identifying` true is a solid line and false a dashed one; the cell is a formula of the Shape Data, so the Shape Data window changes it.
    let mut s = session();
    let line = put(&mut s, "crows-foot.relationship", (5.0, 5.0));
    assert_eq!(number(s.document().unwrap(), line, "LinePattern"), 1.0);
    set(&mut s, line, "Identifying", "0");
    assert_eq!(number(s.document().unwrap(), line, "LinePattern"), 2.0, "dashed");
    set(&mut s, line, "Identifying", "1");
    assert_eq!(number(s.document().unwrap(), line, "LinePattern"), 1.0, "solid again");
    // The master holds the formula, and the ends are not touched by it.
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), line).unwrap();
    let master = doc.master(doc.shape(&at).unwrap().master.unwrap()).unwrap();
    let cell = master.shapes.get(0).unwrap().sheet.cell("LinePattern").unwrap().clone();
    assert!(matches!(&cell.formula, FormulaSlot::Local(f) if f.source.contains("Prop.Identifying")), "{:?}", cell.formula);
    assert_eq!(ends_of(&s, line), (29.0, 25.0, 1.0));
}

#[test]
fn the_masters_hold_their_ends_as_formulas_of_the_shape_data_and_the_instance_holds_none() {
    // The marks are the line's own begin and end ends. A formula of the Shape Data on the master, so an instance inherits it and an edit of the data moves it; the instance holds only
    // what differs (its Shape Data row and what a recalculation writes for it).
    let mut s = session();
    let line = put(&mut s, "crows-foot.relationship", (5.0, 5.0));
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), line).unwrap();
    let instance = doc.shape(&at).unwrap();
    assert!(instance.sheet.cell("EndArrow").is_none() && instance.sheet.cell("BeginArrow").is_none(), "the ends are the master's");
    let master = doc.master(instance.master.unwrap()).unwrap().shapes.get(0).unwrap().clone();
    for (cell, row, value) in [("BeginArrow", "BeginCardinality", "29"), ("EndArrow", "EndCardinality", "25")] {
        let c = master.sheet.cell(cell).unwrap();
        assert!(
            matches!(&c.formula, FormulaSlot::Local(f) if f.source.contains(&format!("Prop.{row}")) && f.source.contains("STRSAME")),
            "{cell}: {:?}",
            c.formula
        );
        assert_eq!(c.value.as_ref().map(|v| v.text().to_owned()).as_deref(), Some(value), "{cell}: the cached value is what the formula gives");
    }
    // The route is right-angled, as a relationship between two tables is.
    assert_eq!(number(doc, line, "ShapeRouteStyle"), 1.0);
}

#[test]
fn a_changed_cardinality_survives_a_save_and_reopen_in_each_format() {
    // The words are Shape Data and the numbers are the cells a recalculation wrote for the instance: both come back, and the line is drawn with the same ends.
    for ext in ["vsdx", "diacraft"] {
        let dir = crate::stencil::flowchart_tests::Dir::new();
        let mut s = session();
        let line = put(&mut s, "crows-foot.relationship", (5.0, 5.0));
        set(&mut s, line, "BeginCardinality", "One or many");
        set(&mut s, line, "EndCardinality", "Zero or one");
        set(&mut s, line, "Identifying", "0");
        let path = dir.path(&format!("x.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut again = Session::new();
        run(&mut again, "file.open", json!({ "path": path }));
        assert_eq!(ends_of(&again, line), (28.0, 30.0, 2.0), "{ext}");
        // And an edit of the reopened drawing still moves them: the formulas came back with the master.
        set(&mut again, line, "EndCardinality", "One or many");
        assert_eq!(ends_of(&again, line), (28.0, 28.0, 2.0), "{ext}: the ends follow the words after a reopen");
    }
}

// ---- the entity -------------------------------------------------------------------------------------------------------------------------

// ---- the note and the lines -------------------------------------------------------------------------------------------------------------

#[test]
fn the_note_is_the_kits_dog_eared_note_and_the_note_link_is_a_straight_dash_with_no_ends() {
    let note = master("crows-foot.note");
    assert!(!note.is_connector() && !note.is_group());
    let mut s = session();
    let id = put(&mut s, note.id, (5.0, 5.0));
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let mastered = doc.master(doc.shape(&at).unwrap().master.unwrap()).unwrap().shapes.get(0).unwrap().clone();
    let sections = mastered.sheet.sections.iter().filter(|sec| sec.name.as_str() == "Geometry").count();
    assert_eq!(sections, 2, "the note's body and its fold");
    let link = master("crows-foot.note-link");
    assert_eq!(link.look().map(|l| (l.numbers(), l.route)), Some(((0, 0, 2), crate::stencil::Route::Straight)));
    let mut s = session();
    let id = put(&mut s, link.id, (5.0, 5.0));
    assert_eq!(number(s.document().unwrap(), id, "ShapeRouteStyle"), 2.0, "straight");
}

fn render(s: &Session) -> diacraft_render::Rendered {
    let doc = s.document().unwrap();
    let view = diacraft_render::View::fit_page(doc, 1, PPI).unwrap();
    let mut renderer = diacraft_render::Renderer::new();
    renderer.set_paper(None);
    renderer.render(doc, 1, &view)
}

/// The pixels of the frame within `x0..x1` inches from the page's left edge, all rows: the part of the picture a mark at one end of the line is in.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a page coordinate at 200 pixels to the inch is not negative and fits usize"
)]
fn columns(r: &diacraft_render::Rendered, x0: f64, x1: f64) -> Vec<u8> {
    let (c0, c1) = ((x0 * PPI) as usize, (x1 * PPI) as usize);
    let width = r.width as usize;
    let mut out = Vec::new();
    for row in 0..r.height as usize {
        let from = (row * width + c0) * 4;
        let to = (row * width + c1) * 4;
        out.extend_from_slice(&r.rgba_premul[from..to]);
    }
    out
}

#[test]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a place on the page at 200 pixels to the inch is not negative and fits usize"
)]
fn the_ends_are_drawn_and_a_changed_word_changes_the_drawing_at_its_end_only() {
    let mut s = session();
    let line = put(&mut s, "crows-foot.relationship", (4.0, 5.0));
    let before = render(&s);
    assert!(before.skipped.is_empty(), "{:?}", before.skipped);
    // The line runs from 3.25 to 4.75 inches. A mark is ink beyond the line's own weight, beside the line, within a third of an inch of its end.
    let beside = |r: &diacraft_render::Rendered, x: f64| {
        let height = f64::from(r.height) / PPI;
        (3..=14).any(|k| {
            let dy = f64::from(k) / 100.0;
            [-dy, dy].iter().any(|d| {
                let (col, row) = ((x * PPI) as usize, ((height - (5.0 + d)) * PPI) as usize);
                r.rgba_premul[(row * r.width as usize + col) * 4 + 3] > 128
            })
        })
    };
    assert!((0..30).any(|k| beside(&before, 3.25 + f64::from(k) / 100.0)), "a fork and a disc at the begin");
    assert!((0..30).any(|k| beside(&before, 4.75 - f64::from(k) / 100.0)), "two bars at the end");
    assert!(!beside(&before, 4.0), "and nothing beside the line in the middle");
    set(&mut s, line, "EndCardinality", "Zero or one");
    let after = render(&s);
    assert_ne!(columns(&before, 4.40, 4.80), columns(&after, 4.40, 4.80), "the end now shows a disc");
    assert_eq!(columns(&before, 3.20, 3.60), columns(&after, 3.20, 3.60), "and the begin is as it was");
}
