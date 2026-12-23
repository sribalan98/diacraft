//! One member a build makes: a box with its words.

/// One member a build makes: a box with its words.
#[derive(Clone, Debug)]
pub(crate) struct Cellbox {
    /// Its middle and its size in the group's frame, inches.
    pub at: (f64, f64),
    pub size: (f64, f64),
    pub text: String,
    /// Text size in points.
    pub points: f64,
    /// Horizontal and vertical alignment: 0 left or top, 1 centre or middle, 2 right or bottom.
    pub align: (u8, u8),
    /// The fill: `None` for none, else a colour `#RRGGBB`.
    pub fill: Option<String>,
    /// The line weight in points; 0 for no line.
    pub line_pt: f64,
    /// `User` rows: name and a number.
    pub user: Vec<(&'static str, f64)>,
    /// Bold words.
    pub bold: bool,
}

impl Cellbox {
    pub(crate) fn new(at: (f64, f64), size: (f64, f64), text: impl Into<String>) -> Cellbox {
        Cellbox { at, size, text: text.into(), points: 8.0, align: (1, 1), fill: None, line_pt: 0.24, user: Vec::new(), bold: false }
    }
}
