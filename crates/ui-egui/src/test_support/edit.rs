//! What the editing code tells the tests' support: the open text box's block, and the shapes a hit test asked about. In the program, the hooks
//! do nothing.

use std::sync::Arc;

use egui::{Galley, Rect};

/// Where the tests' support keeps `block`, the shape's text block the open box drew `galley` in: the program does nothing with it.
pub(crate) fn text_block_drawn(_galley: &Arc<Galley>, _block: Rect) {}

/// Counts a shape `Item::hit` was asked about: the program counts nothing.
pub(crate) fn hit_asked() {}
