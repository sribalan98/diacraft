//! A cap this reader applies to what it builds.

use diacraft_sheetxml::LimitKind as SheetKind;

/// A cap this reader applies to what it builds. Each has a class word and the number that was passed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LimitKind {
    Pages,
    Styles,
    Masters,
    /// Shapes in one page or master part, nested ones counted.
    ShapesInAPart,
    /// Shapes in the whole document.
    Shapes,
    /// Levels of nested `Shape` elements.
    ShapeDepth,
    /// Cells in the whole document.
    Cells,
    /// Cells directly under one sheet, section or row.
    CellsInOnePlace,
    SectionsInASheet,
    RowsInASection,
    /// A cell, section or row name past `MAX_NAME_BYTES`.
    NameBytes,
    /// XML items (elements, attributes and text nodes) modelled or kept, over the whole document.
    Items,
    /// Bytes of XML parts parsed, over the whole document.
    XmlBytes,
    /// Entries in the colour table.
    Colors,
    /// Bytes of memory that reading the file would hold at once: the file, the package inflated, the trees of the parts and the model built from them, charged
    /// by the real size of each before it is made (`Limits::max_memory`).
    Memory,
}

impl LimitKind {
    /// The class word.
    pub fn class(self) -> &'static str {
        match self {
            LimitKind::Pages => "too_many_pages",
            LimitKind::Styles => "too_many_styles",
            LimitKind::Masters => "too_many_masters",
            LimitKind::ShapesInAPart => "too_many_shapes_in_a_part",
            LimitKind::Shapes => "too_many_shapes",
            LimitKind::ShapeDepth => "shapes_too_deep",
            LimitKind::Cells => SheetKind::Cells.class(),
            LimitKind::CellsInOnePlace => SheetKind::CellsInOnePlace.class(),
            LimitKind::SectionsInASheet => SheetKind::SectionsInASheet.class(),
            LimitKind::RowsInASection => SheetKind::RowsInASection.class(),
            LimitKind::NameBytes => SheetKind::NameBytes.class(),
            LimitKind::Items => SheetKind::Items.class(),
            LimitKind::XmlBytes => "too_much_xml",
            LimitKind::Colors => "too_many_colors",
            LimitKind::Memory => SheetKind::Bytes.class(),
        }
    }

    /// What the cap counts, in words: `pages`, `shapes`, `cells in one sheet, section or row`.
    pub fn what(self) -> &'static str {
        match self {
            LimitKind::Pages => "pages",
            LimitKind::Styles => "styles",
            LimitKind::Masters => "masters",
            LimitKind::ShapesInAPart => "shapes in one page or master part",
            LimitKind::Shapes => "shapes",
            LimitKind::ShapeDepth => "levels of nested shapes",
            LimitKind::Cells => SheetKind::Cells.what(),
            LimitKind::CellsInOnePlace => SheetKind::CellsInOnePlace.what(),
            LimitKind::SectionsInASheet => SheetKind::SectionsInASheet.what(),
            LimitKind::RowsInASection => SheetKind::RowsInASection.what(),
            LimitKind::NameBytes => SheetKind::NameBytes.what(),
            LimitKind::Items => SheetKind::Items.what(),
            LimitKind::XmlBytes => "bytes of XML in the parts of the document",
            LimitKind::Colors => "entries in the colour table",
            LimitKind::Memory => SheetKind::Bytes.what(),
        }
    }
}

/// The caps the sheet codec applies are its own; the class words and the wording are written there, once.
impl From<SheetKind> for LimitKind {
    fn from(kind: SheetKind) -> LimitKind {
        match kind {
            SheetKind::Cells => LimitKind::Cells,
            SheetKind::CellsInOnePlace => LimitKind::CellsInOnePlace,
            SheetKind::SectionsInASheet => LimitKind::SectionsInASheet,
            SheetKind::RowsInASection => LimitKind::RowsInASection,
            SheetKind::NameBytes => LimitKind::NameBytes,
            SheetKind::Items => LimitKind::Items,
            SheetKind::Bytes => LimitKind::Memory,
        }
    }
}
