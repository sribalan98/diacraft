//! One `Character` row's cells, resolved.

use crate::model::Rgba;

/// One `Character` row's cells, resolved.
#[derive(Clone, Debug, PartialEq)]
pub struct CharFormat {
    /// `Font`: the face for Latin letters and for everything no other face is named for. Empty means none specified.
    pub font: String,
    /// `AsianFont`: the face for East Asian letters. Empty or `"0"` hands them to `font`.
    pub asian_font: String,
    /// `ComplexScriptFont`: the face for complex script letters. Empty or `"0"` hands them to `font`.
    pub complex_font: String,
    /// `Size`, paper inches. 0 draws nothing and a negative reads as 0.
    pub size: f64,
    /// `ComplexScriptSize`: above 0 inches, 0 the same as `size`, below 0 that share of `size`, so -1 is the same.
    pub complex_size: f64,
    /// `Style` bits: see [`style`](crate::model::style).
    pub style: u8,
    /// `Case`: 0 as stored, 1 capitals, 2 the first letter of each word a capital.
    pub case: u8,
    /// `Pos`: 0 on the baseline, 1 raised, 2 lowered.
    pub pos: u8,
    /// `FontScale`, 1 being normal. 0 reads as 1.
    pub scale: f64,
    /// `Letterspace`, paper inches added after each letter.
    pub letterspace: f64,
    /// `Color`, resolved to red, green and blue (the alpha is ignored: see `transparency`).
    pub color: Rgba,
    /// `ColorTrans`, 0 opaque to 1 clear.
    pub transparency: f64,
    /// `DblUnderline`.
    pub double_underline: bool,
    /// `Overline`.
    pub overline: bool,
    /// `Strikethru`.
    pub strikethrough: bool,
    /// `DoubleStrikethrough`.
    pub double_strikethrough: bool,
    /// `LangID`, a culture name such as `en-US` or `tr-TR`; it picks capitals for `Case` and the shaper's language forms.
    pub lang: String,
}

impl Default for CharFormat {
    fn default() -> Self {
        CharFormat {
            font: String::new(),
            asian_font: String::new(),
            complex_font: String::new(),
            size: 1.0 / 6.0,
            complex_size: -1.0,
            style: 0,
            case: 0,
            pos: 0,
            scale: 1.0,
            letterspace: 0.0,
            color: Rgba::BLACK,
            transparency: 0.0,
            double_underline: false,
            overline: false,
            strikethrough: false,
            double_strikethrough: false,
            lang: "en-US".to_owned(),
        }
    }
}
