//! The look of a connector that draws no line: its style says that it has none.
//!
//! A connector with no outline (or with one that is hidden) draws nothing in DiaCraft, and another program that opens the `.odg` routes a line of its own between its ends.
//! `draw:stroke="none"` keeps that line from sight. The pattern the connector holds rides in DiaCraft's data, with the reader's own cell for the attribute as what it
//! rests on, so that a line another program gives the connector is seen when the file is read again.

use diacraft_doc::{Cell, Sheet, Value};

use crate::ext::native::Display;
use crate::read::values::names::Ns;
use crate::write::styling::stylemap::{GRAPHIC, Op, Val};

/// The cell of the attribute `draw:stroke`.
const PATTERN: &str = "LinePattern";

/// Makes the style `ops` of the connector whose own sheet is `sheet` say that it has no line, and the pattern of the model carried: it is no longer among the cells written natively (`names`), and
/// `display` says what the reader makes of the attribute.
pub(super) fn say_none(sheet: &Sheet, ops: &mut Vec<Op>, names: &mut Vec<&'static str>, display: &mut Display) {
    let said = |op: &Op| op.prop == GRAPHIC && op.ns == Ns::Draw && matches!(op.local, "stroke" | "stroke-dash");
    if ops.iter().any(|op| said(op) && op.val == Val::Text("none".to_owned())) {
        return;
    }
    ops.retain(|op| !said(op));
    ops.push(Op { prop: GRAPHIC, ns: Ns::Draw, local: "stroke", val: Val::Text("none".to_owned()) });
    names.retain(|name| *name != PATTERN);
    display.native.push((PATTERN, Value::from_number(0.0).map(Cell::constant)));
    if sheet.cell(PATTERN).is_none() {
        display.adds.push(PATTERN);
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/elements/shapes/connector_text/unseen_line/tests.rs"]
mod tests;
