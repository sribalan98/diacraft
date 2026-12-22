//! The run of one action cell: what `action_calls` finds in its formula, and
//! what its writes leave. The whole item, with its undo step and the drawing worked out again, is `integration-tests/crates/engine/it/draw/actions/action_set_cells.rs`.

use diacraft_calc::rules::MAX_SETF_WRITES;
use diacraft_calc::{ActionCalls, ActionWrites, Budget, CellAddress, EvalOptions, Scope, action_calls, commit_in};
use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, Lookup, Owner, RowKey, ShapeRef, SheetRef};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

fn user(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

fn action_cell(row: &str, cell: &str) -> CellAddr {
    CellAddr::in_row("Actions", None, RowKey::name(row), cell)
}

fn shape_sheet(id: u32) -> SheetRef {
    SheetRef::Shape(ShapeRef::top(Owner::Page(1), id - 1))
}

/// A shape 2 by 1 with `User.n` 3 and the menu row `Go`, whose `Action` is `formula`.
fn item(id: u32, formula: &str) -> ShapeBuilder {
    ShapeBuilder::new(id).cell("Width", "2").cell("Height", "1").row_cell("User", None, RowKey::name("n"), "Value", "3").row_formula(
        "Actions",
        None,
        RowKey::name("Go"),
        "Action",
        formula,
        "0",
    )
}

fn one(shape: ShapeBuilder) -> Document {
    DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build()
}

fn reached(doc: &Document, id: u32) -> ActionCalls {
    action_calls(doc, &CellAddress::new(shape_sheet(id), action_cell("Go", "Action")), &EvalOptions::default(), &Budget::default())
        .expect("the row has a formula")
}

/// Runs the item of shape 1: the calls that failed, and what was written.
fn run(doc: &mut Document) -> (u64, ActionWrites) {
    let calls = reached(doc, 1);
    assert!(!calls.exhausted());
    (calls.failed(), calls.write(doc))
}

fn held(doc: &Document, sheet: &SheetRef, addr: &CellAddr) -> Option<Cell> {
    match doc.sheet_of(sheet)?.lookup(addr) {
        Lookup::Found(cell) => Some(cell.clone()),
        Lookup::Missing | Lookup::Deleted => None,
    }
}

/// The formula the cell holds of its own, as text.
fn formula(doc: &Document, addr: &CellAddr) -> Option<String> {
    match held(doc, &shape_sheet(1), addr)?.formula {
        FormulaSlot::Local(f) => Some(f.source.to_string()),
        _ => None,
    }
}

/// Each write has the text its call gave when it was reached, so `Height` takes the old width.
#[test]
fn the_writes_are_made_after_the_formula_is_worked_out() {
    let mut doc = one(item(1, "SETF(GETREF(Width),Width*2)+SETF(GETREF(Height),Width)"));
    let before = doc.clone();
    let calls = reached(&doc, 1);
    assert_eq!(doc, before, "finding the calls changes nothing");
    assert_eq!(calls.targets().count(), 2);
    let done = calls.write(&mut doc);
    assert_eq!((done.written.len(), done.dropped, done.refused), (2, 0, 0));
    assert_eq!((formula(&doc, &CellAddr::direct("Width")).as_deref(), formula(&doc, &CellAddr::direct("Height")).as_deref()), (Some("4"), Some("2")));
}

/// Only the branch that is taken asks for a write.
#[test]
fn the_branch_not_taken_asks_for_nothing() {
    let mut doc = one(item(1, "IF(User.n>3,SETF(GETREF(User.n),1),SETF(GETREF(User.n),User.n+1))"));
    let (failed, done) = run(&mut doc);
    assert_eq!((failed, done.written.len()), (0, 1));
    assert_eq!(formula(&doc, &user("n")).as_deref(), Some("4"));
}

/// Of two calls for one cell the last wins, and the cell is written once.
#[test]
fn the_last_call_for_a_cell_wins() {
    let mut doc = one(item(1, "SETF(GETREF(User.n),7)+SETF(GETREF(User.n),8)"));
    let (_, done) = run(&mut doc);
    assert_eq!((done.written.len(), formula(&doc, &user("n")).as_deref()), (1, Some("8")));
}

/// Quoted text is written as a formula, text in three pairs of quotation marks as text, a number in its unit, and a guard does not stop it.
#[test]
fn what_is_written_is_the_formula_the_second_argument_gives() {
    for (action, cell, want) in [
        ("SETF(GETREF(User.n),\"Height*7/13\")", user("n"), "Height*7/13"),
        ("SETF(GETREF(User.n),\"\"\"Basalt\"\"\")", user("n"), "\"Basalt\""),
        ("SETF(GETREF(Width),3 in)", CellAddr::direct("Width"), "3 in"),
        ("SETF(\"User.n\",\"2.5*3\")", user("n"), "2.5*3"),
    ] {
        let mut doc = one(item(1, action).formula("Width", "GUARD(2 in)", "2"));
        let (failed, done) = run(&mut doc);
        assert_eq!((failed, done.written.len(), done.refused), (0, 1, 0), "{action}");
        assert_eq!(formula(&doc, &cell).unwrap().to_ascii_lowercase(), want.to_ascii_lowercase(), "{action}");
    }
}

/// A call in error changes no cell and is counted, and the calls on either side of it are made.
#[test]
fn a_call_in_error_is_counted_and_the_others_are_made() {
    for bad in [
        "SETF(GETREF(User.gone),1)",
        "SETF(User.n,2)",
        "SETF(GETREF(User.n),\"1+\")",
        "SETF(GETREF(User.n))",
        "SETF(GETREF(User.n),NOSUCHFUNCTION(1))",
    ] {
        let mut doc = one(item(1, &format!("SETF(GETREF(Width),5)+{bad}+SETF(GETREF(Height),6)")));
        let (failed, done) = run(&mut doc);
        assert_eq!((failed, done.written.len()), (1, 2), "{bad}");
        assert!(held(&doc, &shape_sheet(1), &user("gone")).is_none(), "{bad}: no row is made");
        assert_eq!(formula(&doc, &user("n")), None, "{bad}");
    }
}

/// A formula that comes to an error before any call says so, and asks for nothing.
#[test]
fn a_formula_in_error_reaches_no_call() {
    let doc = one(item(1, "IF(1/0,SETF(GETREF(User.n),1),SETF(GETREF(User.n),2))"));
    let calls = reached(&doc, 1);
    assert!(calls.in_error() && calls.failed() == 0 && calls.targets().next().is_none());
}

/// A cell the sheet can hold and does not is written, in a row that is there too; a row or a section that is not there is not made, nor is a cell of another kind of sheet.
#[test]
fn a_cell_that_has_a_place_is_written_and_no_row_or_section_is_made() {
    for (target, there) in [
        ("LockWidth", true),
        ("Actions.Go.Checked", true),
        ("User.n.Prompt", true),
        ("Actions.Gone.Checked", false),
        ("Prop.Gone", false),
        ("Geometry1.NoShow", false),
        ("PageWidth", false),
    ] {
        let mut doc = one(item(1, &format!("SETF(GETREF({target}),1)")));
        let (failed, done) = run(&mut doc);
        assert_eq!((failed, done.written.len()), if there { (0, 1) } else { (1, 0) }, "{target}");
    }
}

/// The row of the master runs on the instance it was chosen on, with the instance's own cells, and writes there.
#[test]
fn an_inherited_row_runs_on_the_instance() {
    let master = MasterBuilder::new().shape(item(5, "SETF(GETREF(User.n),User.n+Width)"));
    let instance = |id: u32, width: &str| ShapeBuilder::new(id).master(1).master_shape(5).cell("Width", width);
    let mut doc = DocBuilder::new().master(1, master).page(1, PageBuilder::new().shape(instance(1, "10")).shape(instance(2, "20"))).build();
    let (_, done) = run(&mut doc);
    assert_eq!(done.written, [CellAddress::new(shape_sheet(1), user("n"))]);
    commit_in(&mut doc, &Budget::default(), EvalOptions::default(), Scope::Page(1));
    let value = |id: u32| held(&doc, &shape_sheet(id), &user("n")).and_then(|c| c.value).map(|v| v.text().to_owned());
    assert_eq!((value(1).as_deref(), value(2)), (Some("13"), None));
}

/// The commands a formula reaches are numbers in the order they were reached; the one in a cell the formula reads, and one that is no whole number, are none.
#[test]
fn the_commands_reached_are_numbers_and_nothing_runs() {
    let shape = item(1, "SETF(GETREF(User.n),1)+DOCMD(1312)+IF(Width>5,DOCMD(1045),DOCMD(1058))+DOCMD(1.5)+DOCMD(-1)+User.Other").row_formula(
        "User",
        None,
        RowKey::name("Other"),
        "Value",
        "DOCMD(1048)",
        "0",
    );
    let calls = reached(&one(shape), 1);
    assert_eq!(calls.commands(), [1312, 1058]);
    assert_eq!((calls.failed(), calls.targets().count()), (0, 1));
}

/// A call in a cell the formula reads is that cell's own: reading its value asks for no write.
#[test]
fn a_call_in_a_cell_that_is_read_asks_for_nothing() {
    let shape = item(1, "SETF(GETREF(Width),User.Other+9)").row_formula("User", None, RowKey::name("Other"), "Value", "SETF(GETREF(User.n),99)", "0");
    let calls = reached(&one(shape), 1);
    assert_eq!(calls.targets().map(|at| at.addr.clone()).collect::<Vec<_>>(), [CellAddr::direct("Width")]);
}

/// At most the writes of one edit are made, and the calls past them are counted.
#[test]
fn the_writes_past_the_cap_are_dropped_and_counted() {
    let many = MAX_SETF_WRITES + 36;
    let formula: Vec<String> = (0..many).map(|k| format!("SETF(GETREF(User.T{k}),{k}+1)")).collect();
    let mut shape = item(1, &formula.join("+"));
    for k in 0..many {
        shape = shape.row_cell("User", None, RowKey::name(&format!("T{k}")), "Value", "0");
    }
    let (failed, done) = run(&mut one(shape));
    assert_eq!((failed, done.written.len(), done.dropped), (0, MAX_SETF_WRITES, 36));
}

/// A budget that runs out is said, so that its calls are not acted on; a call whose cell the caller does not want written is left out and counted.
#[test]
fn a_spent_budget_is_said_and_unwanted_writes_are_left_out() {
    let doc = one(item(1, "SETF(GETREF(User.n),1)+SETF(GETREF(Width),9)+SETF(GETREF(User.n),2)"));
    let at = CellAddress::new(shape_sheet(1), action_cell("Go", "Action"));
    let short = action_calls(&doc, &at, &EvalOptions::default(), &Budget { steps: 3, ..Budget::default() }).unwrap();
    assert!(short.exhausted());
    let mut calls = reached(&doc, 1);
    assert_eq!(calls.leave_out(|target| target.addr == user("n")), 2);
    assert_eq!(calls.targets().count(), 1);
}

/// A row with no formula, and one whose formula does not parse, have nothing to run.
#[test]
fn a_cell_with_no_formula_has_no_run() {
    for doc in [one(ShapeBuilder::new(1).row_cell("Actions", None, RowKey::name("Go"), "Action", "0")), one(item(1, "SETF(GETREF(User.n),"))] {
        let at = CellAddress::new(shape_sheet(1), action_cell("Go", "Action"));
        assert!(action_calls(&doc, &at, &EvalOptions::default(), &Budget::default()).is_none());
    }
}
