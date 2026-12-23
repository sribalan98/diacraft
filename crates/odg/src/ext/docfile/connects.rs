//! The `connect` elements of a `page` entry: the connections of the page that the file's markup does not say, or not as the drawing has them.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{Connect, Connects, Document};

use super::super::body::{self, Sc};
use super::super::connects::{KeptRow, OnPage, end_of, said_row, same_row};
use super::{Gate, Steps, el};
use crate::error::OdgError;
use crate::read::{Reader, cost};
use crate::write::WriteError;

/// What the tree of one row takes of the memory a save holds: its element, and its attributes with their names.
const ROW_BYTES: u64 = 1_024;

/// The rows the entries of the pages hold, by the place of the page in the document.
pub(super) type PageRows = BTreeMap<usize, Vec<KeptRow>>;

/// The elements of `rows`, in order: the steps and the memory of the trees are taken before they are made, and a walk past the room gives none (the caller's check refuses the save).
pub(super) fn els(rows: &[KeptRow], steps: &mut Steps, gate: &mut Gate<'_>) -> Result<Vec<Node>, WriteError> {
    if !steps.take(rows.len() as u64) {
        return Ok(Vec::new());
    }
    gate.take((rows.len() as u64).saturating_mul(ROW_BYTES))?;
    Ok(rows.iter().map(|row| Node::El(el("connect", row.attrs(), Vec::new()))).collect())
}

/// Whether two entries of a page are the same: exactly, but for the rounding of the places of their rows (a row of the drawing is held where the drawing has its shape, and one of the file where the
/// file's markup puts it).
pub(super) fn same_entry(a: &El, b: &El) -> bool {
    a.name == b.name
        && a.attrs == b.attrs
        && a.children.len() == b.children.len()
        && a.children.iter().zip(&b.children).all(|(a, b)| a == b || row_of(a).zip(row_of(b)).is_some_and(|(a, b)| a.same(&b)))
}

/// The row a node written by [`els`] says.
fn row_of(node: &Node) -> Option<KeptRow> {
    match node {
        Node::El(e) if e.name.strip_prefix(body::P).is_some_and(|rest| rest == ":connect") => KeptRow::read(e),
        _ => None,
    }
}

/// Reads the rows of the entry `entry` of the page at `at` into `rows`, each charged as a `Connect` row the file's markup makes is, with the bytes of the cells it names, before it is read. One that is
/// not as the writer writes it is left out with a word.
pub(super) fn read(r: &mut Reader<'_>, entry: &El, sc: &Sc, at: usize, rows: &mut PageRows) -> Result<(), OdgError> {
    for child in entry.elements().filter(|child| sc.enter(child).is(child, "connect")) {
        r.take_items(cost::CONNECT)?;
        for (_, value) in &child.attrs {
            r.take_bytes(value.len())?;
        }
        match KeptRow::read(child) {
            Some(row) => rows.entry(at).or_default().push(row),
            None => r.warn_counted("diacraft_connection_unreadable", 1, || {
                "a connection in DiaCraft's document file does not read, and is left out".to_owned()
            }),
        }
    }
    Ok(())
}

/// Puts the rows read back on their pages, once every page is as the file has it: **a row whose glue the markup says takes the place of the markup's row** while that is the glue the row was written
/// for, so what another program glued anew stands; any other is put after the page's rows while its shapes are there as they were ([`KeptRow::holds_on`]), and is left out with a word when they are not.
/// One look at each shape of a page that has rows, and at each of its rows.
pub(super) fn put(r: &mut Reader<'_>, doc: &mut Document, rows: PageRows) {
    let mut ended = 0u64;
    for (at, read) in rows {
        let Some(page) = doc.pages.get_mut(at).map(Arc::make_mut) else { continue };
        let mut connects: Vec<Connect> = page.connects.iter().cloned().collect();
        let on_page = OnPage::of(page, &mut 0);
        let by_end: HashMap<(u32, bool), usize> =
            connects.iter().enumerate().filter_map(|(i, row)| Some(((row.from_sheet, end_of(row)?), i))).collect();
        for kept in read {
            if kept.by_element {
                let said = said_row(&kept.row, &on_page);
                let markup = said.as_ref().and_then(|(begin, _)| by_end.get(&(kept.row.from_sheet, *begin))).and_then(|i| connects.get_mut(*i));
                if let (Some((_, said)), Some(markup)) = (said, markup)
                    && same_row(markup, &said)
                {
                    *markup = kept.row;
                }
            } else if kept.holds_on(&on_page) {
                connects.push(kept.row);
            } else {
                ended = ended.saturating_add(1);
            }
        }
        page.connects = Connects::from_vec(connects);
    }
    if ended > 0 {
        r.warn_counted("diacraft_connection_ended", ended, || {
            "a connection in DiaCraft's data is of a shape that another program moved or took away, and is left out".to_owned()
        });
    }
}
