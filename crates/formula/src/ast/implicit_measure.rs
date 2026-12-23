//! The five measures an implicit unit names: `A` angle, `D` drawing, `E` duration, `P` page, `T` type.

/// The five measures an implicit unit names: `A` angle, `D` drawing, `E` duration, `P` page, `T` type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImplicitMeasure {
    /// `A`.
    Angle,
    /// `D`.
    Drawing,
    /// `E`.
    Duration,
    /// `P`.
    Page,
    /// `T`.
    Type,
}

impl ImplicitMeasure {
    /// The flag letter, in capitals.
    pub fn flag(self) -> char {
        match self {
            ImplicitMeasure::Angle => 'A',
            ImplicitMeasure::Drawing => 'D',
            ImplicitMeasure::Duration => 'E',
            ImplicitMeasure::Page => 'P',
            ImplicitMeasure::Type => 'T',
        }
    }

    /// The measure a flag letter names, in either case.
    pub fn from_flag(c: char) -> Option<ImplicitMeasure> {
        match c.to_ascii_uppercase() {
            'A' => Some(ImplicitMeasure::Angle),
            'D' => Some(ImplicitMeasure::Drawing),
            'E' => Some(ImplicitMeasure::Duration),
            'P' => Some(ImplicitMeasure::Page),
            'T' => Some(ImplicitMeasure::Type),
            _ => None,
        }
    }
}
