//! What the graph of a page of wired shapes is charged, held against what it holds: a page of 40,000 wired shapes keeps it, and an edit then asks only the formulas of what it changed. Counted and measured, never timed
//! (the times are printed for whoever reads the log).

use std::sync::Arc;

use diacraft_calc::{Budget, CommitReport, EvalOptions, MAX_KEPT_BYTES, ReaderIndex, changes_between, commit_changed_across, work};
use diacraft_doc::{CellAddr, CellEdit, Connect, Connects, Document, Owner, ShapeRef, SheetRef, Value as DocValue, WriteOrigin};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

/// A page of `boxes` boxes, each pair of neighbours joined by a connector whose ends are glued to a point of the box, as the engine writes a glued connector: the two cells of an end hold
/// the same formula, which reads two cells of the box and the box's frame, and a `Connect` row glues the end.
fn wired(boxes: u32) -> Document {
    let mut page = PageBuilder::new();
    for id in 1..=boxes {
        page = page.shape(ShapeBuilder::new(id).cell("PinX", "1").cell("PinY", "1").cell("Width", "2").cell("LineWeight", "0.01"));
    }
    let glue = |to: u32| format!("PAR(PNT(Sheet.{to}!PinX,Sheet.{to}!PinY))");
    let mut rows = Vec::new();
    for k in 1..boxes {
        let (id, from, to) = (boxes + k, k, k + 1);
        let (begin, end) = (glue(from), glue(to));
        page = page.shape(
            ShapeBuilder::new(id).formula("BeginX", &begin, "1").formula("BeginY", &begin, "1").formula("EndX", &end, "1").formula("EndY", &end, "1"),
        );
        for (cell, shape) in [("BeginX", from), ("EndX", to)] {
            rows.push(Connect { from_sheet: id, from_cell: Some(cell.into()), to_sheet: shape, to_cell: Some("PinX".into()), ..Connect::default() });
        }
    }
    let mut doc = DocBuilder::new().page(1, page).build();
    Arc::make_mut(doc.pages.get_mut(0).expect("a page")).connects = Connects::from_vec(rows);
    doc
}

/// Writes `text` in the cell `name` of the box at `place` and commits the edit with `index`, which works out the cells that read it.
fn edit(index: &mut ReaderIndex, doc: &mut Document, place: u32, name: &str, text: &str) -> CommitReport {
    let before = doc.clone();
    let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(1), place));
    doc.write_cell(&sheet, &CellAddr::direct(name), CellEdit::Value(DocValue::from_text(text)), WriteOrigin::Drawing).expect("a write");
    let changes = changes_between(&before, doc, 1);
    commit_changed_across(index, doc, &Budget::default(), EvalOptions::default(), 1, &changes)
}

/// 26,667 boxes and 26,666 connectors: more than 40,000 wired shapes. The first edit makes the graph and keeps it, and the second asks only the formulas of the sheets it replaced.
#[test]
fn a_page_of_more_than_40_000_wired_shapes_keeps_its_graph_over_two_edits() {
    let mut doc = wired(26_667);
    let mut index = ReaderIndex::new();
    let started = std::time::Instant::now();
    let first = edit(&mut index, &mut doc, 0, "PinX", "3");
    let made = started.elapsed();
    let charged = index.held_bytes();
    assert!(!first.budget_exhausted && !first.memory_exhausted, "{first:?}");
    assert!(first.written > 0, "the connectors glued to the box follow it: {first:?}");
    assert!(charged > 0 && charged <= MAX_KEPT_BYTES, "the graph is kept: {charged} of {MAX_KEPT_BYTES}");
    work::reset();
    let started = std::time::Instant::now();
    let second = edit(&mut index, &mut doc, 1, "PinX", "4");
    let kept = started.elapsed();
    let asked = work::formulas_asked();
    assert!(!second.budget_exhausted && !second.memory_exhausted, "{second:?}");
    assert!(second.written > 0, "{second:?}");
    assert!(asked <= 20, "the second edit asked {asked} formulas of a page of 106,664 that the graph holds the readers of");
    assert_eq!(index.held_bytes(), charged, "and the graph is the same");
    let started = std::time::Instant::now();
    edit(&mut ReaderIndex::new(), &mut doc, 2, "PinX", "5");
    let remade = started.elapsed();
    eprintln!(
        "a page of 53,333 wired shapes: charged {charged} bytes; first edit {made:?}, edit with the graph kept {kept:?}, edit that makes it again {remade:?}; second commit {:?}",
        second.stats
    );
}

/// The charge is what the graph holds: the bytes the allocator gives back when an index of a page of 4,000 wired shapes is let go of are no more than the charge, and no less than a third of
/// it, so that neither does a session say it holds less than it does nor does the cap turn a graph away that there is room for.
#[test]
fn the_charge_of_a_kept_graph_covers_what_it_holds() {
    let mut doc = wired(2_000);
    let mut index = ReaderIndex::new();
    edit(&mut index, &mut doc, 0, "PinX", "3");
    // A value nothing reads is written, so that the graph holds the page the document holds and dropping it frees no copy of the page.
    let report = edit(&mut index, &mut doc, 1, "LineWeight", "0.02");
    assert_eq!(report.written, 0, "{report:?}");
    let charged = index.held_bytes();
    assert!(charged > 0);
    let region = stats_alloc::Region::new(crate::GLOBAL);
    drop(index);
    let change = region.change();
    let held = change.bytes_deallocated.saturating_sub(change.bytes_allocated);
    let charged = usize::try_from(charged).expect("a figure that fits");
    eprintln!("a page of 3,999 wired shapes: charged {charged} bytes, held {held} bytes");
    assert!(held <= charged, "the graph holds {held} bytes and is charged {charged}");
    assert!(charged <= held.saturating_mul(3), "the graph is charged {charged} bytes and holds {held}");
}

/// 79,999 wired shapes, near the most that a kept graph may be charged: the first edit makes the graph and keeps it within the commit's budget, and the second, which is charged the whole graph
/// first, is within it too.
#[test]
#[ignore = "a page of 80,000 shapes: run with --ignored in a release build"]
fn a_page_near_the_cap_commits_within_the_budget() {
    let mut doc = wired(40_000);
    let mut index = ReaderIndex::new();
    let started = std::time::Instant::now();
    let first = edit(&mut index, &mut doc, 0, "PinX", "3");
    let made = started.elapsed();
    let charged = index.held_bytes();
    assert!(!first.budget_exhausted && !first.memory_exhausted, "{first:?}");
    assert!(charged > 0 && charged <= MAX_KEPT_BYTES, "the graph is kept: {charged} of {MAX_KEPT_BYTES}");
    let started = std::time::Instant::now();
    let second = edit(&mut index, &mut doc, 1, "PinX", "4");
    let kept = started.elapsed();
    assert!(!second.budget_exhausted && !second.memory_exhausted && second.written > 0, "{second:?}");
    eprintln!(
        "a page of 79,999 wired shapes: charged {charged} bytes; first edit {made:?} {:?}; edit with the graph kept {kept:?} {:?}",
        first.stats, second.stats
    );
}
