//! What the system, program and website family writes on a master besides its figure: the observed look of each master (spec fields M6, M12 and M13)
//! and the finisher that puts the facts, the look and the drawing on its shape.
//!
//! The rules are (M5: the Along, Level, Upright and Routed frames, [`Frame`]), (a placed
//! block's pin is the "Reposition Text" handle where the master has one, so a drag of it moves the text); and the hyperlink on drop
//! are on their items.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RowKey, Shape, Sheet, Value};

use super::kit::rect;
use crate::stencil::MASTER_SHAPE_ID;
use crate::stencil::family_general::figure::{self, E, Facts, Member, Pen, UserValue, f, own_inches};
use crate::stencil::group_master::{Factor, drop_factor};
use crate::stencil::meta::{Units, exact_length};
use crate::stencil::number_text;

const MM_PER_INCH: f64 = 25.4;

const MARGINS: [&str; 4] = ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"];

/// How a master's text block is placed (M6).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::stencil) enum Block {
    /// No text transform of its own: the whole box.
    Whole,
    /// A two-dimensional master's block, in shares of the box: the pin's x and y, the width and the height.
    Shares(f64, f64, f64, f64),
    /// A one-dimensional master's block in inches of the line's own frame: the width, the height, the pin's x and y.
    Inches(f64, f64, f64, f64),
}

/// How a master is framed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::stencil) enum Frame {
    /// A two-dimensional shape.
    Box,
    /// Along the line: the width is the length and the angle the line's.
    Along,
    /// Level: the width and the height are the end's place from the begin.
    Level,
    /// A box of its own turned a quarter.
    Upright,
    /// DiaCraft's routed connector.
    Routed,
}

/// The look the spec observes of a master (M6, M12, M13).
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) struct Look {
    pub frame: Frame,
    pub line_pt: f64,
    /// `LinePattern`: 0 no line, 1 solid, the others dashes and dots.
    pub line_pattern: u8,
    /// The line ends' numbers at the begin and the end (the descriptor's look writes them; the tests hold it to these).
    #[cfg_attr(not(test), expect(dead_code, reason = "a transcription the tests hold the descriptors' line ends to"))]
    pub begin: u8,
    #[cfg_attr(not(test), expect(dead_code, reason = "a transcription the tests hold the descriptors' line ends to"))]
    pub end: u8,
    pub fill_pattern: u8,
    /// The corners' rounding, in inches.
    pub rounding_in: f64,
    pub text_pt: f64,
    /// The words the shape shows on drop.
    pub words: Option<&'static str>,
    /// `HorzAlign`: 0 left, 1 centred, 2 right.
    pub align: u8,
    /// The margins in points: left, right, top, bottom.
    pub margins: [f64; 4],
    pub block: Block,
    /// `ObjType` on drop (0 for the app deciding).
    pub obj_type: u8,
    /// `GlueType` (0 for the default).
    pub glue_type: u8,
    /// Whether the master holds a hyperlink on drop.
    pub hyperlink: bool,
    pub lock_text_edit: bool,
    /// The `Width` and `Height` cells the spec reads, in inches: the box of a two-dimensional master, and of a one-dimensional one what its frame holds.
    pub cells_in: (f64, f64),
}

/// A master of the family: what its spec records and how it looks.
#[derive(Debug)]
pub(in crate::stencil) struct Sys {
    pub facts: Facts,
    pub look: Look,
}

/// A drawing function of a stencil: it writes the figure of a master into the pen.
pub(in crate::stencil) type Draw = fn(&Sys, &mut Pen);

impl Sys {
    pub(in crate::stencil) fn one_d(&self) -> bool {
        self.facts.one_d()
    }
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
        _ => value.parse::<f64>().ok().map(|n| UserValue::Number(E::N(n))),
    }
}

/// The text block's cells: each cell's name and formula, none for a block that is the whole box.
fn text_block(sys: &Sys, tips: &[&str]) -> Vec<(&'static str, String)> {
    let handle = text_handle(&sys.facts, tips);
    let mut hang = "TxtHeight*0.5".to_owned();
    let mut left = "TxtWidth*0.5".to_owned();
    let (pin_x, pin_y, width, height) = match (sys.look.block, &handle) {
        (Block::Whole, None) => return Vec::new(),
        // A name under a picture (the devices, the range label): the block hangs from the handle, as wide as the shape or an inch.
        (Block::Whole, Some(_)) => {
            hang = "TxtHeight".to_owned();
            (String::new(), String::new(), format!("MAX(Width,{})", fixed(1.0)), fixed(0.25))
        }
        // A site map node's name stands to the right of its icon: the block's left edge stays where the spec puts it, and the block grows to the name's width.
        (Block::Shares(x, y, w, h), _) if sys.facts.id.starts_with("web-site-map.") => {
            left = format!("Width*{}", number_text(w / 2.0));
            (
                format!("Width*{}", number_text(x)),
                format!("Height*{}", number_text(y)),
                format!("MAX(Width*{},TEXTWIDTH(TheText))", number_text(w)),
                format!("Height*{}", number_text(h)),
            )
        }
        (Block::Shares(x, y, w, h), _) => (
            format!("Width*{}", number_text(x)),
            format!("Height*{}", number_text(y)),
            format!("Width*{}", number_text(w)),
            format!("Height*{}", number_text(h)),
        ),
        (Block::Inches(w, h, x, y), _) => (own_inches(x).text(), own_inches(y).text(), fixed(w), fixed(h)),
    };
    let (pin_x, pin_y) = match handle {
        Some(row) => (format!("Controls.{row}"), format!("Controls.{row}.Y")),
        None => (pin_x, pin_y),
    };
    vec![("TxtPinX", pin_x), ("TxtPinY", pin_y), ("TxtWidth", width), ("TxtHeight", height), ("TxtLocPinX", left), ("TxtLocPinY", hang)]
}

/// Our rule, the `.odg` writer's rule for a new group: a group's words are its last member's, which draws nothing and holds the text, its size, margins and block; the
/// group sends typing to it (`IsTextEditTarget` 0).
fn text_member(sys: &Sys, block: &[(&'static str, String)]) -> Member {
    let look = &sys.look;
    let mut member = Member::new("Text", vec![rect(0.0, 0.0, 1.0, 1.0).open().unlined()]);
    member.text = look.words;
    member.text_height = Some(look.text_pt / 72.0);
    for (name, pt) in MARGINS.into_iter().zip(look.margins) {
        member = member.cell(name, points(pt));
    }
    for (name, formula) in block {
        // A member reads the group's handles, and a fixed length follows the group's drop scale (the member has none of its own).
        let formula = formula
            .replace("Controls.", &format!("Sheet.{MASTER_SHAPE_ID}!Controls."))
            .replace(drop_factor(Factor::Shape), drop_factor(Factor::Group));
        member = member.cell(name, Cell::with_formula(&formula, None).with_unit("IN"));
    }
    member
}

/// Builds the master of `sys` on `shape`: the spec's facts and look, and the figure `draw` makes.
pub(in crate::stencil) fn finish(sys: &'static Sys, draw: Draw, units: Units, shape: &mut Shape) {
    let look = &sys.look;
    // The routed connector is DiaCraft's own: it keeps the figure and the frame the connector tool gives it.
    if look.frame == Frame::Routed {
        return;
    }
    let mut pen = Pen::new(&sys.facts);
    let tips = super::tables::tips(sys.facts.id);
    if !sys.one_d() {
        pen.line_points(look.line_pt);
        pen.number("LinePattern", f64::from(look.line_pattern));
        pen.number("FillPattern", f64::from(look.fill_pattern));
    } else {
        // A line drops with no fill of its own.
        pen.number("FillPattern", 0.0);
    }
    if look.rounding_in > 0.0 {
        pen.length("Rounding", fixed(look.rounding_in));
    }
    if look.obj_type != 0 {
        pen.number("ObjType", f64::from(look.obj_type));
    }
    if look.glue_type != 0 {
        pen.number("GlueType", f64::from(look.glue_type));
    }
    if look.lock_text_edit {
        pen.number("LockTextEdit", 1.0);
    }
    let mut texts = Vec::new();
    for (name, value) in sys.facts.user {
        // The reference's description text is not copied.
        if *name == "visDescription" {
            continue;
        }
        match user_value(value) {
            Some(v) => pen.user(name, v),
            None => texts.push((*name, *value)),
        }
    }
    let block = text_block(sys, tips);
    draw(sys, &mut pen);
    let group = !pen.members.is_empty();
    // A group's members draw over its own figure, which a group draws over them otherwise (`DisplayMode` 1).
    if group && !pen.paths.is_empty() {
        pen.members_over();
    }
    if group {
        pen.member(text_member(sys, &block));
        pen.number("IsTextEditTarget", 0.0);
    } else {
        pen.text_points(look.text_pt);
        if let Some(words) = look.words {
            pen.words(words);
        }
        for (name, pt) in MARGINS.into_iter().zip(look.margins) {
            pen.set(name, points(pt));
        }
        for (name, formula) in block {
            pen.length(name, formula);
        }
    }
    figure::apply(pen, shape);
    if group && let Some(last) = shape.children.len().checked_sub(1).and_then(|at| shape.children.get_mut(at)) {
        paragraph(Arc::make_mut(&mut Arc::make_mut(last).sheet), look.align);
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, value) in texts {
        put(sheet, &CellAddr::in_row("User", None, RowKey::name(name), "Value"), text(value));
    }
    prompts(sys, tips, sheet);
    if !group {
        paragraph(sheet, look.align);
    }
    menu(sys, sheet);
    if look.hyperlink {
        link(sheet);
    }
    match look.frame {
        Frame::Along => figure::frame(&sys.facts, units, shape),
        Frame::Level => level(sys, shape),
        Frame::Upright => upright(sys, shape),
        Frame::Box | Frame::Routed => {}
    }
}

/// Writes a cell of a master being built. The names are the builder's own, so the model refuses none.
fn put(sheet: &mut Sheet, addr: &CellAddr, cell: Cell) {
    let written = sheet.set_cell(addr, cell);
    debug_assert!(written.is_ok(), "{written:?}");
}

/// Each control handle's tip (its row's `Prompt`), as the spec reads it (M8).
fn prompts(sys: &Sys, tips: &[&str], sheet: &mut Sheet) {
    for (at, (handle, tip)) in sys.facts.handles.iter().zip(tips).enumerate() {
        let row = handle.name.map_or_else(|| format!("Row_{}", at + 1), str::to_owned);
        put(sheet, &CellAddr::in_row("Control", None, RowKey::name(&row), "Prompt"), text(tip));
    }
}

/// The text's alignment: the first paragraph row's `HorzAlign`.
fn paragraph(sheet: &mut Sheet, align: u8) {
    put(sheet, &CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign"), plain(f64::from(align)));
}

/// The menu rows' groups (a separator above a row) and the site map feature's tag, which the catalogue's rows do not hold.
fn menu(sys: &Sys, sheet: &mut Sheet) {
    for (at, act) in sys.facts.actions.iter().enumerate() {
        let row = format!("Row_{}", at + 1);
        if act.separator {
            put(sheet, &CellAddr::in_row("Actions", None, RowKey::name(&row), "BeginGroup"), plain(1.0).with_unit("BOOL"));
        }
    }
    for row in super::site_map::draw::tagged(sys.facts.id) {
        put(sheet, &CellAddr::in_row("Actions", None, RowKey::name(row), "TagName"), text(super::site_map::draw::TAG));
    }
}

/// The hyperlink a node holds on drop: one row with no address (ours): a master that holds a hyperlink on drop
/// holds one `Hyperlink` row, `Row_1`, with no address, which a file's address replaces.
fn link(sheet: &mut Sheet) {
    for cell in ["Description", "Address", "SubAddress"] {
        put(sheet, &CellAddr::in_row("Hyperlink", None, RowKey::name("Row_1"), cell), text(""));
    }
}

/// The ends of a one-dimensional master in inches: the spec's vector.
fn ends(sys: &Sys) -> (f64, f64) {
    sys.facts.vector_mm.map_or((sys.look.cells_in.0, 0.0), |(x, y)| (x / MM_PER_INCH, y / MM_PER_INCH))
}

/// The begin and end cells of a one-dimensional master, every digit kept.
fn put_ends(sheet: &mut Sheet, (x, y): (f64, f64)) {
    for (name, value) in [("BeginX", 0.0), ("BeginY", 0.0), ("EndX", x), ("EndY", y)] {
        put(sheet, &CellAddr::direct(name), exact_length(value));
    }
}

/// A **Level** frame: the width and the height are the end's place from the begin.
fn level(sys: &Sys, shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    put_ends(sheet, ends(sys));
    for (name, formula) in [
        ("PinX", "GUARD((BeginX+EndX)/2)"),
        ("PinY", "GUARD((BeginY+EndY)/2)"),
        ("Width", "GUARD(EndX-BeginX)"),
        ("Height", "GUARD(EndY-BeginY)"),
        ("LocPinX", "Width*0.5"),
        ("LocPinY", "Height*0.5"),
    ] {
        put(sheet, &CellAddr::direct(name), Cell::with_formula(formula, None).with_unit("IN"));
    }
    put(sheet, &CellAddr::direct("Angle"), plain(0.0));
}

/// An **Upright** frame: a box of the size the spec reads, about the middle of the ends, turned a quarter.
fn upright(sys: &Sys, shape: &mut Shape) {
    let (width, height) = sys.look.cells_in;
    let sheet = Arc::make_mut(&mut shape.sheet);
    put_ends(sheet, ends(sys));
    for (name, formula) in [
        ("PinX", "GUARD((BeginX+EndX)/2)".to_owned()),
        ("PinY", "GUARD((BeginY+EndY)/2)".to_owned()),
        ("Width", fixed(width)),
        ("Height", fixed(height)),
        ("LocPinX", "Width*0.5".to_owned()),
        ("LocPinY", "Height*0.5".to_owned()),
    ] {
        put(sheet, &CellAddr::direct(name), Cell::with_formula(&formula, None).with_unit("IN"));
    }
    put(sheet, &CellAddr::direct("Angle"), plain(std::f64::consts::FRAC_PI_2));
    // The text reads across the page.
    put(sheet, &CellAddr::direct("TxtAngle"), plain(-std::f64::consts::FRAC_PI_2));
}
