//! A window that floats over the drawing: where it stands, how its title moves it, and the frame that draws it.
//!
//! The Shapes window and every task pane but Help share this one frame. [`Place`] holds a window's corner and size and keeps it whole inside the program's
//! window; [`Floats`] holds the windows that float and where each last stood; `title_input` turns a drag of a title into a move, a float or a dock; [`show`] draws
//! the window over the drawing, with edges that size it. A new kind of window is a variant of [`Window`] with its word, title and least size, drawn by `float_frame`.

mod frame;
mod glue;
mod place;
mod title;
mod windows;

pub use place::{Edges, Place};
pub use windows::{Floats, Window};

pub(crate) use frame::show;
pub(crate) use glue::FloatAsk;
pub(crate) use title::{Gesture, title_input};

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/window/inner_window/tests.rs"]
mod tests;
