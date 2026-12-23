//! A picture that could not be drawn: a shape that shows it, in words, how many more do, and its kind.

use diacraft_doc::standin::Original;

/// A picture that could not be drawn: a shape that shows it, in words, how many more do, and its kind. One for a picture, whatever the number of shapes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Failure {
    pub shape: String,
    pub more: u64,
    pub kind: Original,
}

impl Failure {
    /// The shapes that show the picture, in words.
    fn shapes(&self) -> String {
        let first = crate::shown(&self.shape, 80);
        match self.more {
            0 => first,
            1 => format!("{first} and 1 more shape"),
            n => format!("{first} and {n} more shapes"),
        }
    }
}

/// What a save says of each picture of `failed` in an `.odg`: the placeholder stands beside the original, which is kept.
pub(crate) fn odg_words(failed: &[Failure]) -> impl Iterator<Item = String> + '_ {
    failed.iter().map(|f| {
        let kind = if f.kind == Original::Svg { "SVG" } else { "WebP" };
        format!("the picture of {} could not be drawn for an .odg file: a placeholder stands beside its {kind}", f.shapes())
    })
}

/// What a save says of each picture of `failed` in a VSDX file (the words).
pub(crate) fn vsdx_words(failed: &[Failure]) -> impl Iterator<Item = String> + '_ {
    failed.iter().map(|f| {
        let kind = if f.kind == Original::Svg { "SVG" } else { "WebP" };
        format!("the picture of {} could not be drawn for a VSDX file: its {kind} rides as DiaCraft's own data", f.shapes())
    })
}
