//! Reading a section's attributes, numbering Geometry sections, and reading a section's children.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{MAX_ROWS_PER_SECTION, RowKey, Section, keying};

use super::{Cx, SheetReader, SheetTally};
use crate::limits::{LimitError, LimitKind};
use crate::model::cost::push_bytes;
use crate::sheet::diag::Diagnostics;
use crate::sheet::ns::{Scope, Vocabulary};
use crate::sheet::passthrough::{canonical_u32, read_flag, read_u32};
use crate::sheet::price::{self, POINTER_BYTES, SECTION_BYTES};

impl SheetReader {
    /// Charges and reads the attributes of a section into `section`.
    pub(super) fn section_attrs_into(
        &mut self,
        el: &El,
        name: &str,
        section: &mut Section,
        is_geometry: bool,
        sections_before: usize,
    ) -> Result<(), LimitError> {
        // The section, its place in its sheet's list, its name where the catalogue does not list it, the name noted in the sheet's tally, and what it keeps of
        // its attributes (`N` is the name, a `Geometry` `IX` and a `Del` that read as they are written are typed).
        let mut bytes = SECTION_BYTES.saturating_add(push_bytes(sections_before, POINTER_BYTES));
        if section.name.is_allocated() {
            bytes = bytes.saturating_add(price::arc_str(name.len()));
        }
        if !is_geometry {
            bytes = bytes.saturating_add(price::SEEN_ENTRY_BYTES).saturating_add(price::heap(name.len()));
        }
        let mut kept = 0usize;
        for (k, v) in &el.attrs {
            let typed = match k.as_str() {
                "N" => true,
                "IX" => is_geometry && canonical_u32(v).is_some(),
                "Del" => v == "1",
                _ => false,
            };
            if !typed {
                bytes = bytes.saturating_add(price::raw_attr_bytes(kept, k.len(), v.len()));
                kept += 1;
            }
        }
        self.take_bytes(bytes)?;
        for (k, v) in &el.attrs {
            match k.as_str() {
                "N" => {}
                "IX" if is_geometry => {
                    let (ix, needs_raw) = read_u32(v);
                    section.ix = ix;
                    if needs_raw {
                        section.raw.push(k, v);
                    }
                }
                "Del" => {
                    let (del, needs_raw) = read_flag(v);
                    section.del = del;
                    if needs_raw {
                        section.raw.push(k, v);
                    }
                }
                _ => section.raw.push(k, v),
            }
        }
        Ok(())
    }

    /// Reads the cells, rows and other children of a section into it, giving its cells their read order, and notes the largest figures.
    pub(super) fn read_section_children<V: Vocabulary, D: Diagnostics>(
        &mut self,
        cx: &mut Cx<'_, D>,
        section: &mut Section,
        el: &El,
        sc: &Scope<V>,
        name: &str,
    ) -> Result<(), LimitError> {
        let part = cx.part;
        let keying = keying(name);
        let mut seen: HashSet<RowKey> = HashSet::new();
        let mut order = std::mem::take(&mut self.section_order);
        order.clear();
        let mut typed = 0usize;
        for node in &el.children {
            let Node::El(child) = node else {
                self.pass_other(&mut section.passthrough, typed, node)?;
                continue;
            };
            let csc = sc.enter(child);
            if !csc.is_ours(child) {
                self.pass_element(&mut section.passthrough, typed, child)?;
                continue;
            }
            match child.local() {
                "Cell" => {
                    let (cells, passthrough) = (&mut section.cells, &mut section.passthrough);
                    if self.put_cell(cx, cells, &mut order, passthrough, typed, child)? {
                        typed += 1;
                    }
                }
                "Row" => {
                    if section.rows.len() >= MAX_ROWS_PER_SECTION {
                        return Err(LimitError { kind: LimitKind::RowsInASection, max: MAX_ROWS_PER_SECTION as u64 });
                    }
                    // Its place in the list of its section, and the key noted for the check of repeated keys.
                    self.take_bytes(push_bytes(section.rows.len(), POINTER_BYTES).saturating_add(price::SEEN_ENTRY_BYTES))?;
                    let row = self.read_row(cx, child, &csc, keying, section.rows.len())?;
                    if let Some(key) = row.key(name)
                        && !seen.insert(key)
                    {
                        cx.notes.warn("duplicate_row_key", || {
                            format!("two rows of one section have one key in {}; the first is the one found", part.escape_debug())
                        });
                    }
                    section.rows.push(Arc::new(row));
                    typed += 1;
                }
                _ => self.pass_element(&mut section.passthrough, typed, child)?,
            }
        }
        self.seal_order(&mut section.cells, &order)?;
        self.section_order = order;
        self.current_section = "";
        self.max_rows_in_a_section = self.max_rows_in_a_section.max(section.rows.len());
        self.max_cells_in_one_place = self.max_cells_in_one_place.max(section.cells.len());
        Ok(())
    }
}

/// Numbers a `Geometry` section, warning when its number does not rise above the earlier ones; warns of another section named twice.
pub(super) fn number_geometry<D: Diagnostics>(cx: &mut Cx<'_, D>, section: &mut Section, is_geometry: bool, tally: &SheetTally) {
    let part = cx.part;
    if is_geometry {
        let previous = tally.last_geometry_ix;
        let ix = match section.ix {
            Some(ix) => ix,
            None => u32::try_from(tally.geometry).unwrap_or(u32::MAX),
        };
        section.ix = Some(ix);
        if previous.is_some_and(|p| ix <= p) {
            cx.notes.warn("geometry_ix_not_rising", || format!("the Geometry sections in {} do not number upward", part.escape_debug()));
        }
    } else if tally.names.contains(section.name.as_str()) {
        cx.notes
            .warn("duplicate_section", || format!("a section is named twice in one sheet in {}; the first is the one found", part.escape_debug()));
    }
}
