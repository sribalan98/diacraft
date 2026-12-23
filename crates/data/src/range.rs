//! Ranges of a worksheet as a person types them and as a workbook's defined names hold them (`A1:D20`, `'My Sheet'!$A$1:$D$20`): one static rectangle
//! of one sheet, and nothing that would need a formula.

mod address;
mod area;

pub(crate) use address::Address;
pub(crate) use area::Area;

/// A range as a person types it: `Sheet1!A1:D20` (a sheet's name in single quotes where it needs them, `'My Sheet'!A1:D20`), or `A1:D20` of the first worksheet, which names no sheet
/// and so must give both corners: a lone `AB12` may be a name.
pub(crate) fn typed(text: &str) -> Option<(Option<String>, Area)> {
    let text = text.trim();
    if text.contains('!') {
        let (sheet, area) = named_area(text)?;
        return Some((Some(sheet), area));
    }
    let (first, last) = text.split_once(':')?;
    Some((None, Area { first: Address::parse(first)?, last: Address::parse(last)? }))
}

/// `area` of the worksheet `sheet` as a person types it, without `$` signs: the sheet's name is in single quotes when it holds more than ASCII letters, digits and `_`.
pub(crate) fn written(sheet: &str, area: Area) -> String {
    let plain = !sheet.is_empty() && sheet.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    let sheet = if plain { sheet.to_owned() } else { format!("'{}'", sheet.replace('\'', "''")) };
    let corner = |a: Address| format!("{}{}", letters(a.col), a.row);
    format!("{sheet}!{}:{}", corner(area.first), corner(area.last))
}

/// The letters of a column counted from 1: `A`, `Z`, `AA`.
fn letters(col: usize) -> String {
    let mut left = col;
    let mut backwards = Vec::new();
    while left > 0 {
        let digit = (left - 1) % 26;
        // `digit` is under 26.
        backwards.push(char::from(b'A' + u8::try_from(digit).unwrap_or(0)));
        left = (left - 1) / 26;
    }
    backwards.into_iter().rev().collect()
}

/// Only a static, local rectangle can be selected. Expressions, unions and external references
/// are never evaluated. Quoted worksheet names escape an apostrophe by doubling it.
pub(crate) fn named_area(text: &str) -> Option<(String, Area)> {
    let (sheet, cells) = text.trim().rsplit_once('!')?;
    let name = if let Some(quoted) = sheet.strip_prefix('\'') { quoted.strip_suffix('\'')?.replace("''", "'") } else { sheet.to_owned() };
    if name.contains(['[', ']']) {
        return None;
    }
    let (first, last) = cells.split_once(':').unwrap_or((cells, cells));
    let area = Area { first: Address::parse(first)?, last: Address::parse(last)? };
    Some((name, area))
}

#[cfg(kani)]
#[path = "../../../kani-tests/crates/data/src/range/kani_proofs.rs"]
mod kani_proofs;
