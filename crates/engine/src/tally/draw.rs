//! Work tallies of drawing as shipped: nothing is counted.

/// Counts `n` rows of a layer table looked at by a lookup.
pub(crate) fn row_looked_at(_n: usize) {}

/// Counts a walk of the page as an edit found it, to look for shapes.
pub(crate) fn old_page_walked() {}

/// Counts `n` walls whose outlines are worked out.
pub(crate) fn walls_worked_out(_n: usize) {}

/// Counts a cell id made for a shape.
pub(crate) fn id_made() {}

/// Counts a shape looked for by its `ID` from the top of a page.
pub(crate) fn find_made() {}

/// Counts a pose read.
pub(crate) fn pose_read() {}

/// Counts a shape's connection points read.
pub(crate) fn point_read() {}

/// Counts a shape visited by a walk of a page.
pub(crate) fn node_walked() {}

/// Counts a settling of an edit.
pub(crate) fn settled() {}

/// Counts a section looked at by the merge of two sheets.
pub(crate) fn merge_step() {}

/// Counts a look at a row by name in a `RowMap`.
pub(crate) fn named_look() {}

/// Counts a shape asked about in a unique list.
pub(crate) fn unique_probe() {}

/// Counts a shape's ties read.
pub(crate) fn tie_read() {}

/// Counts `n` marks of a call scanned while ties are changed.
pub(crate) fn mark_scanned(_n: usize) {}

/// Counts a picture compared with one of the drawing's own.
pub(crate) fn picture_compared() {}

/// Counts a page's layer table read.
pub(crate) fn table_read() {}

/// Counts `n` shapes read from a chunk of the page index.
pub(crate) fn shape_read(_n: usize) {}

/// Counts a `Connect` row read for the ends glued.
pub(crate) fn connect_row_read() {}

/// Counts a shape visited by a walk of a subtree.
pub(crate) fn subtree_node() {}

/// Counts `steps` of the evaluator's budget handed to routings.
pub(crate) fn steps_granted(_steps: u64) {}

/// Counts `n` connectors tried by a routing.
pub(crate) fn connector_attempted(_n: usize) {}

/// Counts `n` connectors given a route.
pub(crate) fn connector_routed(_n: usize) {}

/// Counts `n` steps of the work of grouping or ungrouping.
pub(crate) fn group_step(_n: usize) {}

/// Counts `n` steps of tying a member's cells to its group.
pub(crate) fn tie_step(_n: usize) {}

/// Counts `n` steps of the work of refitting groups.
pub(crate) fn refit_step(_n: usize) {}

/// Counts `n` `Connect` rows passed over to find the glued ends of a refit.
pub(crate) fn refit_connect_read(_n: usize) {}

/// Counts a commit of the cells a refit wrote.
pub(crate) fn refit_commit() {}

/// Counts `steps` of the evaluator a refit's commit took.
pub(crate) fn refit_commit_step(_steps: u64) {}

/// Counts `n` points of a group's own content carried by a refit.
pub(crate) fn own_point_written(_n: usize) {}

/// Counts a read of the positions of a page.
pub(crate) fn position_read() {}

/// Counts `n` pairs of legs tested by a rebuild for a crossing.
pub(crate) fn pair_tested(_n: u64) {}

/// Counts a connector's route written by a rebuild's jumps.
pub(crate) fn jump_route_written() {}

/// Counts a reference made to a member while a walk reads a group.
pub(crate) fn member_ref() {}

/// Counts a `Connect` row read for the glue of the connectors tested.
pub(crate) fn route_connect_row_read() {}

/// Counts a row of a section scanned by the check for a shown path.
pub(crate) fn path_row_scanned() {}

/// Counts a formula parsed for the shapes it names by `ID`.
pub(crate) fn formula_parsed() {}

/// Counts a call into a sweep of the path library.
pub(crate) fn sweep_called() {}
