//! The class of a cell: where its value is looked for, in order, before the default.

use crate::ValueKind;

/// The three style links, and the family of cells each reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Family {
    /// Line cells, leaving out those in a `FillGradient` section.
    Line,
    /// Fill and effect cells, with those in a `FillGradient` section.
    Fill,
    /// Text cells.
    Text,
}

/// The class of a cell: where its value is looked for, in order, before the default.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CellClass {
    /// `shape-only`: local, master.
    ShapeOnly,
    /// `style-any`: local, master, root style.
    ///
    /// The cells of the data and links batch (`Property`, `User`, `Hyperlink`, `MasterSelectors` and `ContentLayout`) are of this class by project
    /// rule: so they resolved while unlisted, and no spec says which sheets MS-VSDX allows these sections on. So are the cells the table lists of the
    /// batches `catalogue-pending.txt` names: the 25 of the `Protection` section, plain numbers, so that a person can set a lock, and `NoAlignBox`,
    /// `NoCtlHandles`, `NoObjHandles` and `UpdateAlignBox`, which turn a selection's marks off or fit its box, so that the ShapeSheet sets them.
    StyleAny,
    /// `fill-family`: local, master, the `FillStyle` chain.
    FillFamily,
    /// `line-family`: local, master, the `LineStyle` chain.
    LineFamily,
    /// `text-family`: local, master, the `TextStyle` chain.
    TextFamily,
    /// `page-sheet`: local, root style.
    PageSheet,
    /// `local-only`: local. A shape's list of layers is its own: no master shape and no style gives it one.
    LocalOnly,
    /// `EnableLineProps`, `EnableFillProps` and `EnableTextProps`: on a style only, read along that style's own link of the
    /// family (our reasoning).
    StyleFlag(Family),
    /// `HideForApply`: on a style only, and the one cell a based-on style does not take: local only.
    StyleLocal,
    /// No batch lists the cell: resolved as `style-any` (local, master, root style, default), so a root style that holds such a cell is found, and
    /// one that does not costs a lookup.
    Unlisted,
}

pub(crate) struct DirectEntry {
    pub name: &'static str,
    pub class: CellClass,
    pub kind: ValueKind,
    pub default_formula: Option<&'static str>,
}

impl CellClass {
    /// The style family a cell of this class takes from a style chain, if it takes one.
    pub fn family(self) -> Option<Family> {
        match self {
            CellClass::FillFamily => Some(Family::Fill),
            CellClass::LineFamily => Some(Family::Line),
            CellClass::TextFamily => Some(Family::Text),
            _ => None,
        }
    }
}
