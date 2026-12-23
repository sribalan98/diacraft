//! What a save changes and where: the model against the file as it reads, the pages of the one matched with the pages of the other, the edits
//! planned page by page, what each page's splice leaves for the checks.

pub(super) mod compare;
pub(super) mod edited_tag;
pub(super) mod file_form;
pub(super) mod page_outputs;
pub(super) mod plan;
pub(super) mod structure;
