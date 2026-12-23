//! The integration tests of `propagate`.

pub(crate) mod commit_cases;
pub(crate) mod cross_pages;
pub(crate) mod getref_reads;
pub(crate) mod glue_rows_cost;
pub(crate) mod graph_memory;
pub(crate) mod inheritance;
pub(crate) mod inherited_readers;
pub(crate) mod inherited_values;
pub(crate) mod linked_reads;
pub(crate) mod name_edits;
pub(crate) mod only_if_read;
pub(crate) mod only_if_read_cells;
pub(crate) mod page_readers;
pub(crate) mod parts_of_a_page;
pub(crate) mod scoped;
pub(crate) mod scoped_repeats;
pub(crate) mod scratch_estimate;
pub(crate) mod setf_operand;
pub(crate) mod unpaged_sheets;
pub(crate) mod whole_page;
