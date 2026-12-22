use std::sync::Arc;

use diacraft_doc::{Cell, Owner, ShapeRef};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::super::eval_ctx;
use super::*;

/// `n` shapes that each hold `RGB(1,2,3)` as a formula and no value in their fill.
fn unsaved_fills(n: u32) -> Document {
    let mut page = PageBuilder::new();
    for id in 1..=n {
        page = page.shape(ShapeBuilder::new(id).set(CellAddr::direct("FillForegnd"), Cell::with_formula("RGB(1,2,3)", None)));
    }
    DocBuilder::new().page(1, page).build()
}

fn fill_of(at: u32) -> (SheetRef, CellAddr) {
    (SheetRef::Shape(ShapeRef::top(Owner::Page(1), at)), CellAddr::direct("FillForegnd"))
}

#[test]
fn the_steps_for_cells_with_no_saved_value_running_out_leave_the_rest_unanswered_and_keep_nothing_of_them() {
    let doc = Arc::new(unsaved_fills(4));
    // What one cell costs, counted.
    let one = {
        let mut ctx = eval_ctx();
        let cx = Cx::new(&doc, &mut ctx);
        let (sheet, addr) = fill_of(0);
        assert_eq!(cx.colour_at(&sheet, &addr), Some(Rgba::rgb(1, 2, 3)));
        cx.own.borrow().stats.steps
    };
    assert!(one > 0, "a cell takes steps");
    // Steps for two cells and a half: the first two are answered and kept, the third runs out on the way, and so does the fourth, at once.
    let cache = WorkedCache::new(Arc::clone(&doc));
    let mut ctx = eval_ctx();
    let cx = Cx::new(&doc, &mut ctx).with_kept(Some(&cache)).with_unsaved_steps(one * 2 + one / 2);
    let read: Vec<Option<Rgba>> = (0..4)
        .map(|at| {
            let (sheet, addr) = fill_of(at);
            cx.colour_at(&sheet, &addr)
        })
        .collect();
    assert_eq!(read[..2], [Some(Rgba::rgb(1, 2, 3)), Some(Rgba::rgb(1, 2, 3))]);
    assert_eq!(read[2..], [None, None], "the cells past the steps are read as they were before: no value, and so no colour");
    assert!(cx.unsaved_exhausted());
    assert_eq!(cx.take_skips().into_list().iter().filter(|s| s.kind == SkipKind::UnsavedUnanswered).map(|s| s.count).sum::<usize>(), 2);
    assert_eq!(cache.answers(), 2, "only what was worked out is kept");
    // A frame of the same document with steps of its own finds those two in the cache and works the other two out.
    let mut ctx = eval_ctx();
    let cx = Cx::new(&doc, &mut ctx).with_kept(Some(&cache)).with_unsaved_steps(one * 2 + one / 2);
    for at in 0..4 {
        let (sheet, addr) = fill_of(at);
        assert_eq!(cx.colour_at(&sheet, &addr), Some(Rgba::rgb(1, 2, 3)), "cell {at}");
    }
    assert!(!cx.unsaved_exhausted());
    assert_eq!(cache.answers(), 4);
}

#[test]
fn a_cache_of_another_document_is_not_used() {
    let (doc, other) = (Arc::new(unsaved_fills(2)), Arc::new(unsaved_fills(2)));
    let cache = WorkedCache::new(Arc::clone(&other));
    let mut ctx = eval_ctx();
    let cx = Cx::new(&doc, &mut ctx).with_kept(Some(&cache));
    let (sheet, addr) = fill_of(0);
    assert_eq!(cx.colour_at(&sheet, &addr), Some(Rgba::rgb(1, 2, 3)));
    assert_eq!(cache.answers(), 0, "the cache of the other document was neither read nor written");
}
