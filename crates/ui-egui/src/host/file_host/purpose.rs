//! What a name card is for.

/// What a name card is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Purpose {
    /// Save As (and Save of a drawing with no file).
    Save,
    /// Save a stencil that has no file, for the question before the window closes.
    SaveStencil,
    /// Export a page as a picture.
    Export,
    /// Save what would be printed as a PDF.
    PrintPdf,
}

impl Purpose {
    pub(super) fn heading(self) -> &'static str {
        match self {
            Purpose::Save => "Save the drawing",
            Purpose::SaveStencil => "Save the stencil",
            Purpose::Export => "Export",
            Purpose::PrintPdf => "Save what would be printed as a PDF",
        }
    }
}
