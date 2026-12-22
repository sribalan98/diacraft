//! The `Layer` section of one page's (or master's) sheet.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{CellAddr, CellName, RowKey, SectionKey, SheetRef};

use crate::cells::read::{Cx, Val};

use super::{LayerColour, Verdict};

#[derive(Clone, Debug)]
pub(super) struct LayerRow {
    visible: bool,
    /// `Print`: shapes on the layer go to paper. A missing cell reads 1.
    print: bool,
    colour: Option<LayerColour>,
    pub(super) name_univ: Option<Arc<str>>,
}

/// The `Layer` section of one page's (or master's) sheet.
#[derive(Clone, Debug, Default)]
pub(crate) struct LayerTable {
    pub(super) rows: HashMap<u32, LayerRow>,
    /// Each `NameUniv` and the lowest row number that holds it.
    names: HashMap<Arc<str>, u32>,
}

impl LayerTable {
    /// How many rows the `Layer` section of `at` holds on its layers, before they are merged: what a frame charges before it reads the table.
    pub(crate) fn rows_at(cx: &Cx<'_, '_>, at: &SheetRef) -> u64 {
        cx.res.rows_held(at, &SectionKey::new("Layer", None)).unwrap_or(0) as u64
    }

    /// The table of the sheet `at`: a page's or a master's. A sheet with no `Layer` section has an empty table.
    pub(crate) fn read(cx: &Cx<'_, '_>, at: &SheetRef) -> LayerTable {
        let key = SectionKey::new("Layer", None);
        let mut table = LayerTable::default();
        let Some(rows) = cx.res.effective_rows(at, &key) else {
            return table;
        };
        for row in rows {
            let RowKey::Ix(ix) = row.key else {
                continue;
            };
            let cell = |name: &str| CellAddr { section: Some(key.clone()), row: Some(row.key.clone()), cell: CellName::new(name) };
            // `Visible` is tested against 0, as truth is, and a missing cell reads shown.
            let visible = cx.flag_at(at, &cell("Visible"), true);
            let print = cx.flag_at(at, &cell("Print"), true);
            let colour = match cx.val(at, &cell("Color")) {
                // 255 says the layer has no colour.
                Val::Num(255.0) => None,
                Val::Missing | Val::Text(_) => None,
                _ => cx.colour_at(at, &cell("Color")).map(|color| LayerColour { color, trans: cx.num_at(at, &cell("ColorTrans"), 0.0) }),
            };
            let name_univ = cx.text_at(at, &cell("NameUniv")).filter(|n| !n.is_empty());
            // A row with a `Status` of 1 or 2 and no name is the place a removed layer left: it keeps its number, and a list that names
            // only it names no layer.
            let vacant = matches!(cx.num_at(at, &cell("Status"), 0.0) as i64, 1 | 2) && cx.text_at(at, &cell("Name")).is_none_or(|n| n.is_empty());
            if vacant {
                continue;
            }
            if let Some(name) = &name_univ {
                table.names.entry(Arc::clone(name)).and_modify(|low| *low = (*low).min(ix)).or_insert(ix);
            }
            table.rows.insert(ix, LayerRow { visible, print, colour, name_univ });
        }
        table
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// The row whose `NameUniv` is `name`: the lowest row number when more than one holds it.
    pub(super) fn by_name(&self, name: &str) -> Option<u32> {
        self.names.get(name).copied()
    }

    /// What the list `members` (row numbers of this table) makes of a shape. On screen a shape is drawn when a listed layer is visible; on
    /// paper (`print`) when a listed layer has `Print` not 0, whether it is visible or not.
    pub(crate) fn verdict(&self, members: &[u32], print: bool) -> Verdict {
        let rows: Vec<&LayerRow> = members.iter().filter_map(|ix| self.rows.get(ix)).collect();
        // Nothing that names a row is on no layer: drawn, with its own colours.
        if rows.is_empty() {
            return Verdict::PLAIN;
        }
        let drawn = rows.iter().any(|r| if print { r.print } else { r.visible });
        // Exactly one layer, and it has a colour.
        let colour = match rows.as_slice() {
            [only] if drawn => only.colour,
            _ => None,
        };
        Verdict { drawn, colour }
    }
}
