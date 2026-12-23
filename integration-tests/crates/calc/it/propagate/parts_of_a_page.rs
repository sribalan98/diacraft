//! Commits of the parts of a page one after another write what one commit of the page writes, and each holds what its part needs.

use diacraft_calc::{Budget, CommitReport, EvalOptions, Scope, commit_in, commit_scratch_estimate};
use diacraft_doc::{Document, RowKey};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

/// How many shapes the page of [`page`] lists.
const SHAPES: usize = 5;

/// A shape with a user cell `name` that has this formula and says 9, which is no cell's result.
fn with(shape: ShapeBuilder, name: &str, formula: &str) -> ShapeBuilder {
    shape.row_formula("User", None, RowKey::name(name), "Value", formula, "9")
}

/// A page whose cells all say 9: a group whose member reads the group and a shape of a later place, a deleted member's marker, a shape that reads an earlier and a later one, an instance
/// narrower than its master, whose file left a cell to the master, and a shape whose `SETF` writes a cell of the first.
fn page() -> Document {
    let master = MasterBuilder::new().shape(with(ShapeBuilder::new(5).cell("Width", "8"), "Half", "Width*0.5"));
    let member = with(with(ShapeBuilder::new(2), "Up", "Sheet.1!Width+1"), "Later", "Sheet.4!User.Sum+1");
    let group = with(ShapeBuilder::new(1).group().cell("Width", "3").formula("Height", "Width*2", "9"), "Told", "0").child(member);
    let marker = with(ShapeBuilder::new(3).deleted(), "Gone", "1+1");
    let between = with(ShapeBuilder::new(4), "Sum", "Sheet.1!Height+Sheet.6!User.Own");
    let instance = ShapeBuilder::new(5).master(1).cell("Width", "4");
    let teller = with(with(ShapeBuilder::new(6).cell("Width", "7"), "Own", "Width+3"), "Tell", "SETF(GETREF(Sheet.1!User.Told),Width*2)");
    let page = PageBuilder::new().formula("PageHeight", "PageWidth*2", "9").cell("PageWidth", "11");
    DocBuilder::new().master(1, master).page(1, page.shape(group).shape(marker).shape(between).shape(instance).shape(teller)).build()
}

fn work_out(doc: &mut Document, scope: Scope) -> CommitReport {
    let report = commit_in(doc, &Budget::default(), EvalOptions::default(), scope);
    assert!(!report.budget_exhausted && !report.memory_exhausted, "{report:?}");
    report
}

#[test]
fn the_parts_of_a_page_write_what_the_page_writes_wherever_it_is_cut() {
    let mut whole = page();
    let report = work_out(&mut whole, Scope::Page(1));
    assert!(report.setf_written > 0 && report.added > 0, "the page has a call and a cell an instance is given: {report:?}");
    for size in 1..=SHAPES + 1 {
        let mut parts = page();
        for from in (0..SHAPES).step_by(size) {
            work_out(&mut parts, Scope::Shapes { page: 1, from, to: from + size });
        }
        assert_eq!(parts, whole, "{size} shapes at a time");
    }
}

#[test]
fn a_part_leaves_the_shapes_outside_it_and_the_page_as_they_are() {
    let before = page();
    let mut doc = before.clone();
    let report = work_out(&mut doc, Scope::Shapes { page: 1, from: 2, to: 3 });
    assert_eq!(report.written, 1, "{report:?}");
    let sheets = |doc: &Document| {
        let page = doc.page(1).expect("the page");
        let shapes: Vec<_> = page.shapes.iter().cloned().collect();
        (page.sheet.clone(), shapes)
    };
    let ((sheet, shapes), (old_sheet, old_shapes)) = (sheets(&doc), sheets(&before));
    assert_eq!(sheet, old_sheet);
    let is_same: Vec<bool> = shapes.iter().zip(&old_shapes).map(|(shape, old)| shape == old).collect();
    assert_eq!(is_same, [true, true, false, true, true]);
}

#[test]
fn a_part_that_is_not_there_is_nothing() {
    for scope in [
        Scope::Shapes { page: 7, from: 0, to: 3 },
        Scope::Shapes { page: 1, from: SHAPES, to: usize::MAX },
        Scope::Shapes { page: 1, from: 3, to: 2 },
    ] {
        let mut doc = page();
        assert_eq!(commit_scratch_estimate(&doc, scope), 0, "{scope:?}");
        assert_eq!(work_out(&mut doc, scope).written, 0, "{scope:?}");
        assert_eq!(doc, page(), "{scope:?}");
    }
}

#[test]
fn the_estimates_of_the_parts_come_to_the_estimate_of_the_page() {
    let doc = page();
    let whole = commit_scratch_estimate(&doc, Scope::Page(1));
    for size in 1..=SHAPES {
        let parts = (0..SHAPES).step_by(size).map(|from| commit_scratch_estimate(&doc, Scope::Shapes { page: 1, from, to: from + size }));
        assert_eq!(parts.sum::<u64>(), whole, "{size} shapes at a time");
    }
}

/// A page of many equal shapes worked out in parts holds the memory of one part at a time, by the evaluator's own count.
#[test]
fn a_part_holds_its_own_cells_and_not_those_of_the_page() {
    let shapes = (0..60).map(|at| with(with(ShapeBuilder::new(at + 1).cell("Width", "2"), "A", "Width+1"), "B", "User.A+1"));
    let doc = DocBuilder::new().page(1, shapes.fold(PageBuilder::new(), PageBuilder::shape)).build();
    let mut whole = doc.clone();
    let page = work_out(&mut whole, Scope::Page(1)).stats.bytes_peak;
    let mut parts = doc;
    let most =
        (0..60).step_by(10).map(|from| work_out(&mut parts, Scope::Shapes { page: 1, from, to: from + 10 }).stats.bytes_peak).max().expect("a part");
    assert_eq!(parts, whole);
    assert!(most * 4 < page, "a sixth of the page held {most} bytes and the page {page}");
}
