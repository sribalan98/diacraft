//! What was left out of the score, and why.

/// What was left out of the score, and why. Each cell counted here was not compared.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Skipped {
    /// Action cells: `Action`, `EventDblClick` and the rest.
    pub actions: u64,
    /// A formula that does not parse: the saved value stands.
    pub parse_failed: u64,
    /// A cell that reads the clock or the machine, directly or through what it reads.
    pub clock_readers: u64,
    /// A cell whose saved value is the theme marker `Themed` and that saved no error.
    pub themed: u64,
    /// A cell with no `V` and no `E` to compare.
    pub nothing_saved: u64,
    /// An `Inh` cell whose chain holds no formula (or only the default one a page prints), so there is nothing to work out, and comparing
    /// its saved value with itself would score nothing.
    pub inherited_no_formula: u64,
    /// A saved date past the year 9999 that saved no error.
    pub far_year: u64,
    /// A colour that `THEMEVAL` gives under a scheme the file no longer selects, **and whose saved value is the reading under the file's first theme
    /// part and not the sheet's own reading** (as narrowed). The cells under the rule's condition that
    /// are scored are in `agreed` and `differed`; this is the number the harness leaves out, which no scan of the files could count.
    pub stale_theme_colour: u64,
    /// A font cell (`Font`, `AsianFont`, `ComplexScriptFont`) whose evaluation gives a number other than 0: the number is a font number of the
    /// machine that saved the file, which no part of the file records (a project rule of the oracle, as a cell that reads the clock is left out).
    pub machine_font_number: u64,
    /// A cell that measured text (`TEXTWIDTH`, `TEXTHEIGHT`), itself or in a cell it reads, in a stand-in face that is not the name's open metric
    /// twin: the widths differ from the original's, by 6 to 11 percent for the bundled face (a project rule
    /// of the oracle). The measure is still given, for a text box needs one; the score leaves the cell out and says so. A `TEXTHEIGHT` is
    /// only counted when the text wrapped, as a text that fits on its lines in a wider face fits in the narrower one.
    pub text_stand_in: u64,
    /// A shadow property that a theme answered on the no-shadow branch, where the effect entry holds no `a:outerShdw` (a project rule of the oracle, decided by the theme entry and not by the saved value).
    pub theme_no_shadow: u64,
    /// A cell that saves a value and no `E`, whose own formula can only fail and does: it reached a `REF()` whose error is its result, or a
    /// reference to a cell its section can never hold (a project rule of the oracle). A `#REF!` from a
    /// row, shape, page or master the file lacks is not this: it stays scored.
    pub formula_must_fail: u64,
    /// A cell that reads an operand saved as `Themed`: the operand is no value, so the cell cannot be worked out. It is counted here and
    /// not as `unsupported_unlisted`, since it names no function.
    pub themed_operand: u64,
    /// A cell that reads an operand saved as a date past the year 9999: as [`Skipped::themed_operand`].
    pub far_year_operand: u64,
    /// A cell whose evaluation met the native depth limit, so its result is the limit's and not the formula's.
    pub depth_limit: u64,
    /// A cell on a page, master or style whose `ID` an earlier one of its kind has: the model finds a sheet by its `ID`, so the later one is
    /// not addressable and its cells would be scored against the first one's.
    pub ambiguous_sheet: u64,
}

impl Skipped {
    /// Every skipped cell.
    pub fn total(&self) -> u64 {
        self.actions
            + self.parse_failed
            + self.clock_readers
            + self.themed
            + self.nothing_saved
            + self.inherited_no_formula
            + self.far_year
            + self.stale_theme_colour
            + self.machine_font_number
            + self.text_stand_in
            + self.theme_no_shadow
            + self.formula_must_fail
            + self.themed_operand
            + self.far_year_operand
            + self.depth_limit
            + self.ambiguous_sheet
    }
}
