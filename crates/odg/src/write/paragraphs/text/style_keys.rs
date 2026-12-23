//! The index of the styles of one family that a part holds, by their attributes.

use std::collections::HashMap;

/// The canonical key of each style of one family to its place among the part's definitions. Nothing walks it: a style edited where it stands is a miss
/// when the index is asked (`Editor::existing_style`), since a walk of every key for each edit in place would be quadratic in the edits.
pub(crate) type StyleKeys = HashMap<String, usize>;
