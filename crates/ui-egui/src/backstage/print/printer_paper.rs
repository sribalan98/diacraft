//! The sheets a job to a printer sends: each page on its own paper.
//!
//! Every sheet is its page's paper: the PDF's page has that size, which the Windows spooler reads, and a CUPS job names it with `media=` where CUPS has a
//! name for the size. A printer that lacks the paper brings no warning here: the pages go as planned and the spooler answers. **This is the one place for
//! that rule.**

use diacraft_engine::doc::Document;
use diacraft_engine::print::{JobPlan, Pages, PrintError, PrintOrigin, plan_with_origin};

use super::PrintJob;

/// The plan of `pages` that `_job`'s printer is sent.
pub(super) fn plan(document: &Document, pages: Pages, origin: &PrintOrigin, _job: &PrintJob) -> Result<JobPlan, PrintError> {
    plan_with_origin(document, pages, origin)
}
