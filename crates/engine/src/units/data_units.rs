//! The units a data column's values are in: the Measurement units and the Duration units lists of the Types and Units dialog,
//! which `data.columns` takes by their `U` codes (`features/link-data.md`).
//!
//! A number column's unit is one of the lengths and typographic units of the Measurement units of Page Properties ([`crate::lengths`]), or an angle in degrees
//! or radians. The codes of Deg-Min-Sec, Min-Sec and an angle's Seconds are not known yet, so those three entries are listed, greyed, and the command takes
//! none for them. When a reading gives them, [`UnitCode::Unknown`] becomes a [`UnitCode::Code`] here and nothing else changes.

/// The Measurement units list of a number column, in its order (the order is the one read on 2026-12-13). The first is the default.
pub const NUMBER_UNITS: [DataUnit; 21] = [
    DataUnit { name: "None", code: UnitCode::Plain },
    coded("Inches", "IN_F"),
    coded("Feet and Inches", "F_I"),
    coded("Yards", "YD"),
    coded("Miles", "MI_F"),
    coded("Inches (decimal)", "IN"),
    coded("Feet (decimal)", "FT"),
    coded("Miles (decimal)", "MI"),
    coded("Millimeters", "MM"),
    coded("Centimeters", "CM"),
    coded("Meters", "M"),
    coded("Kilometers", "KM"),
    coded("Picas", "P"),
    coded("Points", "PT"),
    coded("Ciceros", "C"),
    coded("Didots", "D"),
    coded("Degrees", "DEG"),
    unknown("Deg-Min-Sec"),
    unknown("Min-Sec"),
    unknown("Seconds"),
    coded("Radians", "RAD"),
];

/// The Duration units list of a duration column, in its order (the order is the one read on 2026-12-13).
pub const DURATION_UNITS: [DataUnit; 5] =
    [coded("Days", "ED"), coded("Weeks", "EW"), coded("Hours", "EH"), coded("Minutes", "EM"), coded("Seconds", "ES")];

/// The unit a duration column with none is in: days.
pub const DEFAULT_DURATION_UNIT: &str = "ED";

/// What an entry of a units list gives a column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitCode {
    /// A plain number: no unit.
    Plain,
    /// The `U` code the column is given.
    Code(&'static str),
    /// The reference's code is not known yet: the entry is greyed.
    Unknown,
}

/// One entry of a units list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DataUnit {
    /// The words the list shows.
    pub name: &'static str,
    pub code: UnitCode,
}

const fn coded(name: &'static str, code: &'static str) -> DataUnit {
    DataUnit { name, code: UnitCode::Code(code) }
}

const fn unknown(name: &'static str) -> DataUnit {
    DataUnit { name, code: UnitCode::Unknown }
}

/// The currencies the window offers a column: every code of the table of currencies but `SYS`, the system's currency, and `XXX`, which shows
/// no symbol. `data.columns` takes all of them.
pub fn offered_currency_codes() -> Vec<&'static str> {
    diacraft_formula::CURRENCIES.iter().map(|c| c.code).filter(|code| !matches!(*code, "SYS" | "XXX")).collect()
}

/// The code of `list` that `text` names, in any case, as the list spells it. `None` for a code the list does not have.
pub(crate) fn unit_code(list: &[DataUnit], text: &str) -> Option<&'static str> {
    list.iter().find_map(|unit| match unit.code {
        UnitCode::Code(code) if code.eq_ignore_ascii_case(text) => Some(code),
        _ => None,
    })
}

/// The codes of `list`, apart at commas, for a refusal that says what is taken.
pub(crate) fn unit_codes(list: &[DataUnit]) -> String {
    let codes: Vec<&str> = list
        .iter()
        .filter_map(|unit| match unit.code {
            UnitCode::Code(code) => Some(code),
            UnitCode::Plain | UnitCode::Unknown => None,
        })
        .collect();
    codes.join(", ")
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/units/data_units/tests.rs"]
mod tests;
