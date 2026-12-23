//! The formatting the next shapes drawn take: `document.next_format` sets it and `document.next_formatting`
//! shows it. The rules (to 3) are in `formatting/next.rs`.
//!
//! **Our rule, following Undo Bold, Undo Fill Color and Undo Font Size: each press is one undo step named after the control**: the step takes the name of the one control
//! the keys given belong to (`bold` Bold, `fill` Fill Color, `size` Font Size, `align` with `left` Align Left, and the rest in [`label_of`]), `label` names it outright (a window's Increase Font
//! Size), and keys of several controls make a step named Format.

use serde_json::{Value, json};

use crate::Session;
use crate::cmd::format::{look_json, shape_format_of, text_format_of};
use crate::cmd::params::{optional_whole, units_per_inch};
use crate::cmd::{CommandSpec, has_document, optional_text};
use crate::error::{Result, bad, failed};
use crate::formatting::{ShapeFormat, format_next_shape, next_cells, next_shape_look};

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "document.next_format",
            "Format the Next Shape",
            ["Home", "Font"],
            None,
            "page: whole number, optional, the page whose theme a theme colour is picked from and whose scale a \
                 rounding is in (default: the first page that is not a background); label: text, optional. The name \
                 of the undo step (default: the name of the control the keys belong to, as Bold, Fill Color or Font \
                 Size, and Format for keys of several); font: text, optional. The name of the face; size: number, \
                 optional, the size in points, more than 0 and at most 1000; bold: boolean, optional; italic: \
                 boolean, optional; underline: boolean, optional; strike: boolean, optional; color: text, optional. \
                 The colour of the text as #RRGGBB, a colour of the page's theme as theme:accent2, or default. A \
                 theme colour may have a shade as theme:accent2:40; align: text, optional, left, center, right, \
                 justify or distributed; valign: text, optional, top, middle or bottom; bullet: whole number, \
                 optional. It is 0 for no bullet and 1 to 7 for the marks of the table; indent: text, optional, \
                 increase or decrease. The indent moves a quarter inch to the next multiple from the next shape's \
                 indent; case: text, optional, normal, all_caps, initial_caps or small_caps; direction: text, \
                 optional, ltr or rtl; vertical: boolean, optional. With true the text runs down the block, and with \
                 false across; fill: text, optional. The fill as a colour #RRGGBB, none, a colour of the page's theme \
                 as theme:accent2, or default; line: text, optional, the line as a colour #RRGGBB, none, a theme \
                 colour as for fill, or default; weight: number, optional. The thickness of the line in points on the \
                 paper, more than 0 and at most 1000; pattern: whole number, optional, the line pattern from 0 (no \
                 line) to 23; begin_arrow: whole number, optional. The line end at the start of the line from 0 \
                 (none) to 45; end_arrow: whole number, optional, the line end at the end of the line from 0 (none) \
                 to 45; begin_arrow_size: whole number, optional. It goes from 0 (very small) to 6 (colossal), 2 \
                 being medium; end_arrow_size: whole number, optional, from 0 (very small) to 6 (colossal), 2 being \
                 medium; begin_marker: text, optional. One of DiaCraft's line ends by its id (see shape.line_styles), \
                 not with begin_arrow; end_marker: text, optional, one of DiaCraft's line ends by its id, not with \
                 end_arrow; dash_style: text, optional. One of DiaCraft's dash styles by its id, not with pattern; \
                 rounding: number, optional, the radius that rounds the corners in inches, from 0 to 100; \
                 fill_transparency: number, optional. It goes from 0 (opaque) to 100 (clear) percent; \
                 line_transparency: number, optional, from 0 to 100 percent; fill_pattern: whole number, optional. \
                 The fill pattern from 1 (solid) to 24; fill_background: text, optional. The colour between the marks \
                 of a pattern as #RRGGBB; line_cap: text, optional, round, flat or square; compound: text, optional, \
                 single, double, thick_thin, thin_thick or triple",
            has_document,
            next_format
        ),
        cmd!(
            query "document.next_formatting",
            "Show the Next Shape's Formatting",
            ["Home", "Font"],
            None,
            "page: whole number, optional, the page the next shape would be drawn on (default: the first page that is not a background)",
            has_document,
            next_formatting
        ),
    ]
}

/// The name of the control a key of `document.next_format` belongs to, with its value where the control is one of several that share the key.
fn label_of_key(key: &str, value: &Value) -> Option<&'static str> {
    let word = value.as_str().map(str::trim).unwrap_or_default().to_ascii_lowercase();
    Some(match key {
        "font" => "Font",
        "size" => "Font Size",
        "bold" => "Bold",
        "italic" => "Italic",
        "underline" => "Underline",
        "strike" => "Strikethrough",
        "color" => "Font Color",
        "case" => "Change Case",
        "align" => match word.as_str() {
            "left" => "Align Left",
            "center" => "Center",
            "right" => "Align Right",
            "justify" => "Justify",
            _ => "Distributed",
        },
        "valign" => match word.as_str() {
            "top" => "Align Top",
            "bottom" => "Align Bottom",
            _ => "Align Middle",
        },
        "bullet" => "Bullets",
        "indent" => {
            if word == "decrease" {
                "Decrease Indent"
            } else {
                "Increase Indent"
            }
        }
        "direction" => {
            if word == "rtl" {
                "Right-to-Left"
            } else {
                "Left-to-Right"
            }
        }
        "vertical" => "Vertical Text",
        "fill" => "Fill Color",
        "line" => "Line Color",
        "weight" => "Line Weight",
        "pattern" | "dash_style" => "Dashes",
        "begin_arrow" | "end_arrow" | "begin_arrow_size" | "end_arrow_size" | "begin_marker" | "end_marker" => "Arrows",
        "fill_transparency" | "line_transparency" => "Transparency",
        "fill_pattern" | "fill_background" => "Fill Pattern",
        "line_cap" | "compound" => "Line",
        "rounding" => "Rounding",
        _ => return None,
    })
}

/// The name of the undo step of `document.next_format` with `p`.
fn label_of(p: &Value) -> &'static str {
    let mut found: Option<&'static str> = None;
    if let Value::Object(map) = p {
        for (key, value) in map {
            let Some(label) = label_of_key(key, value) else { continue };
            match found {
                Some(seen) if seen != label => return "Format",
                _ => found = Some(label),
            }
        }
    }
    found.unwrap_or("Format")
}

/// The page `p` names, or the first page that is not a background.
fn page_of(s: &Session, p: &Value, cmd: &str) -> Result<u32> {
    let doc = s.document_or(cmd)?;
    match optional_whole(p, "page", cmd)? {
        Some(page) if doc.page(page).is_some() => Ok(page),
        Some(page) => Err(bad(cmd, format!("there is no page {page}"))),
        None => doc.first_foreground_page().map(|page| page.id).ok_or_else(|| failed(cmd, "the drawing has no page")),
    }
}

/// How many cells the next shape holds: 0 where nothing was set.
fn cells_held(s: &Session) -> usize {
    s.document().map_or(0, |doc| next_cells(doc).len())
}

/// Sets what the next shapes drawn take → `{page, label, changed, cells}`: the name of the undo step, whether the drawing changed (a press that sets what the next shape has already changes
/// nothing and makes no step), and how many cells the next shape holds.
fn next_format(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "document.next_format";
    let page = page_of(s, p, ID)?;
    let shape = shape_format_of(s, p, page, ID)?;
    let text = text_format_of(p, ID)?;
    if shape == ShapeFormat::default() && text.is_empty() {
        return Err(bad(
            ID,
            "nothing to format: give at least one of font, size, bold, italic, underline, strike, color, align, valign, bullet, indent, case, direction, vertical, fill, line, weight, pattern, begin_arrow, end_arrow, begin_arrow_size, end_arrow_size, begin_marker, end_marker, dash_style, rounding, fill_transparency, line_transparency, fill_pattern, fill_background, line_cap or compound",
        ));
    }
    let label = match optional_text(p, "label", ID)? {
        Some(given) => {
            diacraft_doc::check_text(given).map_err(|problem| bad(ID, format!("`label` {problem}")))?;
            given.to_owned()
        }
        None => label_of(p).to_owned(),
    };
    let follow = s.apply_theme_to_new_shapes();
    let changed = s.edit_if(&label, |doc| {
        let changed = format_next_shape(doc, page, &shape, &text, follow).map_err(|problem| problem.into_engine(ID))?;
        Ok((changed, changed))
    })?;
    Ok(json!({ "page": page, "label": label, "changed": changed, "cells": cells_held(s) }))
}

/// What the next shape drawn on a page looks like → `{page, cells, formatting}`: `formatting` holds what `shape.formatting` gives for a shape (its `id` aside), for the shape the Rectangle tool
/// would draw on the page now; `cells` is how many cells the next shape holds (0 where nothing was set). Nothing is changed and nothing is recorded.
fn next_formatting(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "document.next_formatting";
    let page = page_of(s, p, ID)?;
    let doc = s.document_or(ID)?;
    let look = next_shape_look(doc, page, s.apply_theme_to_new_shapes()).map_err(|problem| problem.into_engine(ID))?;
    let mut formatting = look_json(&look, units_per_inch(doc, page));
    if let Value::Object(map) = &mut formatting {
        map.remove("id");
    }
    Ok(json!({ "page": page, "cells": cells_held(s), "formatting": formatting }))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/format/next_shape/tests.rs"]
mod tests;
