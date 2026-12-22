//! The marks of a locale: the decimal mark and the grouping mark.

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
        let primary = tag.split(['-', '_']).next().unwrap_or("").to_ascii_lowercase();
        match primary.as_str() {
            "de" | "es" | "it" | "nl" | "pt" | "da" | "tr" | "id" | "el" | "ro" | "hr" | "sl" => Locale { decimal: ',', group: '.' },
            "fr" | "ru" | "pl" | "sv" | "fi" | "nb" | "no" | "cs" | "hu" | "sk" | "uk" | "bg" | "lt" | "lv" | "et" => {
                Locale { decimal: ',', group: '\u{a0}' }
            }
            _ => Locale::EN_US,
        }
    }

    /// The marks of an LCID: the low ten bits are the primary language.
    pub(crate) fn of_lcid(lcid: u32) -> Locale {
        match lcid & 0x3FF {
            0x07 | 0x0A | 0x10 | 0x13 | 0x16 | 0x06 | 0x1F | 0x21 | 0x08 | 0x18 | 0x1A | 0x24 => Locale { decimal: ',', group: '.' },
            0x0C | 0x19 | 0x15 | 0x1D | 0x0B | 0x14 | 0x05 | 0x0E | 0x1B | 0x22 | 0x02 | 0x27 | 0x25 | 0x26 => {
                Locale { decimal: ',', group: '\u{a0}' }
            }
            _ => Locale::EN_US,
        }
    }
}
