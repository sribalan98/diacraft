//! What the recalculation crate's tests use that the program does not: forgetting the memo and the readings of a change to the page list.

#[path = "test_support/work.rs"]
pub mod work;

use crate::Evaluator;
use crate::PageNames;

impl<'d, 'c> Evaluator<'d, 'c> {
    /// Forgets every cell worked out (the memo of a `Live` evaluation), as after a change to the document.
    pub fn invalidate_memo(&mut self) {
        self.ctx.invalidate();
        self.ties.clear();
        self.glue.clear();
        self.row_names.clear();
        self.row_order.clear();
        self.scheme_groups.clear();
        self.document_language = std::cell::OnceCell::new();
        self.style_reach = None;
    }
}

impl PageNames {
    /// Whether the names of the pages changed: what `PAGENAME()` and `BKGPAGENAME()` read.
    pub fn changed_names(&self) -> bool {
        self.list.names
    }

    /// Whether the order of the pages, their count, which are backgrounds or which background a page shows changed: what `PAGENUMBER()`, `PAGECOUNT()` and `BKGPAGENAME()` read. A page that is only renamed
    /// changes none of them.
    pub fn changed_order(&self) -> bool {
        self.list.order
    }
}
