//! Reading a row's attributes, its implicit `IX`, and its cells.

use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{Keying, MAX_NAME_BYTES, Row};

use super::{Cx, SheetReader};
use crate::limits::{LimitError, LimitKind};
use crate::sheet::diag::Diagnostics;
use crate::sheet::ns::{Scope, Vocabulary};
use crate::sheet::passthrough::{canonical_u32, read_flag, read_u32};
use crate::sheet::price::{self, ROW_BYTES};

impl SheetReader {
    /// Charges and reads the attributes of a row into `row`.
    pub(super) fn row_attrs_into(&mut self, el: &El, row: &mut Row) -> Result<(), LimitError> {
        // The row, and every string it keeps: its names, its type where it is new, and the attributes that go to `raw` (a number or a flag that reads as it is
        // written is typed).
        let mut bytes = ROW_BYTES;
        let mut kept = 0usize;
        for (k, v) in &el.attrs {
            let more = match k.as_str() {
                "N" if !v.is_empty() => price::arc_str(v.len()),
                "LocalName" => price::arc_str(v.len()),
                "T" => self.intern_bytes(v),
                "IX" if canonical_u32(v).is_some() => 0,
                "Del" if v == "1" => 0,
                _ => {
                    kept += 1;
                    price::raw_attr_bytes(kept - 1, k.len(), v.len())
                }
            };
            bytes = bytes.saturating_add(more);
        }
        self.take_bytes(bytes)?;
        for (k, v) in &el.attrs {
            match k.as_str() {
                "N" => {
                    if v.len() > MAX_NAME_BYTES {
                        return Err(LimitError { kind: LimitKind::NameBytes, max: MAX_NAME_BYTES as u64 });
                    }
                    // An empty name is no name, and no reason to refuse the file: the attribute `N=""` is kept as it is.
                    if v.is_empty() {
                        row.raw.push(k, v);
                    } else {
                        row.name = Some(Arc::from(v.as_str()));
                    }
                }
                "LocalName" => row.local_name = Some(Arc::from(v.as_str())),
                "T" => row.row_type = Some(self.intern(v)),
                "IX" => {
                    let (ix, needs_raw) = read_u32(v);
                    row.ix = ix;
                    if needs_raw {
                        row.raw.push(k, v);
                    }
                }
                "Del" => {
                    let (del, needs_raw) = read_flag(v);
                    row.del = del;
                    if needs_raw {
                        row.raw.push(k, v);
                    }
                }
                _ => row.raw.push(k, v),
            }
        }
        Ok(())
    }

    /// Reads the cells and other children of a row into `row`, giving the row's cells their read order, and notes the most cells one row has.
    pub(super) fn read_row_cells<V: Vocabulary, D: Diagnostics>(
        &mut self,
        cx: &mut Cx<'_, D>,
        row: &mut Row,
        el: &El,
        sc: &Scope<V>,
    ) -> Result<(), LimitError> {
        let mut order = std::mem::take(&mut self.row_order);
        order.clear();
        let mut typed = 0usize;
        for node in &el.children {
            let Node::El(child) = node else {
                self.pass_other(&mut row.passthrough, typed, node)?;
                continue;
            };
            let csc = sc.enter(child);
            if csc.is_ours(child) && child.is("Cell") {
                let (cells, passthrough) = (&mut row.cells, &mut row.passthrough);
                if self.put_cell(cx, cells, &mut order, passthrough, typed, child)? {
                    typed += 1;
                }
            } else {
                self.pass_element(&mut row.passthrough, typed, child)?;
            }
        }
        self.seal_order(&mut row.cells, &order)?;
        self.row_order = order;
        self.max_cells_in_one_place = self.max_cells_in_one_place.max(row.cells.len());
        Ok(())
    }
}

/// Whether a row that states no `IX` takes the count of earlier rows for one: in a section keyed by index, or keyed either way when the row has no name.
pub(crate) fn counts_its_ix(keying: Keying, named: bool) -> bool {
    match keying {
        Keying::Indexed => true,
        Keying::Either => !named,
        Keying::Named => false,
    }
}

/// The `IX` an absent one takes: the count of earlier rows, where [`counts_its_ix`].
pub(super) fn implicit_ix(keying: Keying, row: &Row, el: &El, before: usize) -> Option<u32> {
    if counts_its_ix(keying, row.name.is_some()) && row.ix.is_none() && !el.attrs.iter().any(|(k, _)| k == "IX") {
        Some(u32::try_from(before).unwrap_or(u32::MAX))
    } else {
        None
    }
}
