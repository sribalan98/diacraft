//! The colour names of X11, as Graphviz writes and reads them: a DOT colour given by name is one of these unless the file names another scheme.
//!
//! The table is X.Org's `rgb.txt`, folded (`docs/provenance.md` has the repository, the commit and what changed; `NOTICE` keeps the file's two notices). Some names are CSS names with
//! another value, `green` among them, so the two tables are kept apart ([`super::css_named`]).

mod table;

use table::NAMED;

/// Longest name in the table; anything longer can't match.
const LONGEST: usize = 20;

/// The opaque sRGB bytes of an X11 colour name, in any case of ASCII letters. Anything else, white space and `-` included, makes no name. The names that mean no colour
/// (`transparent`, `none`, `invis`) are not in the table: their reader gives them their meaning.
pub fn lookup(name: &str) -> Option<[u8; 3]> {
    if name.len() > LONGEST {
        return None;
    }
    let mut key = [0u8; LONGEST];
    for (slot, byte) in key.iter_mut().zip(name.bytes()) {
        *slot = byte.to_ascii_lowercase();
    }
    let key = key.get(..name.len())?;
    NAMED.binary_search_by(|(known, _)| known.as_bytes().cmp(key)).ok().and_then(|i| NAMED.get(i)).map(|(_, rgb)| *rgb)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/color/src/x11_names/tests.rs"]
mod tests;
