//! Working out what reads the Shape Data cells that a command wrote. A command that writes many shapes runs under [`once`]: what it wrote is worked out once, at its end, and not after each
//! write, so the page is read for the command and not for each shape.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use diacraft_doc::{CellAddr, Document, Owner, ShapeRef, SheetRef};

use crate::draw::Problem;

thread_local! {
    static HELD: RefCell<Option<Written>> = const { RefCell::new(None) };
}

/// The cells written that are not worked out yet.
#[derive(Default)]
struct Written {
    /// The drawing before the first of them, which the pages that use a master are compared with.
    before: Option<Document>,
    pages: BTreeMap<u32, Vec<(SheetRef, CellAddr)>>,
    masters: BTreeSet<u32>,
    on_masters: Vec<(SheetRef, CellAddr)>,
}

/// The collecting a [`once`] does while its call runs: ended when it is let go of, so that a panic leaves none behind.
struct Collecting;

impl Drop for Collecting {
    fn drop(&mut self) {
        HELD.with_borrow_mut(|held| *held = None);
    }
}

/// Runs `f` and works out what its Shape Data writes change once, at its end. A failure of `f` works nothing out: the caller lets its edit go as a whole. `f` reads the cells it wrote as they
/// were written, and no value that a formula works out from them.
pub(crate) fn once<T>(doc: &mut Document, f: impl FnOnce(&mut Document) -> Result<T, Problem>) -> Result<T, Problem> {
    HELD.with_borrow_mut(|held| *held = Some(Written::default()));
    let collecting = Collecting;
    let value = f(doc)?;
    let written = HELD.with_borrow_mut(Option::take).unwrap_or_default();
    drop(collecting);
    work_out(doc, written)?;
    Ok(value)
}

/// Works out what reads the cells `touched` of the shape at `at`: on its page, or, for a master's shape, on the sheets no page works out and on every page that holds an instance of the
/// master. `before` is the drawing before the write. Under [`once`] the cells are kept for its end.
pub(crate) fn settle_written(doc: &mut Document, before: &Document, at: &ShapeRef, touched: Vec<(SheetRef, CellAddr)>) -> Result<(), Problem> {
    let left = HELD.with_borrow_mut(|held| match held {
        Some(written) => {
            note(written, before, at, touched);
            None
        }
        None => Some(touched),
    });
    let Some(touched) = left else { return Ok(()) };
    let mut written = Written::default();
    note(&mut written, before, at, touched);
    work_out(doc, written)
}

fn note(written: &mut Written, before: &Document, at: &ShapeRef, touched: Vec<(SheetRef, CellAddr)>) {
    written.before.get_or_insert_with(|| before.clone());
    match at.owner {
        Owner::Page(page) => written.pages.entry(page).or_default().extend(touched),
        Owner::Master(master) => {
            written.masters.insert(master);
            written.on_masters.extend(touched);
        }
    }
}

fn work_out(doc: &mut Document, written: Written) -> Result<(), Problem> {
    let Written { before, pages, masters, on_masters } = written;
    let Some(before) = before else { return Ok(()) };
    if !masters.is_empty() {
        crate::draw::unpaged::work_out_written(doc, &before, &on_masters)?;
        let used: BTreeSet<u32> = masters.iter().flat_map(|&master| crate::draw::sheet::pages_using_master(doc, master)).collect();
        for page in used {
            crate::draw::settle::settle(doc, &before, page, &[], &[])?;
        }
    }
    for (page, cells) in pages {
        crate::draw::settle::settle_cells(doc, page, cells)?;
    }
    Ok(())
}
