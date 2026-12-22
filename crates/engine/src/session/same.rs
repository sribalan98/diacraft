//! Whether two documents are the same drawing.

use diacraft_doc::Document;

/// Whether two documents are the same drawing: equal in every field of the model, by what they hold and not by which allocation. The lists of an edit's copy that the edit did not write to
/// are the same allocations as the document's, and `SharedVec` takes a chunk it shares for the same without a look (a page's shapes, the pages, the masters, the styles), so the look is
/// at what the edit copied: the chunk it wrote to, and the sheets and the small lists of the pages beside it. A number that is not a number (`NaN`) is not equal to itself, so a drawing that
/// holds one is judged changed by an edit that wrote it again: the step is recorded, as it was before this rule, and nothing is lost.
pub(super) fn same_drawing(a: &Document, b: &Document) -> bool {
    a == b
}
