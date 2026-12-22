//! The dashes of DiaCraft's own: the `draw:stroke-dash` elements a save adds to `office:styles` of `styles.xml`, and the name a style gives to name
//! one.
//!
//! A dash's name ([`DashKey::name`]) has its number plain (no sign, no leading zero), and the reader knows a dash by its name and lengths
//! (`read::styling::props`, `dash_pattern`), so a definition the file holds under the name is used as it is. Its lengths are percentages of the
//! line's weight, in ODF's runs of marks and one gap ([`Form`]: a mark of 0 is a dot the cap draws), each mark a weight longer and each gap a weight
//! shorter for a flat cap. Only the patterns of the table have a dash ([`DashKey::of_pattern`]): a pattern past 23, a custom one (254, a
//! master as the pattern) and a fraction are carried by DiaCraft's data, and the style says nothing of the stroke's pattern.

use crate::read::styling::props::{DASH_PREFIX, FLAT_SUFFIX, PATTERNS, own_dash};

/// A dash of DiaCraft's own: the pattern (2 to 23) and whether it is the form of a flat cap.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct DashKey {
    pub pattern: u8,
    pub flat: bool,
}

/// What a dash says, in ODF's terms: the lengths and the distance in percent of the line's weight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Form {
    /// How many marks of the first length, and their length. At least one.
    pub dots1: u32,
    pub length1: u32,
    /// How many marks of the second length and their length: 0 and 0 when the pattern has one length of mark.
    pub dots2: u32,
    pub length2: u32,
    /// The gap after each mark.
    pub distance: u32,
}

impl DashKey {
    /// The dash for the pattern `value` under a cap of the form `flat`: `None` unless `value` is a whole number from 2 to 23 (a number outside the table has no dash).
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the pattern is checked whole from 2 to 23")]
    pub(crate) fn of_pattern(value: f64, flat: bool) -> Option<DashKey> {
        if !(value.is_finite() && value.fract() == 0.0 && (2.0..=23.0).contains(&value)) {
            return None;
        }
        Some(DashKey { pattern: value as u8, flat })
    }

    /// The name of the definition (`draw:name`).
    pub(crate) fn name(self) -> String {
        if self.flat { format!("{DASH_PREFIX}{}{FLAT_SUFFIX}", self.pattern) } else { format!("{DASH_PREFIX}{}", self.pattern) }
    }

    /// The display name: spaces for the underscores, which LibreOffice builds the name from again.
    pub(crate) fn display_name(self) -> String {
        self.name().replace("_20_", " ")
    }

    /// The dash a name is, when it is the one this module makes for a key (the number plain and in the table, the flat suffix last): the reader's rule.
    pub(crate) fn of_name(name: &str) -> Option<DashKey> {
        own_dash(name).map(|(pattern, flat)| DashKey { pattern, flat })
    }

    /// The form of the dash: the table's marks and gaps of the pattern in percent of the weight, each mark a weight longer and each gap a weight shorter for the flat form,
    /// and the marks put as ODF says them, the first run of equal marks then the rest. `None` for a pattern the table has no row for, and for a row that is not at most two lengths of mark
    /// and one of gap (none is).
    pub(crate) fn form(self) -> Option<Form> {
        let (_, table) = PATTERNS.iter().find(|(n, _)| *n == self.pattern)?;
        let extra = if self.flat { 1.0 } else { 0.0 };
        let gap = percent(table.get(1)? - extra)?;
        if !table.iter().skip(1).step_by(2).all(|g| percent(g - extra) == Some(gap)) {
            return None;
        }
        let marks: Vec<u32> = table.iter().step_by(2).map(|m| percent(m + extra)).collect::<Option<_>>()?;
        let first = *marks.first()?;
        let dots1 = marks.iter().take_while(|m| **m == first).count();
        let rest = marks.get(dots1..)?;
        let (dots2, length2) = match rest.first() {
            None => (0, 0),
            Some(&second) if rest.iter().all(|m| *m == second) => (rest.len(), second),
            Some(_) => return None,
        };
        Some(Form { dots1: u32::try_from(dots1).ok()?, length1: first, dots2: u32::try_from(dots2).ok()?, length2, distance: gap })
    }

    /// The attributes of the element, each by its local name in the `draw` namespace and in the order they are written: the name, the display name,
    /// the style, the first kind of mark and its length, the second kind and its length when the pattern has one, and the distance. `None` for a key
    /// that has no form. `draw:style` is `rect` always: the cap is the style's `svg:stroke-linecap`, as LibreOffice writes its own dashes (measured,
    /// LibreOffice 26.8.2.2: `rect` and `round` draw alike under an explicit cap).
    pub(crate) fn attributes(self) -> Option<Vec<(&'static str, String)>> {
        let f = self.form()?;
        let mut out = vec![
            ("name", self.name()),
            ("display-name", self.display_name()),
            ("style", "rect".to_owned()),
            ("dots1", f.dots1.to_string()),
            ("dots1-length", format!("{}%", f.length1)),
        ];
        if f.dots2 > 0 {
            out.push(("dots2", f.dots2.to_string()));
            out.push(("dots2-length", format!("{}%", f.length2)));
        }
        out.push(("distance", format!("{}%", f.distance)));
        Some(out)
    }

    /// The element as it is written in `office:styles`, under the prefix `draw` (`declare` is the declaration of the prefix, where the part does not bind it): empty for a key that has no form.
    pub(crate) fn element(self, draw: &str, declare: &str) -> String {
        let Some(attributes) = self.attributes() else { return String::new() };
        let mut text = format!("<{draw}:stroke-dash{declare}");
        for (local, value) in attributes {
            text.push_str(&format!(" {draw}:{local}=\"{value}\""));
        }
        text.push_str("/>");
        text
    }
}

/// A length in weights as a percentage, whole: `None` for one that is no number or is past a thousand weights (the table's longest is 39).
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a finite percentage is checked from 0 to 100,000")]
fn percent(weights: f64) -> Option<u32> {
    let p = (weights * 100.0).round();
    (p.is_finite() && (0.0..=100_000.0).contains(&p)).then_some(p as u32)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/styling/dash/tests.rs"]
mod tests;
