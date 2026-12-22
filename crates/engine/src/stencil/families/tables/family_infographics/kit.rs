//! What every Infographics drawing shares: the colours, the share a data row holds, the words member, the field that shows a value, and the cells the finisher
//! writes after the pen ([`Look`]). The shapes themselves are the Business visual family's ([`crate::stencil::family_business_visual::kit`]) and the General
//! batch's pen.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Row, RowKey, Section, Shape, ShapeType, Text, TextPart, Value};

use super::masters;
use crate::stencil::dress::FieldKind;
use crate::stencil::family_business_visual::kit as shapes;
use crate::stencil::family_general::figure::{Facts, Member, Path, Pen};
use crate::stencil::{MASTER_SHAPE_ID, MasterSpec, number_text};

pub(super) use shapes::{GROUP, accent, filled, framed, part, poly, rect, tidy, unpainted};

/// The group's sheet, as a member's formulas name it (the shapes kit's own).
const _: () = assert!(MASTER_SHAPE_ID == 5, "a member names its group as Sheet.5");

/// What the finisher writes after the pen: the words, the text format, the rows and the fields of members.
pub(super) struct Look {
    /// The master's id.
    pub id: &'static str,
    /// The words the group's words member shows on drop (a word of ours, or none).
    pub words: Option<&'static str>,
    /// The `User` rows the drawing reads, as formulas of the group.
    pub user: Vec<(&'static str, String)>,
    /// The members that show a field: the place among the members, the field's formula (a text) and the words it shows at the master's own data.
    pub fields: Vec<(usize, String, String)>,
    /// `Geometry` sections a member holds besides its paths (the pictograms' glyphs): the member's place and the sections.
    pub glyphs: Vec<(usize, Vec<Section>)>,
    /// The text size of the words in points and their alignment (M6), and whether their text is locked against editing.
    pub text_pt: f64,
    pub align: (u8, u8),
    pub locked: bool,
    /// A group whose own words member is not wanted (a task: its text member takes the words).
    pub no_words_member: bool,
    /// Rows of the shape's own sheet the drawing writes, a formula each, after the pen.
    pub own: Vec<(CellAddr, Cell)>,
    /// Cells of members' rows the drawing writes after the pen (a task's struck words): the member's place, the cell and what it holds.
    pub member_cells: Vec<(usize, CellAddr, Cell)>,
}

impl Look {
    pub(super) fn new(facts: &'static Facts) -> Look {
        let (pt, h, v, locked) =
            masters::TEXTS.iter().find(|(id, ..)| *id == facts.id).map_or((12.0, 1, 1, true), |(_, pt, h, v, locked)| (*pt, *h, *v, *locked));
        Look {
            id: facts.id,
            words: None,
            user: Vec::new(),
            fields: Vec::new(),
            glyphs: Vec::new(),
            text_pt: pt,
            align: (h, v),
            locked,
            no_words_member: false,
            own: Vec::new(),
            member_cells: Vec::new(),
        }
    }

    /// A `User` row of the group holding `formula`.
    pub(super) fn user(&mut self, name: &'static str, formula: impl Into<String>) {
        self.user.push((name, formula.into()));
    }

    /// The member at `place` shows the field `formula`, which reads `shown` at the master's own data.
    pub(super) fn field(&mut self, place: usize, formula: impl Into<String>, shown: impl Into<String>) {
        self.fields.push((place, formula.into(), shown.into()));
    }

    /// The words a share row of this master shows on drop: its default in whole per cents (`33%`).
    pub(super) fn per_cent_shown(&self, row: &str) -> String {
        format!("{}%", number_text((default_share(self.id, row) * 100.0).round()))
    }
}

/// The highlight colour: the page theme's first accent (M18: "DiaCraft's accent colour").
pub(super) fn highlight() -> String {
    accent(1)
}

/// The light tint of the rest of a share (M18: "the rest in a light tint").
pub(super) fn light() -> String {
    shapes::tint(1, 75)
}

/// A tint of accent `n` lighter by `percent`.
pub(super) fn tint(n: usize, percent: u8) -> String {
    shapes::tint(n, percent)
}

/// The share a data row of the group holds, from 0 to 1, as a member's formula reads it (a row typed `25%` holds 0.25).
pub(super) fn share_of(row: &str) -> String {
    format!("MAX(0,MIN(1,{GROUP}!Prop.{row}))")
}

/// The same in a formula of the group itself.
pub(super) fn own_share(row: &str) -> String {
    format!("MAX(0,MIN(1,Prop.{row}))")
}

/// The text a field shows of a share: its whole per cent and a per cent sign (`33%`).
pub(super) fn per_cent_text(share: &str) -> String {
    format!("ROUND(({share})*100,0)&\"%\"")
}

/// A member over the whole box of the group that paints nothing and holds the group's words: its path is the box, with no fill and no line, so
/// that a file that draws a member with no figure as a box draws nothing, and a group whose members leave margins keeps its box in `.odg`.
fn words_member() -> Member {
    Member::new("Text", vec![unpainted()])
}

/// Puts the group's words member last; a shape with no members takes its words itself.
pub(super) fn words_last(pen: &mut Pen, look: &mut Look) {
    if pen.members.is_empty() || look.no_words_member {
        return;
    }
    let mut member = words_member();
    member.text = look.words;
    pen.member(member);
}

/// A cell holding a number with no unit.
pub(super) fn number(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}

/// A length in inches shown in points (a line weight, a text size).
pub(super) fn points(pt: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(pt / 72.0))).with_unit("PT")
}

/// Writes a cell of a shape being built: the names are the builder's own, so the model refuses none.
pub(super) fn put(shape: &mut Shape, addr: &CellAddr, cell: Cell) {
    let written = Arc::make_mut(&mut shape.sheet).set_cell(addr, cell);
    debug_assert!(written.is_ok(), "{written:?}");
}

/// The text format M6 records, on the shape that holds the words.
fn text_format(look: &Look, shape: &mut Shape) {
    put(shape, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size"), points(look.text_pt));
    put(shape, &CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign"), number(f64::from(look.align.0)));
    put(shape, &CellAddr::direct("VerticalAlign"), number(f64::from(look.align.1)));
}

/// The share a row of the master `id` holds on drop (its catalogue's default), 0 where it holds none.
pub(super) fn default_share(id: &str, row: &str) -> f64 {
    let spec =
        [&masters::PICTOGRAM[..], &masters::STATISTICAL[..], &masters::STEPS[..], &masters::TODO[..]].into_iter().flatten().find(|m| m.id == id);
    let catalog = spec.and_then(|spec| masters::CATALOG.iter().find(|(identity, _)| *identity == spec.identity)).map(|(_, c)| *c);
    catalog.and_then(|c| c.data.iter().find(|f| f.row == row)).and_then(|f| f.value.parse::<f64>().ok()).unwrap_or(0.0)
}

/// Gives a member a text of one field showing `formula` (a text), with its `Field` row; it shows `shown` until the field is worked out.
fn field_text(member: &mut Shape, formula: &str, shown: &str) {
    let made = [
        ("Value", Cell::with_formula(formula, Some(Value::from_text(shown))).with_unit("STR")),
        ("Format", Cell::constant(Value::from_text("@")).with_unit("STR")),
        ("Type", Cell::constant(Value::from_text("0"))),
    ];
    let row = Row { ix: Some(0), cells: made.into_iter().map(|(name, cell)| (diacraft_doc::CellName::new(name), cell)).collect(), ..Row::default() };
    let section = Section { rows: vec![Arc::new(row)].into(), ..Section::new("Field", None) };
    Arc::make_mut(&mut member.sheet).push_section(Arc::new(section));
    member.text = Some(Arc::new(Text { parts: vec![TextPart::Fld { ix: 0, text: Arc::from(shown) }], ..Text::default() }));
}

/// Writes what the pen does not: the words' format, the lock, the rows the drawing reads, the share rows' unit, the members' fields and glyphs, and the
/// group's own cells.
pub(super) fn finish(spec: &MasterSpec, look: &Look, shape: &mut Shape) {
    let style = masters::STYLES.iter().find(|(id, ..)| *id == spec.id).map(|(_, line, pattern, fill)| (*line, *pattern, *fill));
    if let Some((line, pattern, fill)) = style {
        put(shape, &CellAddr::direct("LineWeight"), points(line));
        put(shape, &CellAddr::direct("LinePattern"), number(f64::from(pattern)));
        put(shape, &CellAddr::direct("FillPattern"), number(f64::from(fill)));
    }
    if look.locked {
        put(shape, &CellAddr::direct("LockTextEdit"), number(1.0));
    }
    for (name, formula) in &look.user {
        put(shape, &CellAddr::in_row("User", None, RowKey::name(name), "Value"), Cell::with_formula(formula, None));
    }
    // A share row holds a per cent (S-R4: "numbers shown as percentages"): its value keeps the unit, so the Shape Data window shows 20 % and a typed 70 is 70 %.
    let catalog = masters::CATALOG.iter().find(|(identity, _)| *identity == spec.identity).map(|(_, catalog)| *catalog);
    for field in catalog.map_or(&[][..], |c| c.data).iter().filter(|f| matches!(f.kind, FieldKind::Number)) {
        let share = field.value.parse::<f64>().unwrap_or(0.0);
        put(shape, &CellAddr::in_row("Property", None, RowKey::name(field.row), "Value"), per_cent_cell(share));
    }
    for (addr, cell) in &look.own {
        put(shape, addr, cell.clone());
    }
    let group = shape.kind == ShapeType::Group && !shape.children.is_empty();
    if group {
        put(shape, &CellAddr::direct("IsTextEditTarget"), number(0.0));
        let members = shape.children.len();
        for (at, formula, shown) in &look.fields {
            if let Some(member) = shape.children.get_mut(*at) {
                field_text(Arc::make_mut(member), formula, shown);
            }
        }
        for (at, sections) in &look.glyphs {
            if let Some(member) = shape.children.get_mut(*at) {
                let sheet = Arc::make_mut(&mut Arc::make_mut(member).sheet);
                for section in sections {
                    sheet.push_section(Arc::new(section.clone()));
                }
            }
        }
        if let Some(last) = shape.children.get_mut(members - 1) {
            let last = Arc::make_mut(last);
            text_format(look, last);
            if look.locked {
                put(last, &CellAddr::direct("LockTextEdit"), number(1.0));
            }
        }
        for (at, addr, cell) in &look.member_cells {
            if let Some(member) = shape.children.get_mut(*at) {
                put(Arc::make_mut(member), addr, cell.clone());
            }
        }
    } else {
        text_format(look, shape);
        if let Some((_, formula, shown)) = look.fields.first() {
            field_text(shape, formula, shown);
        }
    }
}

/// A cell holding a share as a per cent: `0.2` with the unit `PER`.
fn per_cent_cell(share: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(share))).with_unit("PER")
}

/// A member framed over the shares `(x0, y0)` to `(x1, y1)` of the group's box, filled with `colour`.
pub(super) fn painted(name: &'static str, frame: (f64, f64, f64, f64), paths: Vec<Path>, colour: &str) -> Member {
    filled(part(name, frame, paths), colour)
}

/// A member that shows `text` in `pt`.
pub(super) fn words(member: Member, text: &'static str, pt: f64) -> Member {
    let mut member = member.text_size(pt);
    member.text = Some(text);
    member
}
