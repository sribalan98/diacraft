//! DiaCraft's 20 named dash styles: the recipes of the two connector line-style boards, rebuilt as dash arrays.
//!
//! The designs are DiaCraft's own, drawn with AI help from the project's own prompts and rebuilt here in Rust; each has a provenance row in
//! `ATTRIBUTION.md`. An array is marks and gaps in line weights, alternating, starting with a
//! mark at the first vertex. A mark is the length drawn along the path: a round cap adds half a weight past each end, as an SVG
//! `stroke-dasharray` and the boards do, and a flat cap adds nothing, so `[2, 4]` with round caps shows three weights of ink and three of
//! paper. A dash restarts at each `MoveTo` and runs on around corners (DiaCraft's rule). How a shape
//! carries a style, and why the cells win, is in `docs/commands/format.md` ([`DASH_ROW`], [`DashStyle::stand_in`]).

/// The cap a style is drawn with, as `LineCap` holds it: 0 round, 1 flat (butt).
pub const ROUND: u8 = 0;
/// The flat (butt) cap, `LineCap` 1.
pub const BUTT: u8 = 1;

/// The name of the `User` row that holds a shape's style id; its `Value` cell is the id's text.
pub const DASH_ROW: &str = "DiaCraftDash";

/// The 20 styles in board order.
pub const DASH_STYLES: [DashStyle; 20] = [
    style("reed-pulse", "Reed Pulse", "dashes-01", "R1 C1", &[2.0, 4.0], ROUND, 9),
    style("dune-track", "Dune Track", "dashes-01", "R1 C2", &[7.0, 3.0], BUTT, 2),
    style("harbor-break", "Harbor Break", "dashes-01", "R1 C3", &[15.0, 5.0], BUTT, 16),
    style("silt-speck", "Silt Speck", "dashes-01", "R1 C4", &[1.0, 8.0], ROUND, 17),
    style("ink-stitch", "Ink Stitch", "dashes-01", "R2 C1", &[4.0, 4.0], BUTT, 9),
    style("sand-ripple", "Sand Ripple", "dashes-01", "R2 C2", &[8.0, 2.0, 2.0, 2.0], ROUND, 4),
    style("rook-cadence", "Rook Cadence", "dashes-01", "R2 C3", &[12.0, 3.0, 2.0, 3.0], BUTT, 14),
    style("ferry-wake", "Ferry Wake", "dashes-01", "R2 C4", &[18.0, 4.0, 4.0, 4.0], ROUND, 7),
    style("twin-pebble", "Twin Pebble", "dashes-01", "R3 C1", &[2.0, 2.0, 2.0, 8.0], ROUND, 11),
    style("narrows-beat", "Narrows Beat", "dashes-01", "R3 C2", &[10.0, 2.0, 6.0, 2.0], BUTT, 14),
    style("mica-triplet", "Mica Triplet", "dashes-01", "R3 C3", &[3.0, 2.0, 3.0, 2.0, 3.0, 7.0], BUTT, 13),
    style("folio-fold", "Folio Fold", "dashes-02", "R1 C1", &[14.0, 3.0, 3.0, 3.0, 3.0, 3.0], BUTT, 15),
    style("sedge-braid", "Sedge Braid", "dashes-02", "R1 C2", &[7.0, 2.0, 2.0, 2.0, 2.0, 5.0], ROUND, 5),
    style("pearl-passage", "Pearl Passage", "dashes-02", "R1 C3", &[1.0, 3.0, 1.0, 9.0], ROUND, 10),
    style("tern-rhythm", "Tern Rhythm", "dashes-02", "R2 C1", &[4.0, 3.0, 12.0, 3.0, 4.0, 7.0], BUTT, 8),
    style("barley-step", "Barley Step", "dashes-02", "R2 C2", &[3.0, 2.0, 6.0, 2.0, 9.0, 4.0], BUTT, 6),
    style("ebb-ledger", "Ebb Ledger", "dashes-02", "R2 C3", &[16.0, 4.0, 8.0, 4.0, 4.0, 4.0], BUTT, 8),
    style("pond-echo", "Pond Echo", "dashes-02", "R3 C1", &[6.0, 3.0, 6.0, 9.0], ROUND, 2),
    style("brine-meter", "Brine Meter", "dashes-02", "R3 C2", &[20.0, 4.0, 2.0, 4.0, 2.0, 4.0], ROUND, 5),
    style("jetty-chain", "Jetty Chain", "dashes-02", "R3 C3", &[8.0, 2.0, 8.0, 2.0, 2.0, 6.0], BUTT, 13),
];

/// One of DiaCraft's dash styles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DashStyle {
    /// The stable id: what `shape.format`'s `dash_style` takes and what a shape holds. Never reused and never renamed.
    pub id: &'static str,
    /// The name the picker shows.
    pub name: &'static str,
    /// The recipe board the style was rebuilt from (`dashes-01`, `dashes-02`).
    pub board: &'static str,
    /// The cell of the board (`R1 C1` is the first row's first).
    pub position: &'static str,
    /// Marks and gaps in line weights, alternating.
    pub array: &'static [f64],
    /// [`ROUND`] or [`BUTT`].
    pub cap: u8,
    /// The `LinePattern` (a row of the table) that stands for the style in a file: what another program draws.
    pub stand_in: u8,
}

impl DashStyle {
    /// The array in the form the lists take, **as a round or projecting cap reads it** (a flat cap's marks are a weight longer and its gaps a weight shorter): the stroke
    /// planner turns it into the cap the line actually has. A round style is its own array; a flat one is each mark a weight shorter and each gap a weight longer (a mark never below 0).
    pub(crate) fn round_form(&self) -> impl Iterator<Item = f64> + '_ {
        let flat = self.cap == BUTT;
        self.array.iter().enumerate().map(move |(i, &n)| match (flat, i % 2 == 0) {
            (false, _) => n,
            (true, true) => (n - 1.0).max(0.0),
            (true, false) => n + 1.0,
        })
    }
}

const fn style(
    id: &'static str,
    name: &'static str,
    board: &'static str,
    position: &'static str,
    array: &'static [f64],
    cap: u8,
    stand_in: u8,
) -> DashStyle {
    DashStyle { id, name, board, position, array, cap, stand_in }
}

/// The style of the id `id`, exactly (ids are lower case).
#[must_use]
pub fn dash_style(id: &str) -> Option<&'static DashStyle> {
    DASH_STYLES.iter().find(|s| s.id == id)
}
