//! The writing direction of a language, by CLDR's likely script of it.

use super::{Tag, likely_script};

/// The scripts CLDR's likely subtags give that are written from right to left: Arabic, Hebrew, Syriac, Thaana, N'Ko, Adlam, Hanifi Rohingya, Mandaic and Samaritan.
const RIGHT_TO_LEFT: [&str; 9] = ["Arab", "Hebr", "Syrc", "Thaa", "Nkoo", "Adlm", "Rohg", "Mand", "Samr"];

/// Whether `tag`'s language is written from right to left. False for a language CLDR gives no likely script.
pub fn is_right_to_left(tag: &Tag) -> bool {
    likely_script(tag).is_some_and(|script| RIGHT_TO_LEFT.contains(&script))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/doc/src/lang/direction/tests.rs"]
mod tests;
