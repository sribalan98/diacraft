//! The generic family a face's name suggests, for a reader that lacks the face.

/// What a face falls back on in a file read where the face is missing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GenericFamily {
    Monospace,
    Serif,
    SansSerif,
}

/// The generic family of the face named `name`, guessed from the name alone: no font file is read. A name no rule knows is sans-serif, and a
/// monospaced face is monospace whatever else its name says.
pub fn generic_family(name: &str) -> GenericFamily {
    let k = name.to_ascii_lowercase();
    if ["mono", "courier", "hack", "consolas", "cousine", "typewriter"].iter().any(|m| k.contains(m)) {
        GenericFamily::Monospace
    } else if (k.contains("serif") && !k.contains("sans"))
        || ["times", "tinos", "georgia", "cambria", "caladea", "garamond", "palatino"].iter().any(|m| k.contains(m))
    {
        GenericFamily::Serif
    } else {
        GenericFamily::SansSerif
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/lettering/face/generic_family/tests.rs"]
mod tests;
