//! What `--color` says.

/// What `--color` says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum When {
    /// The environment and the stream decide.
    #[default]
    Auto,
    Always,
    Never,
}

impl When {
    /// The words `--color` takes, in the order the help lists them.
    pub const WORDS: [&'static str; 3] = ["auto", "always", "never"];

    /// The choice a word names: exactly, in lower case.
    pub fn of(word: &str) -> Option<When> {
        match word {
            "auto" => Some(When::Auto),
            "always" => Some(When::Always),
            "never" => Some(When::Never),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/apps/diacraft-cli/src/term/when/tests.rs"]
mod tests;
