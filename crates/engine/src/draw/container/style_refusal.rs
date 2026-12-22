use super::{DESIGNS, Problem, STYLES};

/// The refusal of a name that is no style, which lists both sets.
pub(super) fn no_style(name: &str) -> Problem {
    let known: Vec<&str> = STYLES.iter().map(|s| s.id).chain(DESIGNS.iter().map(|d| d.id)).collect();
    Problem::bad(format!("no container style `{}`: the gallery has {}", crate::error::shown(name), known.join(", ")))
}
