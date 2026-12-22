//! The faces of one container seen so far, each as the text it is written as, up to [`MOST_FACE_BYTES`] of them.

use diacraft_container::xml::{El, write_element};
use std::collections::HashSet;

/// The most bytes of faces compared for their sameness: past it the rest are kept as they are, which only reports more.
const MOST_FACE_BYTES: usize = 8 * 1024 * 1024;

/// The faces of one container seen so far, each as the text it is written as, up to [`MOST_FACE_BYTES`] of them.
#[derive(Default)]
pub(super) struct Faces {
    known: HashSet<Vec<u8>>,
    spent: usize,
}

impl Faces {
    /// Whether `child` is written exactly as one seen before (the same face twice is one: a producer and our own converter declare a face in both parts), and
    /// remembers it when it is not.
    pub(super) fn repeats(&mut self, child: &El) -> bool {
        let mut text = Vec::new();
        if write_element(&mut text, child).is_err() {
            return false;
        }
        if self.known.contains(&text) {
            return true;
        }
        if self.spent.saturating_add(text.len()) <= MOST_FACE_BYTES {
            self.spent += text.len();
            self.known.insert(text);
        }
        false
    }
}
