//! One row of a master's shortcut menu.

/// What choosing a shortcut-menu item does. Each is one of the shared typed behaviours: no formula of a file is worked out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Effect {
    /// The Shape Data window (`DOCMD(1312)`) for these rows.
    ShapeData(&'static [&'static str]),
    /// The line-ends pane of the shape.
    LineEnds,
    /// A radio item: `User.<cell>` becomes `value`.
    Choose { cell: &'static str, value: f64 },
    /// `User.<cell>` turned over.
    Toggle { cell: &'static str },
    /// `User.<cell>` stepped by `by` between `low` and `high`.
    Step { cell: &'static str, by: i16, low: u16, high: High },
    /// The control handles put back on the line: Set As Straight Line.
    Straighten(Straight),
    /// The two extension lines of the automatic dimension made as long as each other.
    EvenExtensions,
    /// DiaCraft's dialog that picks the data rows a data callout shows.
    CalloutFields,
}

/// Which handles Set As Straight Line puts back on the line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Straight {
    /// The one handle of a bowed line.
    Bow,
    /// The two handles of a wavy one.
    Waves,
}

/// The upper end of a step: a number, or another `User` cell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum High {
    Fixed(u16),
    Cell(&'static str),
}

/// One row of a master's shortcut menu.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Item {
    pub row: &'static str,
    /// The text of the menu item; a leading `%` puts it at the bottom.
    pub menu: &'static str,
    /// `None` for a separator line or an item whose effect is not known.
    pub effect: Option<Effect>,
    /// Whether the item carries a mark when the shape is dropped.
    pub checked: bool,
    /// The row is not shown.
    pub hidden: bool,
}

impl Item {
    /// The item carries a mark when the shape is dropped (the radio item chosen, or a switch that is on).
    pub(in crate::stencil::families::tables::family_extras) const fn marked(mut self) -> Item {
        self.checked = true;
        self
    }
}
