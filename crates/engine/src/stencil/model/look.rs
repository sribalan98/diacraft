//! What a one-dimensional master looks like: its line ends, its pattern and its route (`docs/commands/stencils.md`, "Stencil families").
//!
//! A connector master is data: a line with a solid arrowhead at its end (the Gane-Sarson Data Flow) is one. A [`ConnectorLook`] says which line end
//! sits at the begin and which at the end, the line pattern (and whether the master guards it, as BPMN's flows do), the route and the weight. The
//! cells go on the **master's** shape, and an instance inherits them (an instance holds only what differs), so a drop writes
//! none of them.

mod connector_look;
mod flag;

use diacraft_doc::{Cell, Value};

use crate::stencil::plain;

pub(crate) use connector_look::{ConnectorLook, Route};
pub(crate) use flag::Flag;

/// The line end a custom end (a master of ours or of a file, `USE("...")`) draws as in a plain reader: the number the cell holds for it.
pub(crate) const CUSTOM_END: u8 = 254;

/// The most a line-end number is, before the custom end: the 45 numbered ends run 0 to 45.
#[cfg_attr(not(test), expect(dead_code, reason = "read by the catalogue's tests"))]
pub(crate) const MAX_NUMBERED_END: u8 = 45;

/// What sits at one end of a connector master.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LineEnd {
    /// No mark: the cell holds 0.
    None,
    /// One of the numbers.
    Number(u8),
    /// A formula of the shape's Shape Data (a crow's foot cardinality, BPMN's condition), with the number it gives for the Shape Data the master holds.
    Formula { formula: &'static str, value: u8 },
    /// A hidden master of ours drawn as the end (`USE("<name>")`, which holds the custom number [`CUSTOM_END`]). `id` is the built-in master's id, which the connector `brings`.
    Master { id: &'static str, name: &'static str },
}

impl LineEnd {
    /// The number the end's cell resolves to.
    pub(crate) fn number(&self) -> u8 {
        match self {
            LineEnd::None => 0,
            LineEnd::Number(n) => *n,
            LineEnd::Formula { value, .. } => *value,
            LineEnd::Master { .. } => CUSTOM_END,
        }
    }

    /// The cell: a plain number, or a formula with the value it gives.
    fn cell(&self) -> Cell {
        match self {
            LineEnd::None => plain(0.0),
            LineEnd::Number(n) => plain(f64::from(*n)),
            LineEnd::Formula { formula, value } => Cell::with_formula(formula, Some(Value::from_text(&value.to_string()))),
            LineEnd::Master { name, .. } => {
                Cell::with_formula(&format!("USE(\"{}\")", name.replace('"', "\"\"")), Some(Value::from_text(&CUSTOM_END.to_string())))
            }
        }
    }

    /// Whether the end is in the set a catalogue master may hold: a number gives, a formula whose value is one, or a master of ours (the custom number).
    #[cfg_attr(not(test), expect(dead_code, reason = "read by the catalogue's tests"))]
    pub(crate) fn is_known(&self) -> bool {
        self.number() <= MAX_NUMBERED_END || matches!(self, LineEnd::Master { .. })
    }
}
