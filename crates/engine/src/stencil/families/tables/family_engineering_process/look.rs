//! What the mechanical and process engineering family writes on a master besides its figure: the observed look of each master (spec fields M6, M12
//! and M13), its menu's cells, and the finisher that puts the facts, the look and the figure (`kit.rs`) on its shape.
//!
//! The rules are (M5; the pipelines and the instrument signal lines are DiaCraft's routed connector,
//! [`routed`]); the text block is on [`text_block`] and the fill of a line on [`finish`].

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RowKey, Shape, Sheet, Value};

use crate::stencil::family_general::figure::{self, E, Facts, Pen, UserValue, f};
use crate::stencil::meta::Units;
use crate::stencil::number_text;

const MM_PER_INCH: f64 = 25.4;

const MARGINS: [&str; 4] = ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"];

/// How a master's text block is placed (M6).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::stencil) enum Block {
    /// No text transform of its own: the whole box.
    Whole,
    /// The pin's x and y, the width and the height, in shares of the box; and the block's size in inches the spec reads beside them.
    Shares(f64, f64, f64, f64, f64, f64),
}

/// How a master is framed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::stencil) enum Frame {
    Box,
    Along,
    Routed,
}

/// The look the spec observes of a master (M6, M12, M13).
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) struct Look {
    pub frame: Frame,
    pub line_pt: f64,
    pub line_pattern: u8,
    pub fill_pattern: u8,
    pub rounding_in: f64,
    pub text_pt: f64,
    /// The words the shape shows on drop.
    pub words: Option<&'static str>,
    /// `HorzAlign`: 0 left, 1 centred, 2 right.
    pub align: u8,
    /// `VerticalAlign`: 0 top, 1 middle, 2 bottom.
    pub valign: u8,
    /// The margins in points: left, right, top, bottom.
    pub margins: [f64; 4],
    pub block: Block,
    /// Whether the text stays level on the page when the shape turns.
    pub level_text: bool,
    /// `ObjType` and `GlueType` on drop (0 for the app deciding).
    pub obj_type: u8,
    pub glue_type: u8,
    /// `ResizeMode`, where the spec reads one.
    pub resize_mode: Option<u8>,
    /// The `Width` and `Height` cells the spec reads, in inches.
    pub cells_in: (f64, f64),
}

/// A master of the family: what its spec records, how it looks, and the cells its menu writes (the name and the value on drop).
#[derive(Debug)]
pub(in crate::stencil) struct Eng {
    pub facts: Facts,
    pub look: Look,
    pub cells: &'static [(&'static str, f64)],
}

/// A cell of a length in points.
fn points(pt: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(pt / 72.0))).with_unit("PT")
}

/// A cell of a plain number.
fn plain(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}

/// A cell of a text.
fn text(t: &str) -> Cell {
    Cell::constant(Value::from_text(t)).with_unit("STR")
}

/// A fixed length of `inches` on the master's paper, which follows the drop scale.
pub(in crate::stencil) fn fixed(inches: f64) -> String {
    if inches == 0.0 { "0".to_owned() } else { figure::mm(inches * MM_PER_INCH) }
}

/// The handle row of the master's "Reposition Text" handle, if it has one.
fn text_handle(facts: &Facts, tips: &[&str]) -> Option<String> {
    let at = tips.iter().position(|tip| *tip == "Reposition Text")?;
    Some(facts.handles.get(at).and_then(|h| h.name).map_or_else(|| format!("Row_{}", at + 1), str::to_owned))
}

/// The `User` row of a value the spec reads (M12): a length in millimetres or inches, a boolean or a number; `None` for a text, which [`finish`] writes as a string.
fn user_value(value: &str) -> Option<UserValue> {
    let value = value.trim();
    if let Some(n) = value.strip_suffix(" mm").and_then(|n| n.trim().parse::<f64>().ok()) {
        return Some(UserValue::Length(if n == 0.0 { E::N(0.0) } else { f(figure::mm(n)) }));
    }
    if let Some(n) = value.strip_suffix(" in").and_then(|n| n.trim().parse::<f64>().ok()) {
        return Some(UserValue::Length(if n == 0.0 { E::N(0.0) } else { f(fixed(n)) }));
    }
    match value {
        "TRUE" => Some(UserValue::Flag(true)),
        "FALSE" => Some(UserValue::Flag(false)),
        _ => value.parse::<f64>().ok().filter(|n| n.is_finite()).map(|n| UserValue::Number(E::N(n))),
    }
}

/// The text block's cells (ours): each cell's name and formula, none for a block that is the whole box. A block the spec places
/// is written as shares of the box, and where the master has a "Reposition Text" handle the block's pin is that handle. A text that stays level on
/// a turned shape has `TxtAngle` `-Angle` ([`finish`]), and a routed line's text sits on its middle ([`routed`]).
fn text_block(eng: &Eng, tips: &[&str]) -> Vec<(&'static str, String)> {
    let handle = text_handle(&eng.facts, tips);
    let (pin_x, pin_y, width, height) = match eng.look.block {
        Block::Whole => return Vec::new(),
        // A block of no size (a figure that shows a mark of its own words) keeps the spec's place, at the least size a word needs.
        Block::Shares(x, y, w, h, wi, hi) => {
            let side = |share: f64, inches: f64, of: &str| {
                if share.abs() > 1e-9 { format!("{of}*{}", number_text(share.abs())) } else { fixed(inches.abs().max(0.25)) }
            };
            (format!("Width*{}", number_text(x)), format!("Height*{}", number_text(y)), side(w, wi, "Width"), side(h, hi, "Height"))
        }
    };
    let (pin_x, pin_y) = match handle {
        Some(row) => (format!("Controls.{row}"), format!("Controls.{row}.Y")),
        None => (pin_x, pin_y),
    };
    vec![
        ("TxtPinX", pin_x),
        ("TxtPinY", pin_y),
        ("TxtWidth", width),
        ("TxtHeight", height),
        ("TxtLocPinX", "TxtWidth*0.5".to_owned()),
        ("TxtLocPinY", "TxtHeight*0.5".to_owned()),
    ]
}

/// Builds the master of `eng` on `shape`: the spec's facts and look, and the figure the words `figure_words` draw.
pub(in crate::stencil) fn finish(eng: &'static Eng, figure_words: &'static str, units: Units, shape: &mut Shape) {
    let look = &eng.look;
    let tips = super::tables::tips(eng.facts.id);
    if look.frame == Frame::Routed {
        routed(eng, shape);
        return;
    }
    let mut pen = Pen::new(&eng.facts);
    if eng.facts.one_d() {
        // A line drops with no fill of its own.
        pen.number("FillPattern", 0.0);
    } else {
        pen.number("FillPattern", f64::from(look.fill_pattern));
    }
    pen.line_points(look.line_pt);
    pen.number("LinePattern", f64::from(look.line_pattern.max(1)));
    if look.rounding_in > 0.0 {
        pen.length("Rounding", fixed(look.rounding_in));
    }
    if look.obj_type != 0 {
        pen.number("ObjType", f64::from(look.obj_type));
    }
    if look.glue_type != 0 {
        pen.number("GlueType", f64::from(look.glue_type));
    }
    if let Some(mode) = look.resize_mode {
        pen.number("ResizeMode", f64::from(mode));
    }
    let mut texts = Vec::new();
    for (name, value) in eng.facts.user {
        match user_value(value) {
            Some(v) => pen.user(name, v),
            None => texts.push((*name, *value)),
        }
    }
    for (name, value) in eng.cells {
        if !eng.facts.user.iter().any(|(n, _)| n == name) {
            pen.user(name, UserValue::Number(E::N(*value)));
        }
    }
    let (wide, high) = look.cells_in;
    let aspect = if high.abs() > 1e-9 { (wide / high).abs() } else { 1.0 };
    // A cell the figure's words read that neither the spec nor the menu gives starts at 0.
    for name in super::kit::cells_read(figure_words) {
        if !eng.facts.user.iter().any(|(n, _)| *n == name) && !eng.cells.iter().any(|(n, _)| *n == name) {
            pen.user(name, UserValue::Number(E::N(0.0)));
        }
    }
    for path in super::kit::paths(figure_words, aspect) {
        pen.path(path);
    }
    pen.text_points(look.text_pt);
    if let Some(words) = look.words {
        pen.words(words);
    }
    for (name, pt) in MARGINS.into_iter().zip(look.margins) {
        pen.set(name, points(pt));
    }
    for (name, formula) in text_block(eng, tips) {
        pen.length(name, formula);
    }
    if look.valign != 1 {
        pen.number("VerticalAlign", f64::from(look.valign));
    }
    if look.level_text {
        pen.set("TxtAngle", Cell::with_formula("-Angle", None));
    }
    figure::apply(pen, shape);
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, value) in texts {
        put(sheet, &CellAddr::in_row("User", None, RowKey::name(name), "Value"), text(value));
    }
    prompts(eng, tips, sheet);
    paragraph(sheet, look.align);
    if look.frame == Frame::Along {
        figure::frame(&eng.facts, units, shape);
    }
}

/// A routed line: the connector the build made keeps its route and figure; the family writes its text, its rows and its protection.
fn routed(eng: &'static Eng, shape: &mut Shape) {
    let look = &eng.look;
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, value) in eng.facts.user {
        let cell = match user_value(value) {
            Some(UserValue::Number(E::N(n))) => plain(n),
            Some(UserValue::Flag(on)) => plain(if on { 1.0 } else { 0.0 }).with_unit("BOOL"),
            Some(UserValue::Length(e)) => Cell::with_formula(&e.text(), None).with_unit("IN"),
            _ => text(value),
        };
        put(sheet, &CellAddr::in_row("User", None, RowKey::name(name), "Value"), cell);
    }
    for lock in eng.facts.locks {
        put(sheet, &CellAddr::direct(lock), plain(1.0));
    }
    put(sheet, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size"), points(look.text_pt));
    for (name, pt) in MARGINS.into_iter().zip(look.margins) {
        put(sheet, &CellAddr::direct(name), points(pt));
    }
    // The text sits on the line's middle, in a block of the spec's size.
    if let Block::Shares(_, _, _, _, wi, hi) = look.block {
        for (name, formula) in [
            ("TxtPinX", "Width*0.5".to_owned()),
            ("TxtPinY", "Height*0.5".to_owned()),
            ("TxtWidth", fixed(wi.abs())),
            ("TxtHeight", fixed(hi.abs())),
            ("TxtLocPinX", "TxtWidth*0.5".to_owned()),
            ("TxtLocPinY", "TxtHeight*0.5".to_owned()),
        ] {
            put(sheet, &CellAddr::direct(name), Cell::with_formula(&formula, None).with_unit("IN"));
        }
    }
    put(sheet, &CellAddr::direct("TxtAngle"), Cell::with_formula("-Angle", None));
    for (name, value) in [("ObjType", look.obj_type), ("GlueType", look.glue_type)] {
        if value != 0 {
            put(sheet, &CellAddr::direct(name), plain(f64::from(value)));
        }
    }
    paragraph(sheet, look.align);
}

/// Writes a cell of a master being built. The names are the builder's own, so the model refuses none.
fn put(sheet: &mut Sheet, addr: &CellAddr, cell: Cell) {
    let written = sheet.set_cell(addr, cell);
    debug_assert!(written.is_ok(), "{written:?}");
}

/// Each control handle's tip (its row's `Prompt`), as the spec reads it (M8).
fn prompts(eng: &Eng, tips: &[&str], sheet: &mut Sheet) {
    for (at, (handle, tip)) in eng.facts.handles.iter().zip(tips).enumerate() {
        let row = handle.name.map_or_else(|| format!("Row_{}", at + 1), str::to_owned);
        put(sheet, &CellAddr::in_row("Control", None, RowKey::name(&row), "Prompt"), text(tip));
    }
}

/// The text's alignment: the first paragraph row's `HorzAlign`.
fn paragraph(sheet: &mut Sheet, align: u8) {
    put(sheet, &CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign"), plain(f64::from(align)));
}
