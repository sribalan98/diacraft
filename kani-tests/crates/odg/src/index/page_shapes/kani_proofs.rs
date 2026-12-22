//! Kani harnesses of a page's colour lookups (`matches_shape_colour_formula`, `has_run_colour_formula`), run with the hasher's seed fixed.

use std::collections::HashMap;
use std::sync::Arc;

use super::PageShapes;
use crate::PageSource;

/// The map constructor reads a thread-local `Cell<(u64, u64)>` seeded by the OS.
/// Supply its zero seeds to this harness and run the actual hasher and map operations.
#[expect(dead_code, reason = "the stub's stand-in for `LocalKey::with`: only `kani::stub` names it")]
struct FixedHashSeed<T>(std::marker::PhantomData<T>);

impl<T: From<(u64, u64)> + 'static> FixedHashSeed<T> {
    #[expect(dead_code, reason = "the stub's stand-in for `LocalKey::with`: only `kani::stub` names it")]
    fn with<F, R>(_: &'static std::thread::LocalKey<T>, f: F) -> R
    where
        F: FnOnce(&T) -> R,
    {
        f(&T::from((0, 0)))
    }
}

/// An accepted local expression is matched by its exact source, cell name and shape ID.
#[kani::proof]
#[kani::stub(std::thread::LocalKey::with, FixedHashSeed::with)]
#[kani::unwind(3)]
fn shape_colour_lookup_matches_separately_allocated_source() {
    use diacraft_doc::{Cell, FormulaSlot};
    use diacraft_formula::{Formula, ParseError, ParseErrorKind};
    use std::mem::ManuallyDrop;

    let mut page = ManuallyDrop::new(PageShapes::new(PageSource::Page(0)));
    page.shape_colour_formulas = HashMap::with_capacity(1);
    let recorded: Arc<str> = Arc::from("1+2");
    page.shape_colour_formulas.insert((7, "LineColor"), Arc::clone(&recorded));

    let same_shape: bool = kani::any();
    let line: bool = kani::any();
    let expression: bool = kani::any();
    let source: Arc<str> = Arc::from(if expression { "1+2" } else { "003" });
    assert!(!Arc::ptr_eq(&recorded, &source));
    let probe = ManuallyDrop::new(Cell {
        formula: FormulaSlot::Local(Arc::new(Formula { source, ast: Err(ParseError { kind: ParseErrorKind::TooManyNodes, offset: 0 }) })),
        ..Cell::new()
    });
    let matched = page.matches_shape_colour_formula(if same_shape { 7 } else { 11 }, if line { "LineColor" } else { "FillForegnd" }, &probe);
    assert_eq!(matched, same_shape && line && expression);
    kani::cover!(matched, "equal content in separate allocations matches");
    kani::cover!(same_shape & line & !expression & !matched, "a different source with the same byte length is rejected");
    kani::cover!(!same_shape & line & expression & !matched, "the other shape does not match");
    kani::cover!(same_shape & !line & expression & !matched, "the other cell does not match");
}

/// Membership in an already indexed page. `Character.Color` is the only cell role in this index.
#[kani::proof]
#[kani::stub(std::thread::LocalKey::with, FixedHashSeed::with)]
#[kani::unwind(3)]
fn run_colour_lookup_matches_recorded_rows() {
    // Keep setup within the proof budget. Page destruction is outside the lookup.
    let mut page = std::mem::ManuallyDrop::new(PageShapes::new(PageSource::Page(0)));
    page.run_colour_rows = HashMap::with_capacity(1);
    page.run_colour_rows.insert(7, Arc::from([(None, Some(3)), (Some(0), None)]));

    let section: Option<u32> = kani::any();
    let row: Option<u32> = kani::any();
    let shape = if kani::any() { 7 } else { 11 };
    let expected = matches!((shape, section, row), (7, None, Some(3)) | (7, Some(0), None));
    let found = page.has_run_colour_formula(shape, section, row);
    assert_eq!(found, expected);
    kani::cover!(found, "a recorded row is accepted");
    kani::cover!(!found, "an unrecorded row is rejected");
}
