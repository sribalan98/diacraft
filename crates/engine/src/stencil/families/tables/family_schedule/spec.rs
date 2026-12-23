//! How one master of the four Schedule stencils is written down besides its [`Facts`](crate::stencil::family_general::figure::Facts): the fields of its spec the finisher acts on that the
//! General batch's facts do not hold. [`super::extra`] holds one [`Extra`] for each of the 94, in the order of the stencils' masters (in the Business visual form).

/// What a shape or a member shows when it is dropped (field M6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Words {
    /// No text.
    None,
    /// A word, a label or a number, which may stay (E1 of each spec).
    Plain(&'static str),
    /// A field that shows a value of the shape (a date, a name).
    Field,
    /// An instruction or a placeholder sentence of the reference: DiaCraft copies none of it, and shows nothing.
    Hint,
}

/// The style the tester read (M13): the numbers of the line and the fill. The colours are the theme's and DiaCraft's palette.
#[derive(Clone, Copy, Debug)]
pub(super) struct Style {
    pub line_pt: f64,
    pub line_pattern: u8,
    pub begin_arrow: u8,
    pub end_arrow: u8,
    pub fill_pattern: u8,
    pub rounding_mm: f64,
}

/// What else the spec records of a master: its words, their format, its hidden data, its style and how its menu shows.
#[derive(Clone, Copy, Debug)]
pub(super) struct Extra {
    pub words: Words,
    pub text_pt: f64,
    /// Horizontal and vertical alignment codes: 0 left or top, 1 centre or middle, 2 right or bottom.
    pub align: (u8, u8),
    /// Typing on the shape opens no text editing (`LockTextEdit` 1).
    pub text_locked: bool,
    /// `ObjType` as the tester read it (M12).
    pub obj: u8,
    /// `GlueType` (M12), 0 where the master holds the default.
    pub glue: u8,
    /// Left, right, top and bottom margins in points (M6); `None` where the spec states none.
    pub margins: Option<[f64; 4]>,
    /// The Shape Data rows the spec marks hidden.
    pub hidden_data: &'static [&'static str],
    pub style: Style,
    /// The menu rows that stand in a submenu or have a separator above them: the row's name, `FlyoutChild`, `BeginGroup`.
    pub menu_flags: &'static [(&'static str, bool, bool)],
}
