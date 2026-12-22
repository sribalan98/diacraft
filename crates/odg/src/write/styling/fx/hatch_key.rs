//! A hatch of DiaCraft's own: the fill pattern (2 to 7, 13 to 16, 19 to 23) and the colour of its marks (`0xRRGGBB`).

use crate::write::styling::fx::SEP;
use crate::write::styling::fx::hatch_form;
use crate::write::styling::fx::hex6;

/// The prefix of DiaCraft's own hatch names.
pub(crate) const HATCH_PREFIX: &str = "DiaCraft_20_hatch_20_";

/// A hatch of DiaCraft's own: the fill pattern (2 to 7, 13 to 16, 19 to 23) and the colour of its marks (`0xRRGGBB`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct HatchKey {
    pub pattern: u8,
    pub rgb: u32,
}

impl HatchKey {
    /// The name of the definition: the prefix, the pattern number and the colour of the marks.
    pub(crate) fn name(self) -> String {
        format!("{HATCH_PREFIX}{}{SEP}{}", self.pattern, hex6(self.rgb))
    }

    pub(crate) fn display_name(self) -> String {
        format!("DiaCraft hatch {} {}", self.pattern, hex6(self.rgb))
    }

    /// The hatch a name spells: the canonical form only.
    pub(crate) fn of_name(name: &str) -> Option<HatchKey> {
        let rest = name.strip_prefix(HATCH_PREFIX)?;
        let (pattern, colour) = rest.split_once(SEP)?;
        (colour.len() == 6 && pattern.len() <= 3).then_some(())?;
        let key = HatchKey { pattern: pattern.parse().ok()?, rgb: u32::from_str_radix(colour, 16).ok()? };
        (hatch_form(key.pattern).is_some() && key.name() == name).then_some(key)
    }

    pub(crate) fn element(self, draw: &str, declare: &str) -> String {
        let Some((style, rotation, distance)) = hatch_form(self.pattern) else { return String::new() };
        format!(
            "<{draw}:hatch{declare} {draw}:name=\"{}\" {draw}:display-name=\"{}\" {draw}:style=\"{style}\" {draw}:color=\"#{}\" {draw}:distance=\"{distance}\" {draw}:rotation=\"{rotation}deg\"/>",
            self.name(),
            self.display_name(),
            hex6(self.rgb)
        )
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/styling/fx/hatch_key/tests.rs"]
mod tests;
