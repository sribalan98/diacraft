//! The finisher of the Drawing Aids stencils: what a master's shape holds besides what the generic build gives it. A master is drawn on
//! the General batch's pen (`family_general::figure`) with its geometry, its connection points and control handles (M7, M8), its locks (M9) and its
//! members, the figure written from the spec's words (M18). A group's words (M6) stand on its last member, which typing
//! goes to (`IsTextEditTarget` 0): one the drawing names, else one of our own over the box that paints nothing. It takes M6's text size and
//! alignment, copies no placeholder sentence and may show fields. The line weight and pattern and the fill pattern (M13) are the
//! master's own cells and the colours the theme's; a one-dimensional master paints no fill, and an arrowhead is drawn in the figure, not as a line
//! end. A hidden Shape Data row (M10) holds `Invisible` 1. A row of a submenu (M11) holds `FlyoutChild` 1, and one under a
//! separator `BeginGroup` 1.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Row, RowKey, Rows, Section, SectionKey, Shape, ShapeType, Value};

use super::Draw;
use super::spec::{Extra, Words};
use crate::stencil::dress::FieldText;
use crate::stencil::family_general::figure::{self, Facts, Member, Path, Pen};
use crate::stencil::{MASTER_SHAPE_ID, MasterSpec, Units, number_text};

/// What a drawing function writes: the General batch's pen, and which member takes the words typed on the group.
pub(super) struct Figure {
    pub pen: Pen,
    /// The place of the member that takes the words, among the members; `None` gives the group a member of its own for them.
    pub text_member: Option<usize>,
    /// The line weight in points and the line pattern, where the drawing's own look differs from what the spec records (M18 over M13).
    pub line: Option<(f64, u8)>,
    /// The fill pattern, where the drawing's own look differs from what the spec records.
    pub fill_pattern: Option<u8>,
    /// The drawing writes the line ends itself.
    pub own_arrows: bool,
    /// Members that show fields: the place of the member and its fields.
    pub member_fields: Vec<(usize, &'static [FieldText])>,
    /// Cells of the master's top shape the drawing writes after the style (a fill colour of its own).
    pub cells: Vec<(&'static str, Cell)>,
    /// Shape Data values that differ from the dress's for this build (a unit variant's default).
    pub props: Vec<(&'static str, &'static str)>,
}

impl Figure {
    pub(super) fn new(facts: &'static Facts) -> Figure {
        Figure {
            pen: Pen::new(facts),
            text_member: None,
            line: None,
            fill_pattern: None,
            own_arrows: false,
            member_fields: Vec::new(),
            cells: Vec::new(),
            props: Vec::new(),
        }
    }

    /// Adds a member, which takes the words typed on the group.
    pub(super) fn text_member(&mut self, member: Member) {
        self.text_member = Some(self.pen.members.len());
        self.pen.member(member);
    }

    /// Adds a member that shows `fields`, which takes the words typed on the group.
    pub(super) fn field_member(&mut self, member: Member, fields: &'static [FieldText]) {
        self.member_fields.push((self.pen.members.len(), fields));
        self.text_member(member);
    }

    /// Adds a member that shows `fields` and is not the one typing reaches.
    pub(super) fn field_member_beside(&mut self, member: Member, fields: &'static [FieldText]) {
        self.member_fields.push((self.pen.members.len(), fields));
        self.pen.member(member);
    }

    /// A cell of the top shape, written after the style.
    pub(super) fn cell(&mut self, name: &'static str, cell: Cell) {
        self.cells.push((name, cell));
    }
}

/// A cell holding a number with no unit.
pub(super) fn number(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}

/// A length in inches shown in points (a line weight, a text size).
pub(super) fn points(pt: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(pt / 72.0))).with_unit("PT")
}

/// A formula cell with no cached value: the build works it out.
pub(super) fn formula(text: &str) -> Cell {
    Cell::with_formula(text, None)
}

/// Writes a cell of a master being built: the names are the builder's own, so the model refuses none.
pub(super) fn put(shape: &mut Shape, addr: &CellAddr, cell: Cell) {
    let written = Arc::make_mut(&mut shape.sheet).set_cell(addr, cell);
    debug_assert!(written.is_ok(), "{written:?}");
}

/// The words a master shows, as the spec says them: a placeholder sentence is left out, and fields are the drawing's.
fn words_of(words: Words) -> Option<&'static str> {
    match words {
        Words::Plain(text) => Some(text),
        Words::None | Words::Field(..) | Words::Hint => None,
    }
}

/// A member over the whole box of the group that paints nothing and holds the group's words.
pub(super) fn words_member(name: &'static str) -> Member {
    let mut path = Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
    path.fill = false;
    path.stroke = false;
    Member::new(name, vec![path])
}

/// Puts the member that takes the words last, so that it is on top and is the one typing reaches, and gives it the group's words.
fn words_last(fig: &mut Figure, extra: &Extra) {
    let at = match fig.text_member {
        Some(at) if at < fig.pen.members.len() => at,
        _ => {
            fig.pen.member(words_member("Text"));
            fig.pen.members.len() - 1
        }
    };
    let last = fig.pen.members.len() - 1;
    if at != last {
        let member = fig.pen.members.remove(at);
        fig.pen.members.push(member);
        for (place, _) in &mut fig.member_fields {
            if *place == at {
                *place = last;
            } else if *place > at {
                *place -= 1;
            }
        }
    }
    let shows_fields = fig.member_fields.iter().any(|(place, _)| *place == last);
    if let Some(member) = fig.pen.members.last_mut()
        && member.text.is_none()
        && !shows_fields
    {
        member.text = words_of(extra.words);
    }
    fig.text_member = Some(last);
}

/// Draws the master and gives it what the spec records besides its figure.
pub(super) fn finish(spec: &MasterSpec, facts: &'static Facts, extra: &'static Extra, draw: Draw, units: Units, shape: &mut Shape) {
    let mut fig = Figure::new(facts);
    draw(spec, facts, extra, units, &mut fig);
    if fig.pen.members.is_empty() {
        // A master whose text the dress gives (fields) keeps it.
        if shape.text.is_none()
            && let Some(words) = words_of(extra.words)
        {
            fig.pen.words(words);
        }
    } else {
        words_last(&mut fig, extra);
    }
    if extra.text_locked {
        fig.pen.number("LockTextEdit", 1.0);
    }
    // The menu's toggles a shape cell reads: Hide Text, Hide Control Handles, Hide Handle/Text.
    let toggles = |name: &str| spec.catalog().is_some_and(|c| c.user.iter().any(|row| row.name == name));
    if toggles("HideText") || toggles("HideHandleText") {
        fig.cell("HideText", formula(if toggles("HideText") { "User.HideText" } else { "User.HideHandleText" }).with_unit("BOOL"));
    }
    if toggles("HideHandles") || toggles("HideHandleText") {
        fig.cell("NoCtlHandles", formula(if toggles("HideHandles") { "User.HideHandles" } else { "User.HideHandleText" }));
    }
    let line = fig.line;
    let fill = fig.fill_pattern;
    let own_arrows = fig.own_arrows;
    let member_fields = std::mem::take(&mut fig.member_fields);
    let cells = std::mem::take(&mut fig.cells);
    let props = std::mem::take(&mut fig.props);
    let catalogue = take_user_rows(shape);
    figure::apply(fig.pen, shape);
    one_user_section(shape, catalogue);
    figure::frame(facts, units, shape);
    style(extra, own_arrows, line, fill, shape);
    for (name, cell) in cells {
        put(shape, &CellAddr::direct(name), cell);
    }
    for (row, text) in props {
        put(shape, &CellAddr::in_row("Property", None, RowKey::name(row), "Value"), Cell::constant(Value::from_text(text)).with_unit("STR"));
    }
    let group = shape.kind == ShapeType::Group && !shape.children.is_empty();
    if group {
        put(shape, &CellAddr::direct("IsTextEditTarget"), number(0.0));
        for (place, fields) in member_fields {
            if let Some(member) = shape.children.get_mut(place) {
                give_fields(Arc::make_mut(member), fields);
            }
        }
        let last = shape.children.len() - 1;
        if let Some(member) = shape.children.get_mut(last) {
            text_format(extra, Arc::make_mut(member));
        }
    } else {
        text_format(extra, shape);
    }
    if matches!(extra.obj, 1 | 2 | 4 | 12) {
        put(shape, &CellAddr::direct("ObjType"), number(f64::from(extra.obj)));
    }
    if extra.glue != 0 {
        put(shape, &CellAddr::direct("GlueType"), number(f64::from(extra.glue)));
    }
    hide_data(extra, shape);
    menu_flags(extra, shape);
    debug_assert_eq!(shape.id, MASTER_SHAPE_ID);
}

/// The rows of the catalogue's `User` section (the cells a menu row writes), taken off the sheet: the pen adds its own rows as a section, and [`one_user_section`] puts both in one.
fn take_user_rows(shape: &mut Shape) -> Vec<Arc<Row>> {
    let sheet = Arc::make_mut(&mut shape.sheet);
    let rows: Vec<Arc<Row>> =
        sheet.sections.iter().filter(|s| s.name.as_str() == "User" && s.ix.is_none()).flat_map(|s| s.rows.iter().cloned()).collect();
    sheet.remove_sections(|s| s.name.as_str() == "User" && s.ix.is_none());
    rows
}

/// Keeps one `User` section, which a formula reads: the catalogue's rows first, then the pen's.
fn one_user_section(shape: &mut Shape, catalogue: Vec<Arc<Row>>) {
    if catalogue.is_empty() {
        return;
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    let pen: Vec<Arc<Row>> =
        sheet.sections.iter().filter(|s| s.name.as_str() == "User" && s.ix.is_none()).flat_map(|s| s.rows.iter().cloned()).collect();
    sheet.remove_sections(|s| s.name.as_str() == "User" && s.ix.is_none());
    let mut rows = catalogue;
    rows.extend(pen.into_iter().filter(|row| !rows.iter().any(|held| held.name.is_some() && held.name == row.name)).collect::<Vec<_>>());
    sheet.push_section(Arc::new(Section { rows: Rows::from(rows), ..Section::new("User", None) }));
}

/// Gives a member a `Field` section and a text of `fields` (the dress's form, `dress::own_text`).
fn give_fields(member: &mut Shape, fields: &[FieldText]) {
    let rows = fields
        .iter()
        .enumerate()
        .map(|(ix, field)| {
            let cells = [
                ("Value", Cell::with_formula(field.formula, Some(Value::from_text(field.shown))).with_unit("STR")),
                ("Format", Cell::with_formula("\"@\"", Some(Value::from_text("@"))).with_unit("STR")),
                ("Type", Cell::constant(Value::from_text("0"))),
            ];
            Arc::new(Row {
                ix: Some(u32::try_from(ix).unwrap_or(0)),
                cells: cells.into_iter().map(|(name, cell)| (CellName::new(name), cell)).collect(),
                ..Row::default()
            })
        })
        .collect::<Vec<_>>();
    let sheet = Arc::make_mut(&mut member.sheet);
    sheet.remove_sections(|s| s.name.as_str() == "Field");
    sheet.push_section(Arc::new(Section { rows: Rows::from(rows), ..Section::new("Field", None) }));
    member.text = Some(Arc::new(crate::stencil::dress::own_text(fields)));
}

/// The line, the fill and the rounding the tester read.
fn style(extra: &Extra, own_arrows: bool, own: Option<(f64, u8)>, fill: Option<u8>, shape: &mut Shape) {
    let style = &extra.style;
    let (weight, pattern) = own.unwrap_or((style.line_pt, style.line_pattern));
    put(shape, &CellAddr::direct("LineWeight"), points(weight));
    put(shape, &CellAddr::direct("LinePattern"), number(f64::from(pattern)));
    // The family draws its arrowheads in the figure (a dimension's, a leader's): the line itself carries no line end.
    if !own_arrows {
        put(shape, &CellAddr::direct("BeginArrow"), number(0.0));
        put(shape, &CellAddr::direct("EndArrow"), number(0.0));
    }
    let one_d = shape.sheet.cell("BeginX").is_some();
    let pattern = if one_d { 0 } else { fill.unwrap_or(style.fill_pattern) };
    put(shape, &CellAddr::direct("FillPattern"), number(f64::from(pattern)));
}

/// The text size and the alignment M6 records, on the shape that holds the words.
fn text_format(extra: &Extra, shape: &mut Shape) {
    put(shape, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size"), points(extra.text_pt));
    put(shape, &CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign"), number(f64::from(extra.align.0)));
    put(shape, &CellAddr::direct("VerticalAlign"), number(f64::from(extra.align.1)));
    if let Some(margins) = extra.margins {
        for (cell, pt) in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"].into_iter().zip(margins) {
            put(shape, &CellAddr::direct(cell), points(pt));
        }
    }
}

/// `Invisible` 1 on the Shape Data rows the spec marks hidden.
fn hide_data(extra: &Extra, shape: &mut Shape) {
    for row in extra.hidden_data {
        let held = shape.sheet.section(&SectionKey::new("Property", None)).is_some_and(|section| section.row(&RowKey::name(row)).is_some());
        if held {
            put(shape, &CellAddr::in_row("Property", None, RowKey::name(row), "Invisible"), Cell::constant(Value::from_text("1")).with_unit("BOOL"));
        }
    }
}

/// `FlyoutChild` and `BeginGroup` of the menu rows the spec shows in a submenu or under a separator.
fn menu_flags(extra: &Extra, shape: &mut Shape) {
    for (row, flyout, separator) in extra.menu_flags {
        let held = shape.sheet.section(&SectionKey::new("Actions", None)).is_some_and(|section| section.row(&RowKey::name(row)).is_some());
        if !held {
            continue;
        }
        for (cell, on) in [("FlyoutChild", *flyout), ("BeginGroup", *separator)] {
            if on {
                put(shape, &CellAddr::in_row("Actions", None, RowKey::name(row), cell), Cell::constant(Value::from_text("1")).with_unit("BOOL"));
            }
        }
    }
}
