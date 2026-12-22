//! The layout of a gradient, the three families of `FillGradientDir`.

/// The layout of a gradient, the three families of `FillGradientDir`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GradientKind {
    Linear,
    Radial,
    Rectangular,
    Path,
}

impl GradientKind {
    pub fn word(self) -> &'static str {
        match self {
            GradientKind::Linear => "linear",
            GradientKind::Radial => "radial",
            GradientKind::Rectangular => "rectangular",
            GradientKind::Path => "path",
        }
    }

    pub fn from_word(word: &str) -> Option<GradientKind> {
        [GradientKind::Linear, GradientKind::Radial, GradientKind::Rectangular, GradientKind::Path]
            .into_iter()
            .find(|k| k.word().eq_ignore_ascii_case(word))
    }

    /// The kind a `FillGradientDir` number is (13 and any number past it read as the path).
    pub fn of_dir(dir: u8) -> GradientKind {
        match dir {
            0 => GradientKind::Linear,
            1..=7 => GradientKind::Radial,
            8..=12 => GradientKind::Rectangular,
            _ => GradientKind::Path,
        }
    }

    /// The `FillGradientDir` of this kind that starts at `origin` (`centre`, a corner `top_left`, `top_right`, `bottom_left`, `bottom_right`, or for a radial one
    /// also the middle of an edge `top` or `bottom`), by the table. `None` for an origin the kind has none of.
    pub fn dir_at(self, origin: &str) -> Option<u8> {
        let origin = origin.to_ascii_lowercase();
        let origin = origin.as_str();
        match self {
            GradientKind::Linear | GradientKind::Path => Some(if self == GradientKind::Linear { 0 } else { 13 }),
            GradientKind::Radial => match origin {
                "bottom_right" => Some(1),
                "bottom_left" => Some(2),
                "center" | "centre" => Some(3),
                "bottom" => Some(4),
                "top" => Some(5),
                "top_right" => Some(6),
                "top_left" => Some(7),
                _ => None,
            },
            GradientKind::Rectangular => match origin {
                "bottom_right" => Some(8),
                "bottom_left" => Some(9),
                "center" | "centre" => Some(10),
                "top_right" => Some(11),
                "top_left" => Some(12),
                _ => None,
            },
        }
    }

    /// The origin of a `FillGradientDir`, as [`GradientKind::dir_at`] takes it (`""` for the linear and the path layouts).
    pub fn origin_of(dir: u8) -> &'static str {
        match dir {
            1 | 8 => "bottom_right",
            2 | 9 => "bottom_left",
            3 | 10 => "center",
            4 => "bottom",
            5 => "top",
            6 | 11 => "top_right",
            7 | 12 => "top_left",
            _ => "",
        }
    }
}
