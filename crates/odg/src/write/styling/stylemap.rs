//! The cells a restyle changes, and the attributes of a style they become:
//! which cell feeds which attribute of the shape's automatic style, and what an edit of the cell writes there.
//!
//! **What is written.** The fill (`FillPattern` 0 and 1, `FillForegnd`, `FillForegndTrans`), the line (`LinePattern` 0 to 23, `LineWeight`,
//! `LineColor`, `LineColorTrans`, `LineCap`), and the text block's vertical alignment and four margins. A line pattern of 2 to 23 is `draw:stroke="dash"` and a
//! `draw:stroke-dash` of DiaCraft's own that the save puts in `office:styles` ([`super::dash`]). **What is refused, in words:** a fill pattern
//! of 2 or more (a hatch is written as a solid fill with the pattern number as tier 2), a line pattern past 23, a custom one (254) and a fraction (the table has no row for
//! them), a gradient, a colour that is not `#rrggbb` (a palette index is written as its RGB, which needs the palette), a cell
//! that holds a formula (the formula is tier 2), and every cell not named here: a shadow, a line end, a run's or a paragraph's cells. A
//! change is never dropped.
mod cell_val;
mod style_edit;

use diacraft_doc::Cell;

use crate::read::values::names::Ns;
use crate::write::splice;
pub(crate) use cell_val::{CellVal, PageEdit};
pub(crate) use style_edit::StyleEdit;

/// The style cells the writer writes, by name.
pub(crate) const CELLS: [&str; 24] = [
    "FillPattern",
    "FillGradientEnabled",
    "FillForegnd",
    "FillForegndTrans",
    "FillBkgndTrans",
    "ShdwPattern",
    "ShapeShdwType",
    "ShdwForegnd",
    "ShdwForegndTrans",
    "ShapeShdwOffsetX",
    "ShapeShdwOffsetY",
    "LinePattern",
    "LineWeight",
    "LineColor",
    "LineColorTrans",
    "LineCap",
    "VerticalAlign",
    "TopMargin",
    "BottomMargin",
    "LeftMargin",
    "BeginArrow",
    "BeginArrowSize",
    "EndArrow",
    "EndArrowSize",
];

/// The line-end cells.
pub(crate) const ARROW_CELLS: [&str; 4] = ["BeginArrow", "BeginArrowSize", "EndArrow", "EndArrowSize"];

/// The cells a line end's attributes and a dash's form are worked out from: the four of the ends, the weight of the line (a marker's width follows it) and its cap (a dash's form follows it).
pub(crate) const LINE_END_CELLS: [&str; 6] = ["BeginArrow", "BeginArrowSize", "EndArrow", "EndArrowSize", "LineWeight", "LineCap"];

/// The four margin cells.
pub(crate) const MARGINS: [(&str, &str); 4] =
    [("TopMargin", "padding-top"), ("BottomMargin", "padding-bottom"), ("LeftMargin", "padding-left"), ("RightMargin", "padding-right")];

/// The cells of a page sheet that a page layout holds: the page's size, margins and orientation.
pub(crate) const PAGE_CELLS: [&str; 7] =
    ["PageWidth", "PageHeight", "PageLeftMargin", "PageRightMargin", "PageTopMargin", "PageBottomMargin", "PrintPageOrientation"];

/// Which properties element holds an attribute: the graphic properties.
pub(crate) const GRAPHIC: usize = 0;

/// The attributes of a bitmap fill that go with the picture: the `draw:fill-image-*` and the repeat mode (`style:repeat`) that only a picture uses.
const FILL_IMAGE: [(Ns, &str); 7] = [
    (Ns::Draw, "fill-image-name"),
    (Ns::Draw, "fill-image-width"),
    (Ns::Draw, "fill-image-height"),
    (Ns::Draw, "fill-image-ref-point"),
    (Ns::Draw, "fill-image-ref-point-x"),
    (Ns::Draw, "fill-image-ref-point-y"),
    (Ns::Style, "repeat"),
];

/// What is written for an attribute of a style.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Val {
    /// This text.
    Text(String),
    /// This length in inches, in the unit the attribute has, else the page's.
    Length(f64),
    /// The attribute is taken out.
    Remove,
}

/// One attribute of a style's properties to write.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Op {
    /// The properties element: 0 graphic, 1 paragraph, 2 text.
    pub prop: usize,
    pub ns: Ns,
    pub local: &'static str,
    pub val: Val,
}

/// Whether the cell `name` is a line end's number and says 254, the custom end (`USE` of a master): the writer draws number 4's marker for it and the
/// cell itself is tier 2.
pub(crate) fn is_custom_end(name: &str, cell: &Cell) -> bool {
    crate::ext::fingerprint::is_custom_end(name, cell)
}

/// The attributes of a page layout's properties that an edit of the page cells writes.
pub(crate) fn page_ops(changes: &[(&'static str, Option<CellVal>)]) -> Result<Vec<Op>, &'static str> {
    let mut ops = Vec::new();
    for (cell, new) in changes {
        let (ns, local) = match *cell {
            "PageWidth" => (Ns::Fo, "page-width"),
            "PageHeight" => (Ns::Fo, "page-height"),
            "PageLeftMargin" => (Ns::Fo, "margin-left"),
            "PageRightMargin" => (Ns::Fo, "margin-right"),
            "PageTopMargin" => (Ns::Fo, "margin-top"),
            "PageBottomMargin" => (Ns::Fo, "margin-bottom"),
            _ => (Ns::Style, "print-orientation"),
        };
        let val = match (*cell, new) {
            ("PageWidth" | "PageHeight", None) => return Err("a page with no width or no height"),
            ("PrintPageOrientation", Some(v)) => match v.number {
                Some(1.0) => Val::Text("portrait".into()),
                Some(2.0) => Val::Text("landscape".into()),
                _ => return Err("a page orientation that is not 1 or 2"),
            },
            (_, Some(v)) => length(v)?,
            (_, None) => Val::Remove,
        };
        ops.push(Op { prop: 3, ns, local, val });
    }
    Ok(ops)
}

/// The static name of a style cell the writer writes, or `None`.
pub(crate) fn static_cell(name: &str) -> Option<&'static str> {
    CELLS.iter().copied().chain(std::iter::once("RightMargin")).find(|c| *c == name)
}

/// `draw:secondary-fill-color`, the colour of an extrusion's sides.
pub(crate) fn secondary_colour(colour: String) -> Op {
    Op { prop: GRAPHIC, ns: Ns::Draw, local: crate::extrusion::SECONDARY, val: Val::Text(colour) }
}

fn op(ns: Ns, local: &'static str, val: Val) -> Op {
    Op { prop: GRAPHIC, ns, local, val }
}

/// Whether the attribute `(ns, local)` is one of a bitmap fill's that go with the picture ([`FILL_IMAGE`]).
pub(crate) fn goes_with_a_picture(ns: Ns, local: &str) -> bool {
    FILL_IMAGE.iter().any(|(n, l)| *n == ns && *l == local)
}

/// `draw:fill` set to `kind`, and the names of a gradient and a hatch and every attribute of a bitmap taken out when the kind no longer uses them (the row:
/// `draw:fill-gradient-name`, `draw:fill-hatch-name`, `draw:fill-hatch-solid`, `draw:fill-image-*`).
pub(crate) fn fill_ops(kind: &str) -> Vec<Op> {
    let mut ops = vec![op(Ns::Draw, "fill", Val::Text(kind.to_owned()))];
    for local in ["fill-gradient-name", "fill-hatch-name", "fill-hatch-solid"] {
        ops.push(op(Ns::Draw, local, Val::Remove));
    }
    for (ns, local) in FILL_IMAGE {
        ops.push(op(ns, local, Val::Remove));
    }
    ops
}

/// The `draw:fill` of [`StyleEdit::fill_kind`], written once for the edit: by the first of the cells that call for it (`FillForegnd`, `FillGradientEnabled`).
fn fill_once(cell: &'static str, edit: &StyleEdit) -> Vec<Op> {
    let Some(kind) = edit.fill_kind else { return Vec::new() };
    let first = edit.changes.iter().map(|(n, _)| *n).find(|n| matches!(*n, "FillForegnd" | "FillGradientEnabled"));
    if first == Some(cell) { fill_ops(kind) } else { Vec::new() }
}

/// A colour as ODF writes it: `#rrggbb`, lower case. `Err` for any other text.
/// Whether `t` is a colour as the schema of the format writes one: `#` and six hexadecimal digits. Every colour the writer writes passes through this.
pub(crate) fn is_colour(t: &str) -> bool {
    t.len() == 7 && t.starts_with('#') && t.bytes().skip(1).all(|b| b.is_ascii_hexdigit())
}

fn colour(v: &CellVal) -> Result<String, &'static str> {
    let t = v.text.as_str();
    if is_colour(t) {
        Ok(t.to_ascii_lowercase())
    } else {
        Err("a colour cell that is not #rrggbb (a palette index is written as its RGB, which needs the palette)")
    }
}

/// A share of 0 to 1 as the percentage ODF writes for its complement: `75%` for 0.25, to nine places and no more.
fn complement_percent(v: &CellVal) -> Result<String, &'static str> {
    let share = v.number.filter(|n| n.is_finite() && (0.0..=1.0).contains(n)).ok_or("a transparency that is not a number from 0 to 1")?;
    let percent = ((1.0 - share) * 100.0 * 1e9).round() / 1e9;
    Ok(format!("{percent}%"))
}

fn length(v: &CellVal) -> Result<Val, &'static str> {
    let inches = v.number.filter(|n| n.is_finite()).ok_or("a length cell that is not a number")?;
    Ok(Val::Length(inches))
}

/// The attributes written for the change of one style cell: `new` is the cell's value in the model, `None` where it is gone. `all` says what
/// the whole edit holds, for the cells that are written together (the four margins).
#[expect(clippy::too_many_lines, reason = "rule table: one arm or row per rule")]
pub(crate) fn ops_for(cell: &'static str, new: Option<&CellVal>, edit: &StyleEdit) -> Result<Vec<Op>, &'static str> {
    Ok(match (cell, new) {
        // A gradient written as a display form says the fill's kind itself (`StyleEdit::fx`).
        ("FillPattern", Some(v)) if v.number == Some(1.0) && edit.fx.is_some_and(|f| f.is_gradient()) => Vec::new(),
        ("FillPattern", Some(v)) => match v.number {
            Some(0.0) => fill_ops("none"),
            Some(1.0) => fill_ops("solid"),
            _ => return Err("a fill pattern of 2 or more (a hatch is a solid fill with the pattern as tier 2, which a later version writes)"),
        },
        ("FillPattern", None) => vec![op(Ns::Draw, "fill", Val::Remove)],
        ("FillGradientEnabled", Some(v)) if v.number == Some(0.0) => fill_once(cell, edit),
        // Turned on beside a gradient of DiaCraft's own, which the display form says and the reader reads as `FillGradientEnabled` 1.
        ("FillGradientEnabled", Some(v)) if v.number == Some(1.0) && edit.fx.is_some_and(|f| f.is_gradient()) => Vec::new(),
        ("FillGradientEnabled", _) => return Err("a gradient fill (its mapping is not settled yet)"),
        // The marks of a hatch are the hatch's colour, and `draw:fill-color` is its ground: the cell is carried (`fx::display_of` tells the rebuild).
        ("FillForegnd", Some(_)) if matches!(edit.fx, Some(super::fx::Fill::Hatch(..) | super::fx::Fill::Stipple(..))) => {
            return Err("a fill colour that is the marks of a hatch (the ground takes the attribute)");
        }
        ("FillForegnd", Some(v)) => {
            let mut ops = vec![op(Ns::Draw, "fill-color", Val::Text(colour(v)?))];
            ops.extend(fill_once(cell, edit));
            ops
        }
        ("FillForegnd", None) => vec![op(Ns::Draw, "fill-color", Val::Remove)],
        ("FillForegndTrans", Some(v)) => {
            vec![op(Ns::Draw, "opacity", Val::Text(complement_percent(v)?)), op(Ns::Draw, "opacity-name", Val::Remove)]
        }
        ("FillForegndTrans", None) => vec![op(Ns::Draw, "opacity", Val::Remove), op(Ns::Draw, "opacity-name", Val::Remove)],
        // The reader sets it with `FillForegndTrans` only where the fill is a hatch over its ground, and no attribute is its own.
        ("FillBkgndTrans", _) => {
            let with = edit.changes.iter().any(|(name, v)| *name == "FillForegndTrans" && v.as_ref().map(|v| v.number) == new.map(|v| v.number));
            if !with {
                return Err("a change of FillBkgndTrans that FillForegndTrans does not share (no attribute is its own)");
            }
            if !matches!(edit.fx, Some(super::fx::Fill::Hatch(..))) {
                return Err("a FillBkgndTrans beside a fill that is no hatch over its ground (the reader gives the ground no share of the opacity)");
            }
            Vec::new()
        }
        // The shadow: visible or hidden, its colour, its opacity (the complement of the cell's share), and its offset on the page's axes, y running down in the file and up in the
        // cell. **A type of 1 is what a visible shadow reads back as** (`shadow_visible`), so it is written by `ShdwPattern` alone; any other type, and the blur and the size of the
        // shadow, which ODF has no attribute for, are carried.
        ("ShdwPattern", Some(v)) => match v.number {
            Some(0.0) => vec![op(Ns::Draw, "shadow", Val::Text("hidden".into()))],
            Some(1.0) => vec![op(Ns::Draw, "shadow", Val::Text("visible".into()))],
            _ => return Err("a shadow pattern that is not 0 or 1"),
        },
        ("ShdwPattern", None) => vec![op(Ns::Draw, "shadow", Val::Remove)],
        ("ShapeShdwType", Some(v)) if v.number == Some(1.0) && edit.shadow_visible == Some(true) => Vec::new(),
        ("ShapeShdwType", _) => {
            return Err("a shadow type other than 1, or a type beside no visible shadow (the file says it only with a visible shadow)");
        }
        ("ShdwForegnd", Some(v)) => vec![op(Ns::Draw, "shadow-color", Val::Text(colour(v)?))],
        ("ShdwForegnd", None) => vec![op(Ns::Draw, "shadow-color", Val::Remove)],
        ("ShdwForegndTrans", Some(v)) => vec![op(Ns::Draw, "shadow-opacity", Val::Text(complement_percent(v)?))],
        ("ShdwForegndTrans", None) => vec![op(Ns::Draw, "shadow-opacity", Val::Remove)],
        ("ShapeShdwOffsetX", Some(v)) => vec![op(Ns::Draw, "shadow-offset-x", length(v)?)],
        ("ShapeShdwOffsetX", None) => vec![op(Ns::Draw, "shadow-offset-x", Val::Remove)],
        ("ShapeShdwOffsetY", Some(v)) => {
            let inches = v.number.filter(|n| n.is_finite()).ok_or("a length cell that is not a number")?;
            // ODF's y runs down the page and the cell's up; zero stays zero, never minus zero.
            vec![op(Ns::Draw, "shadow-offset-y", Val::Length(if inches == 0.0 { 0.0 } else { -inches }))]
        }
        ("ShapeShdwOffsetY", None) => vec![op(Ns::Draw, "shadow-offset-y", Val::Remove)],
        ("LinePattern", Some(v)) => match v.number {
            Some(0.0) => vec![op(Ns::Draw, "stroke", Val::Text("none".into()))],
            Some(1.0) => vec![op(Ns::Draw, "stroke", Val::Text("solid".into()))],
            // A pattern of the table is a dash of DiaCraft's own, in the form the line's cap draws; its definition is the save's to put in `office:styles`.
            Some(n) => match super::dash::DashKey::of_pattern(n, edit.cap_is_flat()) {
                Some(dash) => vec![op(Ns::Draw, "stroke", Val::Text("dash".into())), op(Ns::Draw, "stroke-dash", Val::Text(dash.name()))],
                None => {
                    return Err(
                        "a line pattern that is not 0 to 23 (a pattern past the table, a custom one and a fraction have no dash: they are carried)",
                    );
                }
            },
            None => return Err("a line pattern that is not a number"),
        },
        ("LinePattern", None) => vec![op(Ns::Draw, "stroke", Val::Remove)],
        ("LineWeight", Some(v)) => vec![op(Ns::Svg, "stroke-width", length(v)?)],
        ("LineWeight", None) => vec![op(Ns::Svg, "stroke-width", Val::Remove)],
        ("LineColor", Some(v)) => vec![op(Ns::Svg, "stroke-color", Val::Text(colour(v)?))],
        ("LineColor", None) => vec![op(Ns::Svg, "stroke-color", Val::Remove)],
        ("LineColorTrans", Some(v)) => vec![op(Ns::Svg, "stroke-opacity", Val::Text(complement_percent(v)?))],
        ("LineColorTrans", None) => vec![op(Ns::Svg, "stroke-opacity", Val::Remove)],
        ("LineCap", Some(v)) => {
            let (cap, join) = match v.number {
                Some(0.0) => ("round", "round"),
                Some(1.0) => ("butt", "miter"),
                Some(2.0) => ("square", "miter"),
                _ => return Err("a line cap that is not 0, 1 or 2"),
            };
            vec![op(Ns::Svg, "stroke-linecap", Val::Text(cap.into())), op(Ns::Draw, "stroke-linejoin", Val::Text(join.into()))]
        }
        ("LineCap", None) => vec![op(Ns::Svg, "stroke-linecap", Val::Remove), op(Ns::Draw, "stroke-linejoin", Val::Remove)],
        ("VerticalAlign", Some(v)) => {
            let word = match v.number {
                Some(0.0) => "top",
                Some(1.0) => "middle",
                Some(2.0) => "bottom",
                _ => return Err("a vertical alignment that is not 0, 1 or 2"),
            };
            vec![op(Ns::Draw, "textarea-vertical-align", Val::Text(word.into()))]
        }
        ("VerticalAlign", None) => vec![op(Ns::Draw, "textarea-vertical-align", Val::Remove)],
        ("TopMargin" | "BottomMargin" | "LeftMargin" | "RightMargin", _) => {
            // The four paddings are written together, and `fo:padding` they replace is taken out (the row).
            let mut ops = Vec::new();
            for (name, local) in MARGINS {
                let held = edit.margins.iter().find(|(n, _)| *n == name).and_then(|(_, v)| v.as_ref());
                let val = match held {
                    Some(v) => length(v)?,
                    None => Val::Remove,
                };
                ops.push(op(Ns::Fo, local, val));
            }
            ops.push(op(Ns::Fo, "padding", Val::Remove));
            // Written once, by the first of the four cells that changed.
            let first = edit.changes.iter().map(|(n, _)| *n).find(|n| MARGINS.iter().any(|(m, _)| m == n));
            if first != Some(cell) {
                return Ok(Vec::new());
            }
            ops
        }
        ("BeginArrow" | "BeginArrowSize" | "EndArrow" | "EndArrowSize", _) => line_end_ops(cell, new, edit)?,
        _ => return Err("a style cell the writer does not write to an automatic style"),
    })
}

/// The attributes of a line end: `draw:marker-start` or `-end` naming DiaCraft's own marker for the number, its width and whether it is
/// centred on the vertex; written once for the end, by the first of its two cells that changed. A number of 0 writes the empty name (the style then draws no
/// end, whatever its parent's does) and takes the width and the centre out; a cell that is gone takes all three out. The marker's `draw:marker` element is
/// the save's to add to `office:styles` (`markers.rs`, and the editor notes which).
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the line end number is checked whole from 0 to 1000")]
fn line_end_ops(cell: &'static str, new: Option<&CellVal>, edit: &StyleEdit) -> Result<Vec<Op>, &'static str> {
    let (arrow_cell, size_cell, end) =
        if cell.starts_with("Begin") { ("BeginArrow", "BeginArrowSize", "start") } else { ("EndArrow", "EndArrowSize", "end") };
    let first = edit.changes.iter().map(|(n, _)| *n).find(|n| *n == arrow_cell || *n == size_cell);
    if first != Some(cell) {
        return Ok(Vec::new());
    }
    let _ = new;
    let (local_marker, local_width, local_centre): (&'static str, &'static str, &'static str) = if end == "start" {
        ("marker-start", "marker-start-width", "marker-start-center")
    } else {
        ("marker-end", "marker-end-width", "marker-end-center")
    };
    let removed = || vec![op(Ns::Draw, local_marker, Val::Remove), op(Ns::Draw, local_width, Val::Remove), op(Ns::Draw, local_centre, Val::Remove)];
    let changed_arrow = edit.changes.iter().find(|(n, _)| *n == arrow_cell).map(|(_, v)| v);
    if matches!(changed_arrow, Some(None)) {
        return Ok(removed());
    }
    let line = |name: &str| edit.line.iter().find(|(n, _)| *n == name).map(|(_, v)| *v);
    let arrow = changed_arrow.and_then(|v| v.as_ref()).and_then(|v| v.number).or_else(|| line(arrow_cell));
    let Some(arrow) = arrow else { return Ok(Vec::new()) };
    if !(arrow.is_finite() && arrow >= 0.0 && arrow.fract() == 0.0 && arrow <= 1000.0) {
        return Err("a line end number that is not 0 to 45 (nor 254, the custom end)");
    }
    let number = arrow as u32;
    if number == 0 {
        // Only an arrow that was set to 0 says so; a size beside no end says nothing.
        return Ok(if changed_arrow.is_some() {
            vec![
                op(Ns::Draw, local_marker, Val::Text(String::new())),
                op(Ns::Draw, local_width, Val::Remove),
                op(Ns::Draw, local_centre, Val::Remove),
            ]
        } else {
            Vec::new()
        });
    }
    let class = splice::styles::markers::class_of_cell(
        line(size_cell).or_else(|| edit.changes.iter().find(|(n, _)| *n == size_cell).and_then(|(_, v)| v.as_ref()?.number)),
    )?;
    // The line's weight, in points: 0.75 pt where nothing says (the root style's), and a refusal in words past what a marker is written for.
    let weight_pt = splice::styles::markers::weight_pt(line("LineWeight"))?;
    // The custom end (254) is drawn as number 4's marker and the filled diamond as its own; the cell is carried by the extension, which the caller sees to.
    let drawn = if edit.diamonds.contains(&arrow_cell) { splice::styles::markers::DIAMOND } else { splice::styles::markers::drawn_as(number) };
    let plan = splice::styles::markers::plan(drawn, class, weight_pt)?;
    Ok(vec![
        op(Ns::Draw, local_marker, Val::Text(plan.key.name())),
        op(Ns::Draw, local_width, Val::Text(splice::styles::markers::points_text(plan.width))),
        op(Ns::Draw, local_centre, if splice::styles::marker_art::is_centred(drawn) { Val::Text("true".to_owned()) } else { Val::Remove }),
    ])
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/styling/stylemap/tests.rs"]
mod tests;
