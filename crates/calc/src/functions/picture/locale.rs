//! The marks of a locale: the decimal mark and the grouping mark.

/// A comma, and a point to group the thousands.
const COMMA_POINT: Locale = Locale { decimal: ',', group: '.' };
/// A comma, and a space that does not break a line to group the thousands.
const COMMA_SPACE: Locale = Locale { decimal: ',', group: '\u{a0}' };

/// The languages that do not write en-US's marks: the primary language of the tag, the primary language of the LCID, and the marks. Both readings of a language come
/// from this one table, so `Language` `nn-NO` and LCID 2068 give the same.
const LANGUAGES: [(&str, u32, Locale); 30] = [
    ("de", 0x07, COMMA_POINT),
    ("es", 0x0A, COMMA_POINT),
    ("it", 0x10, COMMA_POINT),
    ("nl", 0x13, COMMA_POINT),
    ("pt", 0x16, COMMA_POINT),
    ("da", 0x06, COMMA_POINT),
    ("tr", 0x1F, COMMA_POINT),
    ("id", 0x21, COMMA_POINT),
    ("el", 0x08, COMMA_POINT),
    ("ro", 0x18, COMMA_POINT),
    // Croatian, Serbian and Bosnian share the primary language of their LCIDs.
    ("hr", 0x1A, COMMA_POINT),
    ("sr", 0x1A, COMMA_POINT),
    ("bs", 0x1A, COMMA_POINT),
    ("sl", 0x24, COMMA_POINT),
    ("fr", 0x0C, COMMA_SPACE),
    ("ru", 0x19, COMMA_SPACE),
    ("pl", 0x15, COMMA_SPACE),
    ("sv", 0x1D, COMMA_SPACE),
    ("fi", 0x0B, COMMA_SPACE),
    // Norwegian: Bokmål and Nynorsk share the primary language of their LCIDs.
    ("nb", 0x14, COMMA_SPACE),
    ("no", 0x14, COMMA_SPACE),
    ("nn", 0x14, COMMA_SPACE),
    ("cs", 0x05, COMMA_SPACE),
    ("hu", 0x0E, COMMA_SPACE),
    ("sk", 0x1B, COMMA_SPACE),
    ("uk", 0x22, COMMA_SPACE),
    ("bg", 0x02, COMMA_SPACE),
    ("lt", 0x27, COMMA_SPACE),
    ("et", 0x25, COMMA_SPACE),
    ("lv", 0x26, COMMA_SPACE),
];

/// The marks of a locale: the decimal mark and the grouping mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Locale {
    pub decimal: char,
    pub group: char,
}

impl Locale {
    pub(crate) const EN_US: Locale = Locale { decimal: '.', group: ',' };

    /// The marks of a language tag such as `de-DE`: those of its primary language. Any tag not listed has en-US's marks.
    pub(crate) fn of_tag(tag: &str) -> Locale {
        let primary = tag.split(['-', '_']).next().unwrap_or("");
        LANGUAGES.iter().find(|(name, ..)| name.eq_ignore_ascii_case(primary)).map_or(Locale::EN_US, |(.., marks)| *marks)
    }

    /// The marks of an LCID: the low ten bits are the primary language.
    pub(crate) fn of_lcid(lcid: u32) -> Locale {
        LANGUAGES.iter().find(|(_, id, _)| *id == lcid & 0x3FF).map_or(Locale::EN_US, |(.., marks)| *marks)
    }
}
