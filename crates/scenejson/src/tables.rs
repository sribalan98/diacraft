//! The tables the reader and the writer share: font families, line ends and dash patterns.

/// Every font family the source editor has a number for (4 is unused).
pub(crate) const FAMILIES: [Family; 9] = [
    Family { number: 1, name: "Virgil", line_height: 1.25 },
    Family { number: 2, name: "Helvetica", line_height: 1.15 },
    Family { number: 3, name: "Cascadia", line_height: 1.2 },
    Family { number: 5, name: "Excalifont", line_height: 1.25 },
    Family { number: 6, name: "Nunito", line_height: 1.25 },
    Family { number: 7, name: "Lilita One", line_height: 1.15 },
    Family { number: 8, name: "Comic Shanns", line_height: 1.25 },
    Family { number: 9, name: "Liberation Sans", line_height: 1.15 },
    Family { number: 10, name: "Assistant", line_height: 1.25 },
];

/// The family of a text whose face has none in [`FAMILIES`].
pub(crate) const OTHERWISE_FAMILY: &Family = &Family { number: 9, name: "Liberation Sans", line_height: 1.15 };

/// The line height of a text whose family has no number.
pub(crate) const OTHER_LINE_HEIGHT: f64 = 1.25;

/// The least and the largest `fontSize` that is read, px. A number outside such a range is read as the usual one.
pub(crate) const SIZES: [f64; 2] = [1., 10_000.];
pub(crate) const USUAL_SIZE: f64 = 20.;
/// The least and the largest `lineHeight`.
pub(crate) const LINE_HEIGHTS: [f64; 2] = [0.1, 10.];
/// The largest `strokeWidth`, px.
pub(crate) const WIDEST_STROKE: f64 = 10_000.;

/// Every line end the source editor draws. Its bar is at the very end of the line, where the crossbar 24 sits 1.5 line weights back, and no solid long diamond is
/// among a drawing's line ends.
pub(crate) const HEADS: [Head; 14] = [
    head("arrow", None, 1, false),
    head("bar", None, 24, true),
    head("cardinality_one", Some("crowfoot_one"), 24, false),
    head("circle", Some("dot"), 10, false),
    head("circle_outline", None, 20, false),
    head("triangle", None, 4, false),
    head("triangle_outline", None, 16, false),
    head("diamond_outline", None, 22, false),
    head("diamond", None, 22, true),
    head("cardinality_exactly_one", None, 25, false),
    head("cardinality_many", Some("crowfoot_many"), 27, false),
    head("cardinality_one_or_many", Some("crowfoot_one_or_many"), 28, false),
    head("cardinality_zero_or_one", None, 30, false),
    head("cardinality_zero_or_many", None, 29, false),
];

/// The other line ends of a drawing that a kind of the editor's draws as it is, and the nearest kind for each of the rest.
const SAME_ENDS: [(u8, &str); 2] = [(42, "circle"), (41, "circle_outline")];

const NEAREST_ENDS: [(&[u8], &str); 7] = [
    (&[2, 5, 6, 8, 13, 39], "triangle"),
    (&[14, 15, 17, 18, 19, 40], "triangle_outline"),
    (&[11], "diamond"),
    (&[21, 34, 38], "diamond_outline"),
    (&[9, 23], "bar"),
    (&[26], "cardinality_exactly_one"),
    (&[31, 32, 33, 35, 36, 37], "cardinality_zero_or_one"),
];

/// A font family the source editor has a number for, and the line height, in font sizes, of a text in it that names none.
pub(crate) struct Family {
    pub number: u8,
    pub name: &'static str,
    pub line_height: f64,
}

/// A line end the source editor draws, and the line end of a drawing it opens as.
pub(crate) struct Head {
    pub name: &'static str,
    /// What files of before call it, where that is another name.
    pub older: Option<&'static str>,
    /// `BeginArrow` or `EndArrow`.
    pub end: u8,
    /// Whether that line end looks otherwise, which the import says. Such a row is not the one a drawing's line end is written by.
    pub nearest: bool,
}

/// How a line is drawn: whole, in dashes or in dots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Dash {
    #[default]
    Solid,
    Dashed,
    Dotted,
}

impl Dash {
    pub(crate) const NAMES: [&str; 3] = ["solid", "dashed", "dotted"];
    /// The `strokeStyle` that says it.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Dash::Solid => "solid",
            Dash::Dashed => "dashed",
            Dash::Dotted => "dotted",
        }
    }
    /// What a `strokeStyle` says; any other word is a whole line.
    pub(crate) fn called(name: &str) -> Dash {
        match name {
            "dashed" => Dash::Dashed,
            "dotted" => Dash::Dotted,
            _ => Dash::Solid,
        }
    }
    /// The `LinePattern` it opens as.
    pub(crate) fn pattern(self) -> f64 {
        match self {
            Dash::Solid => 1.,
            Dash::Dashed => 2.,
            Dash::Dotted => 3.,
        }
    }
    /// What draws the `LinePattern` `pattern` of a drawing, and whether that is only near it: a pattern that mixes dashes and dots, and a person's own.
    pub fn of_pattern(pattern: f64) -> (Dash, bool) {
        match pattern {
            1. => (Dash::Solid, false),
            p if [2., 7., 8., 9., 14., 15., 16., 21., 22., 23.].contains(&p) => (Dash::Dashed, false),
            p if [3., 10., 17.].contains(&p) => (Dash::Dotted, false),
            _ => (Dash::Dashed, true),
        }
    }
}

/// The family of the number `number`.
pub(crate) fn family(number: f64) -> Option<&'static Family> {
    FAMILIES.iter().find(|f| f64::from(f.number).to_bits() == number.to_bits())
}

/// The family called `name`.
pub(crate) fn family_called(name: &str) -> Option<&'static Family> {
    FAMILIES.iter().find(|f| f.name == name)
}

const fn head(name: &'static str, older: Option<&'static str>, end: u8, nearest: bool) -> Head {
    Head { name, older, end, nearest }
}

/// The line end called `name`, by the name of today or an older one.
pub(crate) fn head_called(name: &str) -> Option<&'static Head> {
    HEADS.iter().find(|h| h.name == name || h.older == Some(name))
}

/// What draws the line end `end` of a drawing, `None` for no line end at all, and whether it is only the nearest kind. A line end of a number this table does not
/// hold, or a person's own, is an `arrow`.
pub(crate) fn head_for(end: f64) -> (Option<&'static str>, bool) {
    if end == 0.0 {
        return (None, false);
    }
    let is = |n: &u8| f64::from(*n) == end;
    if let Some(exact) = HEADS.iter().find(|h| !h.nearest && is(&h.end)) {
        return (Some(exact.name), false);
    }
    if let Some((_, name)) = SAME_ENDS.iter().find(|(n, _)| is(n)) {
        return (Some(name), false);
    }
    let nearest = NEAREST_ENDS.iter().find(|(ends, _)| ends.iter().any(is));
    (Some(nearest.map_or("arrow", |(_, name)| name)), true)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/scenejson/src/tables/tests.rs"]
mod tests;
