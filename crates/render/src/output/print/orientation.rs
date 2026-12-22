//! Which way a sheet comes out of the printer.

/// Which way a sheet comes out of the printer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Orientation {
    Portrait,
    Landscape,
}

impl Orientation {
    /// The orientation of a rectangle: landscape when it is wider than tall (a page has no orientation cell). A
    /// square is portrait.
    pub fn of(width: f64, height: f64) -> Orientation {
        if width > height { Orientation::Landscape } else { Orientation::Portrait }
    }

    /// `portrait` or `landscape`.
    pub fn name(self) -> &'static str {
        match self {
            Orientation::Portrait => "portrait",
            Orientation::Landscape => "landscape",
        }
    }

    /// The orientation a word names, in any case.
    pub fn parse(text: &str) -> Option<Orientation> {
        match text.trim().to_ascii_lowercase().as_str() {
            "portrait" => Some(Orientation::Portrait),
            "landscape" => Some(Orientation::Landscape),
            _ => None,
        }
    }

    /// What `PrintPageOrientation` holds for it: 1 upright, 2 sideways.
    pub fn print_code(self) -> f64 {
        match self {
            Orientation::Portrait => 1.0,
            Orientation::Landscape => 2.0,
        }
    }
}
