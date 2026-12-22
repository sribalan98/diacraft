//! What the cells of a row come to as the properties of its style.

use diacraft_fonts::script::FontSlot;

use crate::lang;
use crate::read::values::names::Ns;
use crate::read::values::units::LenUnit;
use crate::write::markup::lengths::length_text;
use crate::write::styling::stylemap::{CellVal, Op, Val, is_colour};

use super::{ListSpec, Part, WORDS_FONT_PLACE, WORDS_PARAGRAPH_CELL, WORDS_RUN_CELL, WORDS_VALUE, list_spec, op, text};

fn get<'a>(cells: &'a [(&str, CellVal)], n: &str) -> Option<&'a CellVal> {
    cells.iter().find(|(name, _)| *name == n).map(|(_, v)| v)
}

fn number(cells: &[(&str, CellVal)], n: &str) -> Result<Option<f64>, &'static str> {
    match get(cells, n) {
        Some(v) => v.number.filter(|x| x.is_finite()).map(Some).ok_or(WORDS_VALUE),
        None => Ok(None),
    }
}

/// What a cell is, for the groups that stand on one cell: its value and unit.
fn sig_of(v: &CellVal) -> String {
    format!("{}|{}", v.text, v.unit.as_deref().unwrap_or(""))
}

fn part(id: &'static str, sig: String, ops: Vec<Op>) -> Part {
    Part { id, sig, ops, faces: Vec::new() }
}

/// The size of a run's text.
fn size_part(v: &CellVal) -> Result<Part, &'static str> {
    let inches = v.number.filter(|x| x.is_finite() && *x >= 0.0).ok_or(WORDS_VALUE)?;
    Ok(part("Size", sig_of(v), vec![text(2, Ns::Fo, "font-size", &length_text(super::written_size(inches), LenUnit::Pt).ok_or(WORDS_VALUE)?)]))
}

/// The face, size and style bits of a run's text.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the style bits are checked whole from 0 to 63")]
fn style_part(v: &CellVal) -> Result<Part, &'static str> {
    let bits = v.number.filter(|x| x.is_finite() && x.fract() == 0.0 && *x >= 0.0 && *x <= 63.0).ok_or(WORDS_VALUE)? as u32;
    let on = |bit: u32| bits & bit != 0;
    // The underline (bit 4) is the underline's group, so that a bold or an italic edit leaves a held underline as it is.
    let ops = vec![
        text(2, Ns::Fo, "font-weight", if on(1) { "bold" } else { "normal" }),
        text(2, Ns::Fo, "font-style", if on(2) { "italic" } else { "normal" }),
        text(2, Ns::Fo, "font-variant", if on(8) { "small-caps" } else { "normal" }),
        text(2, Ns::Style, "font-weight-complex", if on(16) { "bold" } else { "normal" }),
        text(2, Ns::Style, "font-style-complex", if on(32) { "italic" } else { "normal" }),
    ];
    Ok(part("Style", format!("{}|{}", bits & !4, v.unit.as_deref().unwrap_or("")), ops))
}

fn case_part(v: &CellVal) -> Result<Part, &'static str> {
    let word = match v.number {
        Some(0.0) => "none",
        Some(1.0) => "uppercase",
        Some(2.0) => "capitalize",
        _ => return Err(WORDS_VALUE),
    };
    Ok(part("Case", sig_of(v), vec![text(2, Ns::Fo, "text-transform", word)]))
}

fn pos_part(v: &CellVal) -> Result<Part, &'static str> {
    let word = match v.number {
        Some(0.0) => "0%",
        Some(1.0) => "super",
        Some(2.0) => "sub",
        _ => return Err(WORDS_VALUE),
    };
    Ok(part("Pos", sig_of(v), vec![text(2, Ns::Style, "text-position", word)]))
}

#[expect(clippy::cast_possible_truncation, reason = "a palette index is checked whole and below 1e9")]
fn color_part(v: &CellVal, palette: &dyn Fn(i64) -> Option<String>) -> Result<Part, &'static str> {
    let t = v.text.as_str();
    // An index of the fixed palette or the document's table is written as the colour it names.
    let named = || v.number.filter(|x| x.fract() == 0.0 && x.abs() < 1e9).and_then(|x| palette(x as i64));
    let hex = if is_colour(t) { Some(t.to_owned()) } else { named() };
    // What the palette names is held to the schema's form too (`#rrggbb`): a colour with no hash is no colour in the file.
    let Some(hex) = hex.filter(|h| is_colour(h)) else {
        return Err("a run's colour that is neither #rrggbb nor an index of the palette the document holds");
    };
    Ok(part("Color", sig_of(v), vec![text(2, Ns::Fo, "color", &hex.to_ascii_lowercase())]))
}

fn letterspace_part(v: &CellVal) -> Result<Part, &'static str> {
    let inches = v.number.filter(|x| x.is_finite()).ok_or(WORDS_VALUE)?;
    let write = if inches == 0.0 { text(2, Ns::Fo, "letter-spacing", "normal") } else { op(2, Ns::Fo, "letter-spacing", Val::Length(inches)) };
    Ok(part("Letterspace", sig_of(v), vec![write]))
}

fn font_scale_part(v: &CellVal) -> Result<Part, &'static str> {
    let share = v.number.filter(|x| x.is_finite() && *x > 0.0).ok_or(WORDS_VALUE)?;
    Ok(part("FontScale", sig_of(v), vec![text(2, Ns::Style, "text-scale", &format!("{}%", (share * 100.0 * 1e9).round() / 1e9))]))
}

fn font_part(name: &str, v: &CellVal) -> Result<Part, &'static str> {
    let (id, local) = match name {
        "Font" => ("Font", "font-name"),
        "AsianFont" => ("AsianFont", "font-name-asian"),
        _ => ("ComplexScriptFont", "font-name-complex"),
    };
    // A number is a place in the document's table of faces, as the engine copies the default one into the rows it makes (0: the document's own
    // font, which a text style names no face for); a place past it has no table in an `.odg` to be looked up in.
    let mut group = part(id, sig_of(v), Vec::new());
    match v.number {
        Some(0.0) => {}
        Some(_) => return Err(WORDS_FONT_PLACE),
        None => group.faces.push((local, v.text.clone())),
    }
    Ok(group)
}

fn lang_part(v: &CellVal, script: Option<FontSlot>, key: &mut String) -> Result<Option<Part>, &'static str> {
    // A language the file cannot say (a number of the legacy XML, a text that is no tag) is a value its attribute cannot hold.
    let said = lang::said(&v.text).ok_or(WORDS_VALUE)?;
    let Some(slot) = script else { return Ok(None) };
    let ops = lang::pairs(&said, slot).into_iter().map(|(ns, local, value)| text(2, ns, local, &value)).collect();
    // The same cells are another style for a run of another script type: they are said in another triplet.
    key.push_str(&format!("@{};", super::slot_number(slot)));
    Ok(Some(part(lang::group_id(slot), sig_of(v), ops)))
}

/// One cell of a run's row, as the group it makes: `None` for a cell that makes no group of its own.
pub(super) fn run_cell(
    name: &str,
    v: &CellVal,
    palette: &dyn Fn(i64) -> Option<String>,
    script: Option<FontSlot>,
    key: &mut String,
) -> Result<Option<Part>, &'static str> {
    let n = v.number;
    match name {
        "Size" => Ok(Some(size_part(v)?)),
        "Style" => Ok(Some(style_part(v)?)),
        "DblUnderline" | "Strikethru" | "DoubleStrikethrough" | "Overline" => {
            if !n.is_some_and(|x| x == 0.0 || x == 1.0) {
                return Err(WORDS_VALUE);
            }
            Ok(None)
        }
        "Case" => Ok(Some(case_part(v)?)),
        "Pos" => Ok(Some(pos_part(v)?)),
        "Color" => Ok(Some(color_part(v, palette)?)),
        "Letterspace" => Ok(Some(letterspace_part(v)?)),
        "FontScale" => Ok(Some(font_scale_part(v)?)),
        "Font" | "AsianFont" | "ComplexScriptFont" => Ok(Some(font_part(name, v)?)),
        "LangID" => lang_part(v, script, key),
        // A share of the size, -1: what a run holds when nothing gives it a size for complex scripts, which the root style of a new drawing states and a row copied from it holds. An
        // OpenDocument style has no attribute for it and needs none at that value; another value is a change the file cannot say.
        "ComplexScriptSize" if n == Some(-1.0) => Ok(None),
        _ => Err(WORDS_RUN_CELL),
    }
}

/// The groups a paragraph's row makes, whether it is a list item, and the bullet its list style holds.
pub(super) fn paragraph_parts(cells: &[(&str, CellVal)]) -> Result<(Vec<Part>, bool, Option<ListSpec>), &'static str> {
    let is_bullet = number(cells, "Bullet")?.is_some_and(|b| b != 0.0);
    let list = if is_bullet { Some(list_spec(cells)?) } else { None };
    let mut parts = Vec::new();
    for (name, v) in cells {
        let n = v.number;
        match *name {
            "HorzAlign" => {
                // In a paragraph with `Flags` 1 the alignment is said by `start` and `end`, which follow the writing direction, so that a consumer of ODF puts the text where DiaCraft
                // draws it; in any other it is `left` and `right`.
                let rtl = get(cells, "Flags").and_then(|f| f.number) == Some(1.0);
                let (align, last) = match n {
                    Some(0.0) => (if rtl { "start" } else { "left" }, false),
                    Some(1.0) => ("center", false),
                    Some(2.0) => (if rtl { "end" } else { "right" }, false),
                    Some(3.0) => ("justify", false),
                    Some(4.0) => ("justify", true),
                    _ => return Err(WORDS_VALUE),
                };
                let mut ops = vec![text(1, Ns::Fo, "text-align", align)];
                if last {
                    ops.push(text(1, Ns::Fo, "text-align-last", "justify"));
                }
                // The alignment is fed by `HorzAlign` and by `Flags` (`start` and `end` are said in a right-to-left paragraph), so either cell writes it again.
                parts.push(part("HorzAlign", format!("{}#{}", sig_of(v), get(cells, "Flags").map(sig_of).unwrap_or_default()), ops));
            }
            "Flags" => match n {
                Some(0.0) => parts.push(part("Flags", sig_of(v), vec![text(1, Ns::Style, "writing-mode", "lr-tb")])),
                Some(1.0) => parts.push(part("Flags", sig_of(v), vec![text(1, Ns::Style, "writing-mode", "rl-tb")])),
                _ => return Err(WORDS_VALUE),
            },
            "IndLeft" | "IndFirst" if is_bullet => parts.push(part(if *name == "IndLeft" { "IndLeft" } else { "IndFirst" }, sig_of(v), Vec::new())),
            "IndLeft" | "IndRight" | "IndFirst" | "SpBefore" | "SpAfter" => {
                let (id, local) = match *name {
                    "IndLeft" => ("IndLeft", "margin-left"),
                    "IndRight" => ("IndRight", "margin-right"),
                    "IndFirst" => ("IndFirst", "text-indent"),
                    "SpBefore" => ("SpBefore", "margin-top"),
                    _ => ("SpAfter", "margin-bottom"),
                };
                parts.push(part(id, sig_of(v), vec![op(1, Ns::Fo, local, Val::Length(n.filter(|x| x.is_finite()).ok_or(WORDS_VALUE)?))]));
            }
            "SpLine" => {
                let v_line = n.filter(|x| x.is_finite()).ok_or(WORDS_VALUE)?;
                let write = if v_line < 0.0 {
                    let percent = ((-v_line) * 100.0 * 1e9).round() / 1e9;
                    text(1, Ns::Fo, "line-height", &format!("{percent}%"))
                } else if v_line == 0.0 {
                    text(1, Ns::Fo, "line-height", "normal")
                } else {
                    op(1, Ns::Fo, "line-height", Val::Length(v_line))
                };
                parts.push(part("SpLine", sig_of(v), vec![write]));
            }
            "Bullet" | "BulletStr" | "BulletFont" | "BulletFontSize" => {}
            _ => return Err(WORDS_PARAGRAPH_CELL),
        }
    }
    Ok((parts, is_bullet, list))
}

/// The underline, the strike-through and the overline are each written from their cells together: single, double, or none.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a finite Style cell's flags saturate at u32's range")]
pub(super) fn decorations(cells: &[(&str, CellVal)], parts: &mut Vec<Part>) {
    let flag = |n: &str| number(cells, n).ok().flatten().map(|x| x != 0.0);
    let style_bits = number(cells, "Style").ok().flatten().map(|x| x as u32);
    let sig2 = |a: &str, b: &str| format!("{}#{}", get(cells, a).map(sig_of).unwrap_or_default(), get(cells, b).map(sig_of).unwrap_or_default());
    if style_bits.is_some() || flag("DblUnderline").is_some() {
        let double = flag("DblUnderline").unwrap_or(false);
        let single = style_bits.is_some_and(|b| b & 4 != 0);
        let ops = if double {
            vec![text(2, Ns::Style, "text-underline-style", "solid"), text(2, Ns::Style, "text-underline-type", "double")]
        } else if single {
            vec![text(2, Ns::Style, "text-underline-style", "solid"), text(2, Ns::Style, "text-underline-type", "single")]
        } else {
            vec![text(2, Ns::Style, "text-underline-style", "none")]
        };
        // Its cells are the underline's bit of `Style` and `DblUnderline`: a bold edit leaves a held wave underline as the file has it.
        let bit = style_bits.map_or(String::new(), |b| (b & 4).to_string());
        parts.push(part("Underline", format!("{bit}#{}", get(cells, "DblUnderline").map(sig_of).unwrap_or_default()), ops));
    }
    if flag("Strikethru").is_some() || flag("DoubleStrikethrough").is_some() {
        let ops = if flag("DoubleStrikethrough").unwrap_or(false) {
            vec![text(2, Ns::Style, "text-line-through-style", "solid"), text(2, Ns::Style, "text-line-through-type", "double")]
        } else if flag("Strikethru").unwrap_or(false) {
            vec![text(2, Ns::Style, "text-line-through-style", "solid"), text(2, Ns::Style, "text-line-through-type", "single")]
        } else {
            vec![text(2, Ns::Style, "text-line-through-style", "none")]
        };
        parts.push(part("Strike", sig2("Strikethru", "DoubleStrikethrough"), ops));
    }
    if let Some(on) = flag("Overline") {
        parts.push(part(
            "Overline",
            get(cells, "Overline").map(sig_of).unwrap_or_default(),
            vec![text(2, Ns::Style, "text-overline-style", if on { "solid" } else { "none" })],
        ));
    }
}
