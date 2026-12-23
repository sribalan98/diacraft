//! The groups of cells of a paragraph's or a run's row that feed one set of attributes of a text style: **the groups of `odg`'s splice writer** (`write/runs.rs`, `owned` and `Part::sig`), under the same names.

/// The groups of cells of a paragraph's or a run's row that feed one set of attributes of a text style: **the groups of `odg`'s splice writer** (`write/runs.rs`,
/// `owned` and `Part::sig`), under the same names. The table of the values held in such a style stamps by them: the alignment by `HorzAlign` and `Flags`, the
/// underline by bit 4 of `Style` and `DblUnderline` (and the rest of `Style`'s bits by the `Style` group, so a bold edit leaves a held underline as it is), the
/// line-through by `Strikethru` and `DoubleStrikethrough`, and each of the others by its own cell. A group is stamped by [`crate::held::stamp::stamp_text_group`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextGroup {
    /// A run's `Size`.
    Size,
    /// A run's `Style`, but for its underline bit (bit 4).
    Style,
    /// A run's underline: bit 4 of `Style`, and `DblUnderline`.
    Underline,
    /// A run's line-through: `Strikethru` and `DoubleStrikethrough`.
    Strike,
    /// A run's `Overline`.
    Overline,
    /// A run's `Case`.
    Case,
    /// A run's `Pos`.
    Pos,
    /// A run's `Color`.
    Color,
    /// A run's `Letterspace`.
    Letterspace,
    /// A run's `FontScale`.
    FontScale,
    /// A run's `Font`.
    Font,
    /// A run's `AsianFont`.
    AsianFont,
    /// A run's `ComplexScriptFont`.
    ComplexScriptFont,
    /// A paragraph's alignment: `HorzAlign`, which `Flags` (the writing mode) also feeds.
    HorzAlign,
    /// A paragraph's `Flags`.
    Flags,
    /// A paragraph's `IndLeft`.
    IndLeft,
    /// A paragraph's `IndRight`.
    IndRight,
    /// A paragraph's `IndFirst`.
    IndFirst,
    /// A paragraph's `SpBefore`.
    SpBefore,
    /// A paragraph's `SpAfter`.
    SpAfter,
    /// A paragraph's `SpLine`.
    SpLine,
}

impl TextGroup {
    /// Every group, runs' first.
    pub const ALL: [TextGroup; 21] = [
        TextGroup::Size,
        TextGroup::Style,
        TextGroup::Underline,
        TextGroup::Strike,
        TextGroup::Overline,
        TextGroup::Case,
        TextGroup::Pos,
        TextGroup::Color,
        TextGroup::Letterspace,
        TextGroup::FontScale,
        TextGroup::Font,
        TextGroup::AsianFont,
        TextGroup::ComplexScriptFont,
        TextGroup::HorzAlign,
        TextGroup::Flags,
        TextGroup::IndLeft,
        TextGroup::IndRight,
        TextGroup::IndFirst,
        TextGroup::SpBefore,
        TextGroup::SpAfter,
        TextGroup::SpLine,
    ];

    /// The group's name, the one the splice writer's `owned` and `Part::id` use.
    pub fn id(self) -> &'static str {
        match self {
            TextGroup::Size => "Size",
            TextGroup::Style => "Style",
            TextGroup::Underline => "Underline",
            TextGroup::Strike => "Strike",
            TextGroup::Overline => "Overline",
            TextGroup::Case => "Case",
            TextGroup::Pos => "Pos",
            TextGroup::Color => "Color",
            TextGroup::Letterspace => "Letterspace",
            TextGroup::FontScale => "FontScale",
            TextGroup::Font => "Font",
            TextGroup::AsianFont => "AsianFont",
            TextGroup::ComplexScriptFont => "ComplexScriptFont",
            TextGroup::HorzAlign => "HorzAlign",
            TextGroup::Flags => "Flags",
            TextGroup::IndLeft => "IndLeft",
            TextGroup::IndRight => "IndRight",
            TextGroup::IndFirst => "IndFirst",
            TextGroup::SpBefore => "SpBefore",
            TextGroup::SpAfter => "SpAfter",
            TextGroup::SpLine => "SpLine",
        }
    }

    /// Whether the group is a paragraph row's (its attributes are on `style:paragraph-properties`), and not a run's.
    pub fn is_paragraph(self) -> bool {
        matches!(
            self,
            TextGroup::HorzAlign
                | TextGroup::Flags
                | TextGroup::IndLeft
                | TextGroup::IndRight
                | TextGroup::IndFirst
                | TextGroup::SpBefore
                | TextGroup::SpAfter
                | TextGroup::SpLine
        )
    }

    /// The cells of the row the group reads, **whole cells' names**: `Style` is read by bit (the underline's bit 4 alone for [`TextGroup::Underline`], the
    /// other bits for [`TextGroup::Style`]), which [`crate::held::stamp::stamp_text_group`] does.
    pub fn cells(self) -> &'static [&'static str] {
        match self {
            TextGroup::Size => &["Size"],
            TextGroup::Style => &["Style"],
            TextGroup::Underline => &["Style", "DblUnderline"],
            TextGroup::Strike => &["Strikethru", "DoubleStrikethrough"],
            TextGroup::Overline => &["Overline"],
            TextGroup::Case => &["Case"],
            TextGroup::Pos => &["Pos"],
            TextGroup::Color => &["Color"],
            TextGroup::Letterspace => &["Letterspace"],
            TextGroup::FontScale => &["FontScale"],
            TextGroup::Font => &["Font"],
            TextGroup::AsianFont => &["AsianFont"],
            TextGroup::ComplexScriptFont => &["ComplexScriptFont"],
            TextGroup::HorzAlign => &["HorzAlign", "Flags"],
            TextGroup::Flags => &["Flags"],
            TextGroup::IndLeft => &["IndLeft"],
            TextGroup::IndRight => &["IndRight"],
            TextGroup::IndFirst => &["IndFirst"],
            TextGroup::SpBefore => &["SpBefore"],
            TextGroup::SpAfter => &["SpAfter"],
            TextGroup::SpLine => &["SpLine"],
        }
    }
}
