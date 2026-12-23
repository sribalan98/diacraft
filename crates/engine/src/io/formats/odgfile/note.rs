//! The save note of an `.odg`: what the drawing holds that a LibreOffice save would drop, counted by shape ([`find`]) and said in words ([`note()`]).
//!
//! The rule is and `docs/commands/file.md`: a shape with a formula that reads another shape, or a shape with
//! data rows, makes a note; a connector's glue, the engine's own `User` rows and links to a master do not. DiaCraft keeps those in its own markup,
//! which LibreOffice neither runs nor updates and partly drops.
//!
//! The count reads the copy the writer is given (new shapes already flattened to what an `.odg` shape is, `flatten.rs`) and is held to the
//! flattening's [`MAX_STEPS`]: past it the count stops, and what it found stands.

mod found;

pub(crate) use found::{Found, note};

use diacraft_doc::{Cell, Document, FormulaSlot, MAX_SHAPE_DEPTH, Shape, ShapeList};
use diacraft_formula::{Expr, Qualifier};

use super::flatten::MAX_STEPS;

/// What a LibreOffice save does with DiaCraft's data: the probe's sentence, and the two things that follow from its other rules.
const WHAT_A_SAVE_DOES: &str = "A LibreOffice save keeps the shapes, text, styles, pages and connectors, but drops DiaCraft data kept outside the shapes' styles, renumbers shape ids, glue points and style names, and recomputes connector routes. What is changed in LibreOffice does not update DiaCraft's data, and a shape pasted there copies it.";

/// The cells of a connector the reader rebuilds from the file's glue: the four ends and the two triggers.
const GLUE_CELLS: [&str; 6] = ["BeginX", "BeginY", "EndX", "EndY", "BegTrigger", "EndTrigger"];

/// The name of the `User` row that marks a connector's route: the engine writes it and the reader gives every connector one, so it
/// is no data of a person's.
const ROUTE_ROW: &str = "DiaCraftRoute";

/// The name of the `User` row that records the connection points a doubling made (`crate::draw::conn_marker`): the engine's own bookkeeping, no data of a person's.
/// A save that drops it leaves every point an original, which is safe.
const POINTS_ROW: &str = crate::draw::conn_marker::MARKER_ROW;

/// The shape a formula is in: its `ID`, and its `NameU` when it has one (a formula reads a shape by `Sheet.<ID>` or by its name, `B!Width`, `B.2!Width`).
#[derive(Clone, Copy)]
struct Own<'a> {
    id: u32,
    name: Option<&'a str>,
}

/// The steps a bounded count has left to take, and what it counted.
struct Count {
    found: Found,
    most: u64,
}

impl Count {
    /// Takes `n` steps. `false` when that is past the bound: the count stops.
    fn take(&mut self, n: u64) -> bool {
        self.found.steps = self.found.steps.saturating_add(n);
        if self.found.steps > self.most {
            self.found.stopped = true;
        }
        !self.found.stopped
    }

    /// Looks at the cells of a shape, a section or a row: each is a step, and each 64 bytes of a formula another. Sets `cross` when one names a shape other than
    /// `own` (and looks at no formula after that). `false` when the count stopped.
    fn cells<'a>(&mut self, cells: impl Iterator<Item = &'a Cell>, own: Own<'_>, cross: &mut bool) -> bool {
        for cell in cells {
            let Some(text) = cell.formula.text().filter(|_| !*cross) else {
                if !self.take(1) {
                    return false;
                }
                continue;
            };
            let bytes = u64::try_from(text.len()).unwrap_or(u64::MAX);
            if !self.take((bytes / 64).saturating_add(1)) {
                return false;
            }
            *cross = match &cell.formula {
                FormulaSlot::Local(f) => match &f.ast {
                    Ok(expr) => reads_another_shape(expr, own),
                    Err(_) => names_another_shape(text, own.id),
                },
                _ => false,
            };
        }
        true
    }
}

/// Whether a formula that parsed reads a shape other than the one it is in (looking for `Sheet.<ID>` in the text would miss
/// `B!Width`). The qualifiers of every reference and every call are walked, in the arguments of calls and the operands of operators too, with a stack of its own so that
/// a tree of any depth is walked: `Sheet.<ID>` is another shape when the `ID` is not `own`'s; a name is another shape unless it is `own`'s name (and the `ID` after it,
/// `B.2`, is `own`'s, or the two make `own`'s whole name); `ThePage`, `TheDoc` and `Styles` name no shape, and a qualifier after `Pages[..]` or `Masters[..]` is a shape of another part, and a call that
/// returns a sheet (`LISTSHEETREF(2)!Width`) reads one the formula chooses: both count.
fn reads_another_shape(expr: &Expr, own: Own<'_>) -> bool {
    let mut stack: Vec<&Expr> = vec![expr];
    while let Some(e) = stack.pop() {
        match e {
            Expr::Ref(r) => {
                if qualifiers_read_another(&r.qualifiers, own, &mut stack) {
                    return true;
                }
            }
            Expr::Call(c) => {
                if qualifiers_read_another(&c.qualifiers, own, &mut stack) {
                    return true;
                }
                stack.extend(c.args.iter().flatten());
            }
            Expr::Unary(_, x) | Expr::Percent(x) => stack.push(x),
            Expr::Binary(_, a, b) => {
                stack.push(a);
                stack.push(b);
            }
            _ => {}
        }
    }
    false
}

/// Whether the qualifiers before a `!` read a shape other than `own`; the arguments of a qualifier that is a call are put on `stack` to be walked.
fn qualifiers_read_another<'e>(qualifiers: &'e [Qualifier], own: Own<'_>, stack: &mut Vec<&'e Expr>) -> bool {
    let (mut elsewhere, mut styles) = (false, false);
    for qualifier in qualifiers {
        let segments = match qualifier {
            Qualifier::Call { args, .. } => {
                stack.extend(args.iter().flatten());
                return true;
            }
            Qualifier::Path(segments) => segments,
        };
        let word = |s: &diacraft_formula::Segment, w: &str| s.index.is_none() && s.name.eq_ignore_ascii_case(w);
        match segments.as_slice() {
            [one] if word(one, "ThePage") || word(one, "TheDoc") => {}
            [one] if word(one, "Styles") => styles = true,
            [one] if one.index.is_some() && (one.name.eq_ignore_ascii_case("Pages") || one.name.eq_ignore_ascii_case("Masters")) => elsewhere = true,
            [sheet, id] if word(sheet, "Sheet") && id.index.is_none() => {
                if let Ok(n) = id.name.parse::<u32>()
                    && (elsewhere || n != own.id)
                {
                    return true;
                }
            }
            [name] if name.index.is_none() && !styles => {
                if elsewhere || !own.name.is_some_and(|n| name.name.eq_ignore_ascii_case(n)) {
                    return true;
                }
            }
            [name, id] if name.index.is_none() && id.index.is_none() && !styles => {
                // `<name>.<number>` is the shape whose whole name it is, whatever its `ID`, before the shape of that name and `ID`.
                let same = own.name.is_some_and(|n| {
                    format!("{}.{}", name.name, id.name).eq_ignore_ascii_case(n)
                        || (name.name.eq_ignore_ascii_case(n) && id.name.parse::<u32>().is_ok_and(|number| number == own.id))
                });
                if elsewhere || !same {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

/// Whether `formula` names a shape by its `ID` (`Sheet.<ID>`, in any case) other than `own`: the scan of a text that did not parse.
pub(crate) fn names_another_shape(formula: &str, own: u32) -> bool {
    let bytes = formula.as_bytes();
    let mut at: usize = 0;
    while let Some(window) = bytes.get(at..at.saturating_add(6)) {
        if window.eq_ignore_ascii_case(b"sheet.") {
            let digits = bytes.get(at + 6..).unwrap_or_default().iter().take_while(|b| b.is_ascii_digit()).count();
            let number = formula.get(at + 6..at + 6 + digits).and_then(|d| d.parse::<u32>().ok());
            if number.is_some_and(|id| id != own) {
                return true;
            }
            at += 6;
        } else {
            at += 1;
        }
    }
    false
}

/// What the shape holds that a LibreOffice save would drop: (a formula that names another shape, shape data). `None` when the count stopped.
/// The formula may be in a cell of the shape, of one of its sections or of a row of one; shape data is a `Property` row (the section the model keeps
/// shape data in, as the VSDX reader builds it) or a `User` row but the route and doubled-points markers.
fn of_shape(count: &mut Count, shape: &Shape) -> Option<(bool, bool)> {
    if !count.take(1) {
        return None;
    }
    let (mut cross, mut data) = (false, false);
    let own = Own { id: shape.id, name: shape.name_u.as_deref() };
    // The ends of a connector and its triggers are rebuilt from its glue, which ODF holds (a LibreOffice save keeps a connector glued): their formulas name the shapes
    // glued, whoever made them, and are no behaviour that is dropped.
    let own_cells = shape.sheet.cells.iter().filter(|(name, _)| !GLUE_CELLS.contains(&name.as_str())).map(|(_, cell)| cell);
    if !count.cells(own_cells, own, &mut cross) {
        return None;
    }
    for section in &shape.sheet.sections {
        if !count.take(1) || !count.cells(section.cells.values(), own, &mut cross) {
            return None;
        }
        for row in section.rows.iter() {
            if !count.take(1) || !count.cells(row.cells.values(), own, &mut cross) {
                return None;
            }
            data = data
                || match section.name.as_str() {
                    "Property" => true,
                    "User" => !matches!(row.name.as_deref(), Some(ROUTE_ROW | POINTS_ROW)),
                    _ => false,
                };
        }
    }
    Some((cross, data))
}

/// What `doc` holds that a LibreOffice save would drop, counted by shape over every page, groups and members included, in at most `most` steps.
/// A shape, a section, a row and a cell is a step, and each 64 bytes of a formula another. Past `most` the count stops and what it found stands:
/// the note is for information, and says there may be more.
pub(crate) fn find_within(doc: &Document, most: u64) -> Found {
    let mut count = Count { found: Found::default(), most };
    'pages: for page in &doc.pages {
        // A stack of lists with the place in each: the space it takes follows the depth and not the page's width.
        let mut stack: Vec<(&ShapeList, usize)> = vec![(&page.shapes, 0)];
        while let Some((shapes, next)) = stack.last_mut() {
            let Some(shape) = shapes.get(*next) else {
                stack.pop();
                continue;
            };
            *next = next.saturating_add(1);
            // (A deleted-member marker is no shape of the drawing.)
            if shape.del {
                continue;
            }
            let Some((cross, data)) = of_shape(&mut count, shape) else { break 'pages };
            count.found.cross_shape_formulas += u64::from(cross);
            count.found.shape_data += u64::from(data);
            if !shape.children.is_empty() && stack.len() < MAX_SHAPE_DEPTH {
                stack.push((&shape.children, 0));
            }
        }
    }
    count.found
}

/// What `doc` holds that a LibreOffice save would drop, in the bound every flattening is held to.
pub(crate) fn find(doc: &Document) -> Found {
    find_within(doc, MAX_STEPS)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/odgfile/note/tests.rs"]
mod tests;
