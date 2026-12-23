//! An error from the writer or from the page, in one type for `craft-pdf`'s guard.

use craft_pdf::write;
use diacraft_render::export::ExportError;

/// An error from the writer or from the page, in one type for `craft-pdf`'s guard.
pub(super) struct Failure(pub(super) ExportError);

impl From<write::WriteError> for Failure {
    fn from(e: write::WriteError) -> Failure {
        Failure(ExportError::Encode(e.to_string()))
    }
}

impl From<ExportError> for Failure {
    fn from(e: ExportError) -> Failure {
        Failure(e)
    }
}
