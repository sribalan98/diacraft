//! The renderer and one frame: what the renderer keeps between frames, the walk of a page, drawing on several threads, the pixels a frame gives and
//! what it leaves out, how it is seen, the clock and the caps it is held to.

pub mod limits;

pub(super) mod clock;
pub(super) mod frame;
pub(super) mod par;
pub(super) mod rendered;
pub(super) mod renderer;
pub(super) mod skips;
pub(super) mod view;
