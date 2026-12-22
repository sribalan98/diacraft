//! The dialog's Subdivisions: how finely a ruler is ticked.

/// The dialog's Subdivisions: how finely a ruler is ticked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subdivisions {
    Fine,
    Normal,
    Coarse,
}

impl Subdivisions {
    /// The three, in the order of the dialog's list.
    pub const ALL: [Subdivisions; 3] = [Subdivisions::Fine, Subdivisions::Normal, Subdivisions::Coarse];

    /// The word a command takes and answers.
    pub fn word(self) -> &'static str {
        match self {
            Subdivisions::Fine => "fine",
            Subdivisions::Normal => "normal",
            Subdivisions::Coarse => "coarse",
        }
    }

    /// The caption the dialog's list shows.
    pub fn caption(self) -> &'static str {
        match self {
            Subdivisions::Fine => "Fine",
            Subdivisions::Normal => "Normal",
            Subdivisions::Coarse => "Coarse",
        }
    }

    /// The cell's value.
    pub fn density(self) -> f64 {
        match self {
            Subdivisions::Fine => 32.0,
            Subdivisions::Normal => 16.0,
            Subdivisions::Coarse => 8.0,
        }
    }

    /// The ticks a cell's value is drawn with: rounded, 32 Fine, 8 Coarse, and any other number Normal (as `snap/grid.rs` reads it).
    pub fn of_density(density: f64) -> Subdivisions {
        if !density.is_finite() {
            return Subdivisions::Normal;
        }
        let rounded = density.round();
        if rounded == 32.0 {
            Subdivisions::Fine
        } else if rounded == 8.0 {
            Subdivisions::Coarse
        } else {
            Subdivisions::Normal
        }
    }

    /// The subdivisions a word names, in any case.
    pub fn from_word(word: &str) -> Option<Subdivisions> {
        Subdivisions::ALL.into_iter().find(|k| k.word().eq_ignore_ascii_case(word.trim()))
    }
}
