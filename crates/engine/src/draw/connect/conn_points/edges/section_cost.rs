//! What a section costs a path function that walks it (`fn_path.rs`, "Cost"): a step for each cell the walk reads, three for each step drawn (the draw and the walk's two) and one for each 512 multiplications of spline work.

/// What a section costs a path function that walks it (`fn_path.rs`, "Cost"): a step for each cell the walk reads, three for each step drawn (the draw and the walk's two) and
/// one for each 512 multiplications of spline work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SectionCost {
    pub ix: Option<u32>,
    /// The cells the walk reads (`cells_read`).
    pub cells: usize,
    pub steps: usize,
    pub curve_work: u64,
}

impl SectionCost {
    /// What one walk of the section is charged, in calc's steps: what the walk reads and draws and the spline work, a fifth more and 64 for the call itself, so that the charge is
    /// never less than the steps a path cell takes (measured: `integration-tests/crates/engine/it/draw/connect/conn_points/conn_points_costs.rs`).
    pub(crate) fn walk(&self) -> u64 {
        let cells = u64::try_from(self.cells).unwrap_or(u64::MAX);
        let steps = u64::try_from(self.steps).unwrap_or(u64::MAX);
        let base = cells.saturating_add(steps.saturating_mul(3)).saturating_add(self.curve_work / 512);
        base.saturating_mul(6).div_ceil(5).saturating_add(64)
    }
}

#[cfg(kani)]
#[path = "../../../../../../../kani-tests/crates/engine/src/draw/connect/conn_points/edges/section_cost/kani_proofs.rs"]
mod kani_proofs;
