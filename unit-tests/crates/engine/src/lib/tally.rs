//! Work tallies for tests: the characters `shown` looked at, the resolvers a page made and the counts of what the formatting commands do, each a bound that does not depend on the speed of the machine.

#[path = "tally/core.rs"]
pub(crate) mod core;

#[path = "tally/draw.rs"]
pub(crate) mod draw;

#[path = "tally/io.rs"]
pub(crate) mod io;

#[path = "tally/snap.rs"]
pub(crate) mod snap;

#[path = "tally/stencil.rs"]
pub(crate) mod stencil;
