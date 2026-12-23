//! The looks of a flowchart's styles, by their places.

use super::Look;
use diacraft_mermaid::{Notes, Style};

/// The looks of a flowchart's styles, by their places. Each colour is read, and counted when it is none, once.
pub(in crate::io::formats::mermaidfile) struct Looks(Vec<Look>);

impl Looks {
    pub(in crate::io::formats::mermaidfile) fn of(styles: &[Style], notes: &mut Notes) -> Looks {
        Looks(styles.iter().map(|style| Look::of(style, notes)).collect())
    }

    /// The look of what has the styles at `places`, a later one over an earlier.
    pub(in crate::io::formats::mermaidfile) fn together(&self, places: &[usize]) -> Look {
        places.iter().filter_map(|place| self.0.get(*place)).fold(Look::default(), |look, later| look.under(*later))
    }
}
