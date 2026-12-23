//! How an edit spreads: which cells it changed, which cells read them on this page, on other pages and in heirs, and how the results are written back.

pub(crate) mod affected;
pub(crate) mod changes;
pub(crate) mod commit;
pub(crate) mod commit_memory;
pub(crate) mod commit_report;
pub(crate) mod heirs;
pub(crate) mod index;
pub(crate) mod master_literal;
pub(crate) mod pages;
pub(crate) mod unit_write;
pub(crate) mod write_through;
