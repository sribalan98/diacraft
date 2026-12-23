//! **What the wireframe family writes on a master besides its figure**: the observed look of each master (its line, fill, text and text block, spec fields M6, M12 and
//! M13), the state rows of its menu, and the finisher that puts the facts, the look and the drawing on a master's shape.
//!
//! * Our rule, the `.odg` writer's rule for a new group, and the others: a group's own words are its last member's, which holds the text, its size, margins and alignment;
//!   the group sends typing to it (`IsTextEditTarget` 0). Where one of the parts already holds the words, that part is the last.
//! * Our rule, and each spec's M11: a menu row that sets a state writes one `User` cell of the shape (or the Shape Data row it names), the drawing reads that cell,
//!   and the row's tick follows it, so one write is one undo step and redraws the control. A row that heads a run of choices (State, Type, Placeholders) opens them and does nothing itself.
//! * Our rule, and each spec's M10: the Shape Data rows are the spec's, hidden and formatted as observed; the calendar rows list DiaCraft's own seven languages and English
//!   month and day names, English and the observed November 2026 on drop.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RowKey, Shape, Sheet, Text, TextPart, Value};

use super::kit::{self, Kit};
use crate::stencil::family_general::figure::{self, Facts, Member, Pen, UserValue, f};
use crate::stencil::meta::Units;
use crate::stencil::number_text;

const MARGINS: [&str; 4] = ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"];

/// How a master's text block is placed (M6).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::stencil) enum Block {
    /// No text transform of its own: the whole box.
    Whole,
    /// The block in shares of the box: the pin's x and y, the width and the height.
    Shares(f64, f64, f64, f64),
}

/// The words a master shows on drop (M6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::stencil) enum Words {
    None,
    Text(&'static str),
    /// A value the shape works out (a field): the drawing gives its formula.
    Field,
}

/// A row of the master's menu, as the finisher completes it: a flyout item, a separator above it, and the formula its tick follows.
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) struct Menu {
    pub row: &'static str,
    pub flyout: bool,
    pub group: bool,
    pub tick: Option<&'static str>,
}

/// The look the spec observes of a master (M4, M6, M12, M13) and the rows of ours it holds.
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) struct Look {
    pub line_pt: f64,
    /// `LinePattern`: 0 no line, 1 solid.
    pub line_pattern: u8,
    pub fill_pattern: u8,
    /// The corners' rounding, in inches, which the outline's geometry draws.
    pub rounding_in: f64,
    pub text_pt: f64,
    pub words: Words,
    /// `HorzAlign`: 0 left, 1 centred, 2 right.
    pub align: u8,
    /// `VerticalAlign`: 0 top, 1 middle, 2 bottom.
    pub valign: u8,
    /// The margins in points: left, right, top, bottom.
    pub margins: [f64; 4],
    pub block: Block,
    pub lock_text_edit: bool,
    /// `ObjType` on drop (0 for the app deciding).
    pub obj_type: u8,
    /// `GlueType` on drop (0 for the default).
    pub glue_type: u8,
    /// `User.msvStructureType`: a container or a list.
    pub structure: Option<&'static str>,
    /// The words the members hold on drop, as the spec lists them (a placeholder of DiaCraft's own where the reference has a sentence, `FIELD` for a value worked out).
    pub texts: &'static [&'static str],
    pub menu: &'static [Menu],
    /// The `User` rows of ours that the menu writes and the drawing reads, with their values on drop.
    pub users: &'static [(&'static str, f64)],
    /// The Shape Data rows the spec observes hidden.
    pub hidden_rows: &'static [&'static str],
    /// The Shape Data rows' formats, where the spec gives one.
    pub formats: &'static [(&'static str, &'static str)],
}

/// A master of the family: what its spec records and how it looks.
#[derive(Debug)]
pub(in crate::stencil) struct Wf {
    pub facts: Facts,
    pub look: Look,
}

/// One field of a member's text: its formula, the text it shows on drop, and whether a line break follows it.
#[derive(Clone, Debug)]
pub(in crate::stencil) struct FieldPart {
    pub formula: String,
    pub shown: String,
    pub line_after: bool,
    /// The field's picture (`@` for a text as it is).
    pub format: &'static str,
    /// Characters that follow the field in the text.
    pub after: &'static str,
}

/// A drawing function of a stencil: it writes the figure of a master into the kit.
pub(in crate::stencil) type Draw = fn(&Wf, &mut Kit);

impl Wf {
    /// The master's id after its stencil's (`button` of `wireframe-web-controls.button`).
    pub(in crate::stencil) fn kind(&self) -> &'static str {
        self.facts.id.split_once('.').map_or(self.facts.id, |(_, rest)| rest)
    }

    /// Whether the master is one of the mobile stencils'.
    pub(in crate::stencil) fn mobile(&self) -> bool {
        self.facts.id.starts_with("wireframe-mobile-")
    }

    /// The master's width and height on drop, in inches.
    pub(in crate::stencil) fn size(&self) -> (f64, f64) {
        self.facts.metric_inches()
    }

    /// The text the spec lists for the member `at` (from 0), if any.
    pub(in crate::stencil) fn text(&self, at: usize) -> Option<&'static str> {
        self.look.texts.get(at).copied().filter(|t| *t != "FIELD")
    }
}

/// A cell of a length in points.
fn points(pt: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(pt / 72.0))).with_unit("PT")
}

/// A cell of a plain number.
pub(in crate::stencil) fn plain(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}

/// A cell of a text.
pub(in crate::stencil) fn text(t: &str) -> Cell {
    Cell::constant(Value::from_text(t)).with_unit("STR")
}

/// **Block place** (ours, M6 records the pin and the size of a block, not where the pin stands in it): a block whose middle at the pin would start left of the box stands with its left
/// edge at the pin (a notification's message, flush left); any other is centred on its pin.
fn left_anchored(x: f64, w: f64) -> bool {
    x - w / 2.0 < 0.0
}

/// The text block's cells of a block the spec places.
fn text_block(look: &Look) -> Vec<(&'static str, String)> {
    match look.block {
        Block::Whole => Vec::new(),
        Block::Shares(x, y, w, h) => vec![
            ("TxtPinX", format!("Width*{}", number_text(x))),
            ("TxtPinY", format!("Height*{}", number_text(y))),
            ("TxtWidth", format!("Width*{}", number_text(w))),
            ("TxtHeight", format!("Height*{}", number_text(h))),
            ("TxtLocPinX", if left_anchored(x, w) { "0".to_owned() } else { "TxtWidth*0.5".to_owned() }),
            ("TxtLocPinY", "TxtHeight*0.5".to_owned()),
        ],
    }
}

/// The member that holds a group's words, over the group's whole box (or the block the spec places).
fn text_member(look: &Look, words: &'static str) -> Member {
    let mut member = kit::label("Text", kit::WHOLE, words, look.text_pt);
    for (name, pt) in MARGINS.into_iter().zip(look.margins) {
        member = member.cell(name, points(pt));
    }
    if let Block::Shares(x, y, w, h) = look.block {
        let across = if left_anchored(x, w) { kit::Span::S(x, x + w) } else { kit::Span::S(x - w / 2.0, x + w / 2.0) };
        member.frame = Some(kit::frame(across, kit::Span::S(y - h / 2.0, y + h / 2.0)));
    }
    member
}

/// Builds the master of `wf` on `shape`: the spec's facts and look, and the figure `draw` makes.
pub(in crate::stencil) fn finish(wf: &'static Wf, draw: Draw, units: Units, shape: &mut Shape) {
    let look = &wf.look;
    let mut pen = Pen::new(&wf.facts);
    let one_d = wf.facts.one_d();
    pen.line_points(look.line_pt);
    set_outline_line(&mut pen, look, one_d);
    set_fill(&mut pen, look, one_d);
    set_look(&mut pen, look);
    let mut kit = Kit::new(pen, wf);
    draw(wf, &mut kit);
    let Kit { mut pen, mut styles, mut fields, mut spacing, bullet, .. } = kit;
    let group = arrange_members(&mut pen, look, &mut styles, &mut fields, &mut spacing);
    figure::apply(pen, shape);
    for (at, style) in styles {
        if let Some(child) = shape.children.get_mut(at) {
            kit::style_text(Arc::make_mut(&mut Arc::make_mut(child).sheet), style);
        }
    }
    for (at, formula) in spacing {
        if let Some(child) = shape.children.get_mut(at) {
            let sheet = Arc::make_mut(&mut Arc::make_mut(child).sheet);
            put(sheet, &CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "SpLine"), Cell::with_formula(formula, None).with_unit("IN"));
        }
    }
    for (at, parts) in fields {
        if let Some(child) = shape.children.get_mut(at) {
            fields_text(Arc::make_mut(child), &parts);
        }
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    if bullet {
        put(sheet, &CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "Bullet"), plain(1.0));
    }
    if !group {
        // A hyperlink's words are underlined in the link colour.
        let base = if wf.kind().contains("hyperlink") { kit::Style::LINK } else { kit::Style::TEXT };
        kit::style_text(sheet, kit::Style { align: look.align, valign: look.valign, ..base });
    }
    if let Some(kind) = look.structure {
        put(sheet, &CellAddr::in_row("User", None, RowKey::name("msvStructureType"), "Value"), text(kind));
    }
    prompts(wf, sheet);
    menu(look, sheet);
    data(look, sheet);
    let _ = units;
}

/// Sets the outline's line pattern: an outline that fills is drawn with the wireframe's line where the observation reads none.
fn set_outline_line(pen: &mut Pen, look: &Look, one_d: bool) {
    // An outline that fills (a bar, a menu, an icon) is drawn with the wireframe's line where the observation reads none, so that it shows; words alone (no fill, no line)
    // keep no line.
    let lined = look.line_pattern != 0 || (look.fill_pattern != 0 && !one_d);
    pen.number("LinePattern", if lined { 1.0 } else { 0.0 });
}

/// Sets the fill pattern and the wireframe's colours: a line drops with no fill, and a gradient fill is written solid.
fn set_fill(pen: &mut Pen, look: &Look, one_d: bool) {
    // A line drops with no fill of its own; a fill read as a gradient (25 to 40) is written solid, which every picture draws.
    let fill = match look.fill_pattern {
        0 => 0.0,
        n if n >= 25 => 1.0,
        n => f64::from(n),
    };
    pen.number("FillPattern", if one_d { 0.0 } else { fill });
    pen.set("LineColor", Cell::with_formula(kit::LINE, None));
    pen.set("FillForegnd", Cell::with_formula(kit::PAPER, None));
}

/// Sets the observed look's cells: its object type, text lock and state rows.
fn set_look(pen: &mut Pen, look: &Look) {
    // An observed rounding is drawn in the outline's own geometry (a tile draws no `Rounding` cell): see the drawing functions.
    if look.obj_type != 0 {
        pen.number("ObjType", f64::from(look.obj_type));
    }
    if look.glue_type != 0 {
        pen.number("GlueType", f64::from(look.glue_type));
    }
    if look.lock_text_edit {
        pen.number("LockTextEdit", 1.0);
    }
    for (name, value) in look.users {
        pen.user(name, UserValue::Number(figure::E::N(*value)));
    }
}

/// Draws a group's members over its figure, gives the group its words member last, or gives a plain shape its text.
fn arrange_members(
    pen: &mut Pen,
    look: &Look,
    styles: &mut Vec<(usize, kit::Style)>,
    fields: &mut [(usize, Vec<FieldPart>)],
    spacing: &mut [(usize, &'static str)],
) -> bool {
    let group = !pen.members.is_empty();
    // A group's members draw over its own figure, which a group draws over them otherwise (`DisplayMode` 1).
    if group && !pen.paths.is_empty() {
        pen.members_over();
    }
    if group {
        if let Words::Text(words) = look.words
            && !pen.members.iter().any(|m| m.text == Some(words))
        {
            pen.member(text_member(look, words));
            styles.push((pen.members.len() - 1, kit::Style { align: look.align, ..kit::Style::TEXT }));
        }
        // The part that holds the group's words is its last.
        if let Words::Text(words) = look.words
            && let Some(at) = pen.members.iter().rposition(|m| m.text == Some(words))
        {
            let last = pen.members.len() - 1;
            if at != last {
                let member = pen.members.remove(at);
                pen.members.push(member);
                let remap = |i: usize| {
                    if i == at {
                        last
                    } else if i > at {
                        i - 1
                    } else {
                        i
                    }
                };
                for (i, _) in styles.iter_mut() {
                    *i = remap(*i);
                }
                for (i, _) in fields.iter_mut() {
                    *i = remap(*i);
                }
                for (i, _) in spacing.iter_mut() {
                    *i = remap(*i);
                }
            }
        }
        pen.number("IsTextEditTarget", 0.0);
    } else {
        pen.text_points(look.text_pt);
        if let Words::Text(words) = look.words {
            pen.words(words);
        }
        for (name, pt) in MARGINS.into_iter().zip(look.margins) {
            pen.set(name, points(pt));
        }
        for (name, formula) in text_block(look) {
            pen.length(name, formula);
        }
    }
    group
}

/// Writes a cell of a master being built. The names are the builder's own, so the model refuses none; a write it does refuse (a row a drawing
/// deleted) is reported and leaves the sheet as it was, never taking the build down.
pub(in crate::stencil) fn put(sheet: &mut Sheet, addr: &CellAddr, cell: Cell) {
    if let Err(why) = sheet.set_cell(addr, cell) {
        log::warn!("a wireframe master's cell at {addr:?} was refused: {why}");
    }
}

/// Each control handle's tip (its row's `Prompt`), as the spec reads it (M8).
fn prompts(wf: &Wf, sheet: &mut Sheet) {
    let tips = super::tables::tips(wf.facts.id);
    for (at, (handle, tip)) in wf.facts.handles.iter().zip(tips).enumerate() {
        if tip.is_empty() {
            continue;
        }
        let row = handle.name.map_or_else(|| format!("Row_{}", at + 1), str::to_owned);
        put(sheet, &CellAddr::in_row("Control", None, RowKey::name(&row), "Prompt"), text(tip));
    }
}

/// The menu rows' flyout items, separators and ticks, which the catalogue's rows do not hold.
fn menu(look: &Look, sheet: &mut Sheet) {
    let flag = || plain(1.0).with_unit("BOOL");
    for row in look.menu {
        let at = |cell: &str| CellAddr::in_row("Actions", None, RowKey::name(row.row), cell);
        if row.flyout {
            put(sheet, &at("FlyoutChild"), flag());
        }
        if row.group {
            put(sheet, &at("BeginGroup"), flag());
        }
        if let Some(tick) = row.tick {
            put(sheet, &at("Checked"), Cell::with_formula(tick, None).with_unit("BOOL"));
        }
    }
}

/// The Shape Data rows the spec observes hidden, and their formats.
fn data(look: &Look, sheet: &mut Sheet) {
    for row in look.hidden_rows {
        put(sheet, &CellAddr::in_row("Property", None, RowKey::name(row), "Invisible"), plain(1.0).with_unit("BOOL"));
    }
    for (row, format) in look.formats {
        put(sheet, &CellAddr::in_row("Property", None, RowKey::name(row), "Format"), text(format));
    }
}

/// Gives `shape` a text of fields, each reading its formula, and the `Field` section that holds them.
fn fields_text(shape: &mut Shape, parts: &[FieldPart]) {
    let mut text_parts = Vec::with_capacity(parts.len() * 2);
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (ix, part) in parts.iter().enumerate() {
        let ix32 = u32::try_from(ix).unwrap_or(0);
        text_parts.push(TextPart::Fld { ix: ix32, text: Arc::from(part.shown.as_str()) });
        if !part.after.is_empty() {
            text_parts.push(TextPart::Chars(Arc::from(part.after)));
        }
        if part.line_after {
            text_parts.push(TextPart::Chars(Arc::from("\n")));
        }
        let at = |cell: &str| CellAddr::in_row("Field", None, RowKey::Ix(ix32), cell);
        put(sheet, &at("Value"), Cell::with_formula(&part.formula, Some(Value::from_text(&part.shown))).with_unit("STR"));
        put(sheet, &at("Format"), text(part.format));
        put(sheet, &at("Type"), plain(0.0));
    }
    shape.text = Some(Arc::new(Text { parts: text_parts, ..Text::default() }));
}

/// A `User` row of a formula the drawing reads (a count of parts worked out from a Shape Data row).
pub(in crate::stencil) fn user_formula(pen: &mut Pen, name: &'static str, formula: impl Into<String>) {
    pen.user(name, UserValue::Number(f(formula)));
}
