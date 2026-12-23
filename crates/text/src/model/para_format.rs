//! One `Paragraph` row's cells and the `Tabs` row beside it, resolved.

/// One tab stop of a `Tabs` row: where, and how text sits on it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TabStop {
    /// `Position<j>`, paper inches from the text area's left edge, or from its right edge in a right-to-left paragraph (which mirrors: `place.rs`).
    pub position: f64,
    /// `Alignment<j>`: 0 starts there, 1 centres on it, 2 ends there, 3 and above line a decimal point up.
    pub alignment: u8,
}

/// One `Paragraph` row's cells and the `Tabs` row beside it, resolved.
#[derive(Clone, Debug, PartialEq)]
pub struct ParaFormat {
    /// `Bullet`: 0 none, 1 to 7 a mark from the table.
    pub bullet: u8,
    /// `BulletFont`: empty or `"0"` for the table's face.
    pub bullet_font: String,
    /// `BulletFontSize`: above 0 inches, 0 the first character's size, below 0 that share of it.
    pub bullet_size: f64,
    /// `BulletStr`: replaces the table's mark when not empty.
    pub bullet_string: String,
    /// `Flags`: 1 is right to left, anything else is left to right. A right-to-left paragraph mirrors its indents, alignment, bullet and tab stops:
    /// `ind_left` is then the indent on the right, `ind_right` the one on the left, and `halign` 0 puts a line against the right.
    pub flags: u8,
    /// `HorzAlign`: 0 left, 1 centred, 2 right, 3 justified, 4 force-justified; 6 to 8 justify as 3, anything else reads as 1. In a right-to-left paragraph 0 is
    /// against the right edge and 2 against the left, and a justified paragraph's last line is against the right.
    pub halign: u8,
    /// `IndFirst`, from `ind_left`, for a paragraph's first line.
    pub ind_first: f64,
    /// `IndLeft`, the indent at the start of every line: the left, or the right in a right-to-left paragraph.
    pub ind_left: f64,
    /// `IndRight`, the indent at the end of every line: the right, or the left in a right-to-left paragraph.
    pub ind_right: f64,
    /// `SpAfter`.
    pub sp_after: f64,
    /// `SpBefore`.
    pub sp_before: f64,
    /// `SpLine`: a multiple of the largest size on the line below 0, a distance above 0, and one size's height at 0.
    pub sp_line: f64,
    /// `TextPosAfterBullet`: from the bullet's start; 0 or less means 0.25 inch.
    pub text_pos_after_bullet: f64,
    /// The stops of the `Tabs` row, in any order.
    pub tabs: Vec<TabStop>,
}

impl Default for ParaFormat {
    fn default() -> Self {
        ParaFormat {
            bullet: 0,
            bullet_font: String::new(),
            bullet_size: -1.0,
            bullet_string: String::new(),
            flags: 0,
            halign: 1,
            ind_first: 0.0,
            ind_left: 0.0,
            ind_right: 0.0,
            sp_after: 0.0,
            sp_before: 0.0,
            sp_line: -1.2,
            text_pos_after_bullet: 0.0,
            tabs: Vec::new(),
        }
    }
}
