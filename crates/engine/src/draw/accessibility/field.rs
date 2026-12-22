//! Which text of a sheet a finding is about.

/// Which text of a sheet a finding is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Title,
    Description,
    Both,
}

impl Field {
    pub const fn word(self) -> &'static str {
        match self {
            Field::Title => "title",
            Field::Description => "description",
            Field::Both => "both",
        }
    }
}
