//! The finisher of the Business Process stencils: what a master's shape holds besides what the generic build gives it (its outline, its connection points, its dress and its catalogue rows).
//!
//! * M6: the margins and the alignment the spec gives; the text block where the spec gives one, as shares of the box (a 2-D shape) or as a length along and across the line (a
//!   1-D shape), written as formulas so that it follows a resize; where a hidden handle moves the text, the block's pin is that handle (`SETATREF`), so a drag of it carries the words.
//! * M8: each handle the spec counts, in its row, at its place, with its two behaviour codes. Its place is a share of the box for codes 0, 1, 5 and 6 and a length
//!   from the edge the code names otherwise (times the drop factor). What a drag does was not seen: a handle moves only the rule, the bars or the words the master's
//!   look says it moves (M18), and nothing else.
//! * **Hidden rows** (M10): a row the spec marks hidden holds `Invisible` 1.
//! * **Line ends** (M5): a line whose drop is no line to the right holds its ends as the spec measured them.

use std::sync::Arc;

use diacraft_doc::{Cell, Row, Section, Shape, Value};

use super::spec::{Block, Draw, Extra, Handle};
use super::{house, pictures};
use crate::stencil::link_frame::{self, Frame};
use crate::stencil::{MasterSpec, Units, flagged_section, number_text, put, row};

/// The factor of the drop scale on the shape itself.
pub(super) const FACTOR: &str = "IF(DropOnPageScale>0,DropOnPageScale,1)";

fn constant(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

/// A length of `pt` points, as a cell that shows points.
fn points(pt: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(pt / 72.0))).with_unit("PT")
}

/// A formula of a length, which the build works out.
pub(super) fn length_of(text: &str) -> Cell {
    Cell::with_formula(text, None).with_unit("IN")
}

pub(super) fn string(text: &str) -> Cell {
    Cell::constant(Value::from_text(text)).with_unit("STR")
}

/// A number written with every digit, so that a formula's constant is what it says (a nine-place cache never recalculates, the catalogue's lesson).
pub(super) fn digits(n: f64) -> String {
    let text = format!("{n}");
    if text.contains('e') { number_text(n) } else { text }
}

/// What a master of this family holds besides the generic build.
pub(super) fn finish(spec: &MasterSpec, extra: &Extra, units: Units, shape: &mut Shape) {
    let size = spec.size_in(units);
    if extra.turned != 0.0 {
        let sheet = Arc::make_mut(&mut shape.sheet);
        put(&mut sheet.cells, "Angle", Cell::with_formula(&format!("{} deg", digits(extra.turned)), None).with_unit("DEG"));
    }
    if let Draw::Picture(picture) = extra.draw {
        pictures::finish(picture, extra, size, shape);
        return;
    }
    if let Draw::House(part) = extra.draw {
        house::finish(part, extra, size, shape);
        return;
    }
    text_cells(extra, shape);
    if !extra.handles.is_empty() {
        let section = controls_section(extra.handles, size);
        Arc::make_mut(&mut shape.sheet).insert_section(usize::MAX, Arc::new(section));
    }
    block_cells(extra, size, shape);
    middle_words(spec, shape);
    rules(extra, shape);
    hide_data(extra.hidden_data, shape);
    own_ends(extra, shape);
}

/// Margins and alignment (M6).
pub(super) fn text_cells(extra: &Extra, shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, pt) in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"].into_iter().zip(extra.margins) {
        put(&mut sheet.cells, name, points(pt));
    }
    put(&mut sheet.cells, "VerticalAlign", constant(&extra.align.1.to_string()));
    let mut section = Section::new("Paragraph", None);
    let mut row = Row { ix: Some(0), ..Row::default() };
    put(&mut row.cells, "HorzAlign", constant(&extra.align.0.to_string()));
    section.append_row(Arc::new(row));
    sheet.insert_section(usize::MAX, Arc::new(section));
    if extra.text_angle != 0.0 {
        put(&mut sheet.cells, "TxtAngle", Cell::with_formula(&format!("{} deg", digits(extra.text_angle)), None).with_unit("DEG"));
    }
}

/// Whether a handle moves the text block: its tip says it moves the text or the label.
pub(super) fn moves_text(h: &Handle) -> bool {
    let tip = h.tip.to_ascii_lowercase();
    tip.contains("text") || tip.contains("label")
}

/// The text block.
fn block_cells(extra: &Extra, (w, h): (f64, f64), shape: &mut Shape) {
    let text_handle = extra.handles.iter().find(|h| moves_text(h));
    let cells = &mut Arc::make_mut(&mut shape.sheet).cells;
    let (pin_x, pin_y, width, height, loc) = match extra.block {
        Block::Outline => return,
        Block::Share { w: bw, h: bh, x, y, loc } => {
            (format!("Width*{}", digits(x)), format!("Height*{}", digits(y)), format!("Width*{}", digits(bw)), format!("Height*{}", digits(bh)), loc)
        }
        Block::Line { w: bw, h: bh, x, y, loc } => (
            format!("Width*{}", digits(x)),
            format!("{}*{FACTOR}", digits(y)),
            format!("{}*{FACTOR}", digits(bw)),
            format!("{}*{FACTOR}", digits(bh)),
            loc,
        ),
    };
    let _ = (w, h);
    let (pin_x, pin_y) = match text_handle {
        Some(handle) => (format!("SETATREF(Controls.{})", handle.row), format!("SETATREF(Controls.{}.Y)", handle.row)),
        None => (pin_x, pin_y),
    };
    for (name, text) in [
        ("TxtPinX", pin_x),
        ("TxtPinY", pin_y),
        ("TxtWidth", width),
        ("TxtHeight", height),
        ("TxtLocPinX", format!("TxtWidth*{}", digits(loc.0))),
        ("TxtLocPinY", format!("TxtHeight*{}", digits(loc.1))),
    ] {
        put(cells, name, length_of(&text));
    }
}

/// A routed line whose frame is a level run or a rise of its ends (`link_frame.rs`) holds its words at its middle (M6), whichever way the ends lie. The block's own local
/// pin is its middle too: the route finds it there and writes no number over the formula, which would keep the height of a drop at 1:1 on a page with a drawing scale.
fn middle_words(spec: &MasterSpec, shape: &mut Shape) {
    if matches!(link_frame::of(spec.id).map(|link| link.frame), Some(Frame::Level(_) | Frame::Rise(_))) {
        let cells = &mut Arc::make_mut(&mut shape.sheet).cells;
        put(cells, "TxtPinX", length_of("Width*0.5"));
        put(cells, "TxtPinY", length_of("Height*0.5"));
        put(cells, "TxtLocPinY", length_of("TxtHeight*0.5"));
    }
}

/// The formula of a handle's place on one axis: `of` is `Width` or `Height`, `share` its place, `size` the master's size on that axis and `code` its behaviour.
pub(super) fn place(of: &str, share: f64, size: f64, code: u8, inches: bool) -> String {
    if inches {
        return format!("{}*{FACTOR}", digits(share));
    }
    match code {
        2 | 7 => format!("{}*{FACTOR}", digits(share * size)),
        3 | 8 => format!("{of}*0.5+{}*{FACTOR}", digits((share - 0.5) * size)),
        4 | 9 => format!("{of}-{}*{FACTOR}", digits((1.0 - share) * size)),
        _ => format!("{of}*{}", digits(share)),
    }
}

/// The `Control` section (the element's name; a formula spells it `Controls`).
pub(super) fn controls_section(handles: &[Handle], (w, h): (f64, f64)) -> Section {
    let mut section = Section::new("Control", None);
    for handle in handles {
        let x = place("Width", handle.x, w, handle.xcon, false);
        let y = place("Height", handle.y, h, handle.ycon, handle.y_inches);
        let mut row = Row { name: Some(Arc::from(handle.row)), ..Row::default() };
        for (cell, value) in [
            ("X", length_of(&x)),
            ("Y", length_of(&y)),
            ("XDyn", length_of(&format!("Controls.{}", handle.row))),
            ("YDyn", length_of(&format!("Controls.{}.Y", handle.row))),
            ("XCon", constant(&handle.xcon.to_string())),
            ("YCon", constant(&handle.ycon.to_string())),
            ("CanGlue", constant(if handle.glue { "1" } else { "0" })),
            ("Prompt", string(handle.tip)),
        ] {
            put(&mut row.cells, cell, value);
        }
        section.append_row(Arc::new(row));
    }
    section
}

/// The rule or the bars a handle moves (M18: "which its handle moves"), a stroke over the outline.
fn rules(extra: &Extra, shape: &mut Shape) {
    let Some(handle) = extra.handles.first() else { return };
    let x = format!("Controls.{}", handle.row);
    let y = format!("Controls.{}.Y", handle.row);
    let lines: Vec<[(String, String); 2]> = match extra.draw {
        Draw::Rule { level: true } => vec![[("0".into(), y.clone()), ("Width".into(), y)]],
        Draw::Rule { level: false } => vec![[(x.clone(), "0".into()), (x, "Height".into())]],
        Draw::Bars => vec![
            [(x.clone(), "0".into()), (x.clone(), "Height".into())],
            [(format!("Width-{x}"), "0".into()), (format!("Width-{x}"), "Height".into())],
        ],
        _ => return,
    };
    let sheet = Arc::make_mut(&mut shape.sheet);
    let at = sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").count();
    let mut section = flagged_section(u32::try_from(at).unwrap_or(0), false);
    let mut ix = 0u32;
    for [(x0, y0), (x1, y1)] in lines {
        for (kind, x, y) in [("MoveTo", x0, y0), ("LineTo", x1, y1)] {
            ix += 1;
            section.append_row(row(ix, Some(kind), vec![("X", length_of(&x)), ("Y", length_of(&y))]));
        }
    }
    sheet.insert_section(usize::MAX, Arc::new(section));
}

/// `Invisible` 1 on the Shape Data rows the spec marks hidden.
pub(super) fn hide_data(rows: &[&str], shape: &mut Shape) {
    if rows.is_empty() {
        return;
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    for section in sheet.sections.iter_mut().filter(|s| s.name.as_str() == "Property") {
        let section = Arc::make_mut(section);
        for held in section.rows.iter_mut() {
            if held.name.as_deref().is_some_and(|n| rows.contains(&n)) {
                put(&mut Arc::make_mut(held).cells, "Invisible", constant("1").with_unit("BOOL"));
            }
        }
    }
}

/// The ends of a line whose drop is no line to the right.
fn own_ends(extra: &Extra, shape: &mut Shape) {
    let Some((across, up)) = extra.span else { return };
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, inches) in [("BeginX", 0.0), ("BeginY", 0.0), ("EndX", across), ("EndY", up)] {
        put(&mut sheet.cells, name, crate::stencil::meta::exact_length(inches));
    }
}
