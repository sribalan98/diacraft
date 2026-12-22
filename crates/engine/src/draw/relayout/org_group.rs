//! Org chart positions as real groups: what a position group is made of, and how a command finds a shape's position (`docs/commands/diagrams.md`
//! "What a position is", ours).
//!
//! * [`form`]: a group with members is of the group form, any other position of the single form. [`parts()`]: each member names its
//!   [`Part`] in the user row [`PART_ROW`], read in pre-order to [`MAX_PART_DEPTH`] levels, [`MAX_PART_SHAPES`] shapes and
//!   [`MAX_MEMBERS`] direct members, a value to [`MAX_PART_CHARS`] characters: a member is found by its part, never by its place or name.
//! * [`text_homes()`]: the name's and the title's homes, each with whether it shows a field ([`field_role`]); words typed in a home are
//!   the `Name` or `Title` data. [`position_of`]: the position at the top of the page that holds a shape, by the page's
//!   index. Nothing here recurses.

mod parts;
mod text_homes;

pub use parts::Parts;
pub use text_homes::TextHomes;

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, ForeignData, MAX_SHAPE_DEPTH, Owner, Resolver, RowKey, Shape, ShapeRef, ShapeType, SheetRef, Text, TextPart};

use super::super::{Problem, page_index, shape_mut, shapedata, shown_parts_with};
use super::org::{Position, kind_at, not_a_position};
use super::org_picture;

/// The user row each member of a position group holds: the name of its [`Part`].
pub const PART_ROW: &str = "DiaCraftOrgPart";

/// The most direct members of a position whose parts are read: members past them are drawing only.
pub const MAX_MEMBERS: usize = 16;

/// The most levels below the group whose parts are read (the reference's Belt nests its name 3 levels down): shapes deeper are drawing only.
pub const MAX_PART_DEPTH: usize = 4;

/// The most shapes of a position's tree whose parts are read, the direct members counted.
pub const MAX_PART_SHAPES: usize = 64;

/// The longest a part's value is read as, in characters: a longer value is a `look`.
pub const MAX_PART_CHARS: usize = 32;

/// The parts, in the order of [`Part::name`]'s words.
const PARTS: [Part; 4] = [Part::Frame, Part::Name, Part::Title, Part::Look];

/// The most parts of a home's text looked through for its field.
pub(super) const MAX_TEXT_PARTS: usize = 1_024;

// ----: the fields of a position's tree follow its data -------------------------------------------------------------------

/// The most shapes whose fields one edit refreshes through their positions' data.
const MAX_REFRESHED: usize = 1_024;

/// The most shapes of a position's tree whose texts one edit compares ([`texts_differ`]).
const MAX_COMPARED: usize = MAX_PART_SHAPES;

/// The two forms of a position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// One shape: the six 0.2.5 masters, a `Foreign` shape with a picture, a group with no members.
    Single,
    /// A group with at least one member.
    Group,
}

/// What a member of a position group is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The picture frame: where the picture is drawn. At most one.
    Frame,
    /// A member whose own text is the name (Compact). At most one.
    Name,
    /// A member whose own text is the title or the kind (Compact). At most one.
    Title,
    /// Any other drawn member: a band, a strip, a bar, a backing card, a tab body.
    Look,
}

/// A shape of a position group's tree whose part was read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    /// Its `ID`.
    pub id: u32,
    /// Where it is: below the position, its path `depth` longer than the position's.
    pub at: ShapeRef,
    pub part: Part,
    /// How many levels below the group: 1 for a direct member.
    pub depth: usize,
}

/// Which word a field of a position's text shows, told by the formula of its `Field` row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Name,
    Title,
}

/// Where one of a position's words is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Home {
    /// The shape whose own text holds it: the position, or a member at any depth.
    pub at: ShapeRef,
    /// Whether that text holds the word as a field of its data row (`Prop.Name`, `Prop.Title`, of its own or of the group).
    pub field: bool,
}

// ----: the picture through a change of master ------------------------------------------------------------------------

/// A position's picture taken off it by [`take_picture`], to be put on it again by [`carry_picture`] once its master has changed.
#[derive(Clone, Debug, PartialEq)]
pub struct Carried {
    /// The picture: the very `ForeignData` the old `frame` or the single shape held, so that its bytes stay one picture in the drawing.
    pub foreign: Arc<ForeignData>,
    /// Whether Hide Picture had hidden it.
    pub hidden: bool,
}

/// Where [`carry_picture`] put a picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Carry {
    /// On the new `frame`, or on a position of the single form itself (the square): drawn, or hidden as it was.
    Placed,
    /// On a `frame` of zero size (the Vacancy's): kept, and nothing of it drawn.
    Held,
    /// Nowhere: the position has no `frame` (Compact's), so the picture is not kept.
    Dropped,
}

impl Part {
    /// The value of [`PART_ROW`] that names the part.
    pub(super) fn name(self) -> &'static str {
        match self {
            Part::Frame => "frame",
            Part::Name => "name",
            Part::Title => "title",
            Part::Look => "look",
        }
    }

    /// The part a value of [`PART_ROW`] names: the word, blanks around it and the case of its letters aside. `None` for any other value and for one longer than
    /// [`MAX_PART_CHARS`] characters.
    fn parse(value: &str) -> Option<Part> {
        if value.chars().nth(MAX_PART_CHARS).is_some() {
            return None;
        }
        let word = value.trim();
        PARTS.into_iter().find(|p| word.eq_ignore_ascii_case(p.name()))
    }

    /// The place of a part that a group holds at most one of, among the three.
    fn single_slot(self) -> Option<usize> {
        match self {
            Part::Frame => Some(0),
            Part::Name => Some(1),
            Part::Title => Some(2),
            Part::Look => None,
        }
    }
}

/// The form of the shape `at`: [`Form::Group`] for a shape of `Type` `Group` with at least one member, [`Form::Single`] for anything else, a shape that is not
/// there among them.
pub fn form(doc: &Document, at: &ShapeRef) -> Form {
    match doc.shape(at) {
        Some(shape) if is_group(shape) => Form::Group,
        _ => Form::Single,
    }
}

fn is_group(shape: &Shape) -> bool {
    shape.kind == ShapeType::Group && !shape.children.is_empty()
}

fn part_addr() -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(PART_ROW), "Value")
}

/// Whether the member at `at` holds a part row, of its own or through its master member.
pub(super) fn has_part_row(doc: &Document, at: &ShapeRef) -> bool {
    part_row(&Resolver::new(doc), at).is_some()
}

/// What a member's part row says: `None` when it holds none (of its own or through its master member), `Some(None)` for a value that names no part.
fn part_row(resolver: &Resolver<'_>, at: &ShapeRef) -> Option<Option<Part>> {
    let found = resolver.resolve(&SheetRef::Shape(at.clone()), &part_addr())?;
    let value = found.value.cell?.value.as_ref()?;
    Some(Part::parse(value.text()))
}

fn holds_picture(shape: &Shape) -> bool {
    shape.foreign.as_ref().is_some_and(|f| f.picture.is_some())
}

/// The parts of the position `at`: its tree to [`MAX_PART_DEPTH`] levels, at most [`MAX_PART_SHAPES`] shapes and [`MAX_MEMBERS`] direct members, in
/// pre-order, with a bounded stack. A shape of the single form, or one that is not there, has none.
pub fn parts(doc: &Document, at: &ShapeRef) -> Parts {
    let Some(shape) = doc.shape(at).filter(|s| is_group(s)) else { return Parts::default() };
    let resolver = Resolver::new(doc);
    let count = shape.children.len();
    let mut members: Vec<Member> = Vec::with_capacity(count.min(MAX_PART_SHAPES));
    let mut beyond = false;
    // Which of the frame, the name and the title a shape has taken already.
    let mut taken = [false; 3];
    // The first direct member with no part row that holds a picture: the frame of a group that names none.
    let mut pictured: Option<usize> = None;
    // The shapes still to read, the next on top, each with its depth: the stack holds at most the members of one shape of each level, so no more than
    // `MAX_PART_DEPTH` lists of the members' places.
    let mut stack: Vec<(ShapeRef, &Shape, usize)> = Vec::new();
    // The direct members past [`MAX_MEMBERS`] are said by `count`.
    push_members(&mut stack, at, shape, 1, MAX_MEMBERS);
    while let Some((member_at, member, depth)) = stack.pop() {
        if members.len() >= MAX_PART_SHAPES {
            beyond = true;
            break;
        }
        let part = match part_row(&resolver, &member_at) {
            None => {
                if depth == 1 && pictured.is_none() && holds_picture(member) {
                    pictured = Some(members.len());
                }
                Part::Look
            }
            // The frame is a direct member: a `frame` row deeper is a look.
            Some(Some(Part::Frame)) if depth > 1 => Part::Look,
            Some(Some(part)) => match part.single_slot().and_then(|slot| taken.get_mut(slot)) {
                Some(seen) if !*seen => {
                    *seen = true;
                    part
                }
                _ => Part::Look,
            },
            Some(None) => Part::Look,
        };
        members.push(Member { id: member.id, at: member_at.clone(), part, depth });
        // A member at the most depth is not read into; below it, members the most leaves out make a cut too.
        if !member.children.is_empty() && (depth >= MAX_PART_DEPTH || push_members(&mut stack, &member_at, member, depth + 1, MAX_PART_SHAPES)) {
            beyond = true;
        }
    }
    if !taken[0]
        && let Some(frame) = pictured.and_then(|i| members.get_mut(i))
    {
        frame.part = Part::Frame;
    }
    Parts { members, count, beyond }
}

/// Puts the members of `shape` (at `at`) that are not deleted on the stack, at most `most` of them, the first on top. → whether members that are not deleted were left out. A
/// deleted member takes no place among the `most`.
fn push_members<'d>(stack: &mut Vec<(ShapeRef, &'d Shape, usize)>, at: &ShapeRef, shape: &'d Shape, depth: usize, most: usize) -> bool {
    let mut live = shape.children.iter().enumerate().filter(|(_, member)| !member.del);
    let read: Vec<(ShapeRef, &'d Shape, usize)> =
        live.by_ref().take(most).filter_map(|(place, member)| u32::try_from(place).ok().map(|step| (at.child(step), &**member, depth))).collect();
    stack.extend(read.into_iter().rev());
    live.next().is_some()
}

/// The position that the shape `id` of `page` is or belongs to: the shape is looked up by its `ID` in the page's index (the first in document order, as every
/// command finds a shape), and the shape at the top of the page that holds it must be a position. A missing page or shape, and a shape whose top is no position,
/// are refused in words.
pub fn position_of(doc: &Document, page: u32, id: u32) -> Result<Position, Problem> {
    if doc.page(page).is_none() {
        return Err(Problem::bad(format!("there is no page {page}")));
    }
    let found = page_index::find_shape(doc, page, id).ok_or_else(|| Problem::bad(format!("page {page} has no shape {id}")))?;
    let first = match found.path.as_slice() {
        [first, ..] if found.path.len() <= MAX_SHAPE_DEPTH => *first,
        _ => return Err(Problem::bad(format!("page {page} has no shape {id}"))),
    };
    let top = ShapeRef::top(Owner::Page(page), first);
    let shape = doc.shape(&top).ok_or_else(|| Problem::bad(format!("page {page} has no shape {id}")))?;
    match kind_at(doc, shape, &top) {
        Some(kind) => Ok(Position { id: shape.id, at: top, kind }),
        None if found.path.len() == 1 => Err(not_a_position(page, id)),
        None => Err(Problem::bad(format!(
            "shape {id} of page {page} is part of shape {}, which is not a position of an org chart (a shape dropped from the Organization Chart Shapes)",
            shape.id
        ))),
    }
}

/// The role the formula of a field's value gives it: `Prop.Name` or `Prop.Title`, of the shape's own or of another sheet (`Sheet.<n>!Prop.Name`, the `name` member's tie to its
/// group), an `=` before it, blanks around it, the case of its letters and `.Value` after it aside. `None` for any other.
pub fn field_role(formula: &str) -> Option<Role> {
    let text = formula.trim();
    let text = text.strip_prefix('=').unwrap_or(text).trim();
    // A sheet named before `!`: `Sheet.12!` (or `ThisShape!`); what follows is the cell.
    let text = match text.split_once('!') {
        Some((sheet, cell)) if !sheet.is_empty() && !sheet.contains(['(', ')', '"', ',']) => cell.trim(),
        _ => text,
    };
    let text = match text.len().checked_sub(6).and_then(|cut| text.get(cut..).map(|tail| (cut, tail))) {
        Some((cut, tail)) if cut > 0 && tail.eq_ignore_ascii_case(".Value") => text.get(..cut)?,
        _ => text,
    };
    if text.eq_ignore_ascii_case("Prop.Name") {
        Some(Role::Name)
    } else if text.eq_ignore_ascii_case("Prop.Title") {
        Some(Role::Title)
    } else {
        None
    }
}

/// The role of field `ix` of the shape `sheet`: its `Field` row's `Value` formula, its own or inherited.
pub(super) fn field_role_at(resolver: &Resolver<'_>, sheet: &SheetRef, ix: u32) -> Option<Role> {
    let found = resolver.resolve(sheet, &CellAddr::in_row("Field", None, RowKey::Ix(ix), "Value"))?;
    field_role(found.formula.cell?.formula.text()?)
}

/// The `Field` row of the shape `at` (its own or inherited) whose formula gives it `role`, at most [`MAX_TEXT_PARTS`] rows looked at: its `IX` and its formula.
pub(crate) fn field_row(doc: &Document, at: &ShapeRef, role: Role) -> Option<(u32, String)> {
    let resolver = Resolver::new(doc);
    let rows = resolver.effective_rows(&SheetRef::Shape(at.clone()), &diacraft_doc::SectionKey::new("Field", None))?;
    rows.iter().take(MAX_TEXT_PARTS).find_map(|row| {
        let RowKey::Ix(ix) = row.key else { return None };
        let formula = row.cells.iter().find(|(name, _)| name.as_str() == "Value")?.1.formula.cell?.formula.text()?;
        (field_role(formula) == Some(role)).then(|| (ix, formula.to_owned()))
    })
}

/// Whether the text the shape `at` shows holds a field whose role is `role`.
fn holds_field(resolver: &Resolver<'_>, at: &ShapeRef, role: Role) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    crate::draw::shown_parts_with(resolver, at)
        .iter()
        .take(MAX_TEXT_PARTS)
        .any(|part| matches!(part, diacraft_doc::TextPart::Fld { ix, .. } if field_role_at(resolver, &sheet, *ix) == Some(role)))
}

/// Where the words of the position `at` are: the name on the `name` member if its tree has one, else on the position; the title on the `title` member if it
/// has one, else on the position; each with whether it holds its word as a field.
pub fn text_homes(doc: &Document, at: &ShapeRef) -> TextHomes {
    let parts = parts(doc, at);
    let resolver = Resolver::new(doc);
    let home = |member: Option<&Member>, role: Role| {
        let at = member.map_or_else(|| at.clone(), |m| m.at.clone());
        Home { field: holds_field(&resolver, &at, role), at }
    };
    TextHomes { name: home(parts.name(), Role::Name), title: home(parts.title(), Role::Title) }
}

/// **The fields follow the data** (DiaCraft's reading): after an edit, the positions of the group form whose Shape Data (`Property` rows of their own) the edit
/// changed have the shown form of every field of their trees' shapes worked out again, in the same edit and undo step: a `name` member's field `Sheet.<group>!Prop.Name` shows
/// the name a Shape Data edit gave the group (refreshes a shape's own fields only). The pages and the shapes the edit did not touch are passed by their shared
/// allocations; at most `MAX_REFRESHED` shapes are refreshed for one edit, the rest keeping their texts until `text.update_fields`. A refresh that cannot be made leaves the
/// texts as they were. A shape that moved in the page's list is looked at as changed.
pub fn refresh_fields_after_edit(before: &Document, doc: &mut Document) {
    let mut work: Vec<(u32, Vec<ShapeRef>)> = Vec::new();
    // The positions whose name or title words, or whose Name or Title data, the edit changed ([`follow_words`]), each with its page.
    let mut named: Vec<(u32, ShapeRef)> = Vec::new();
    let mut total = 0_usize;
    for page in doc.pages.iter() {
        let Some(was) = before.pages.iter().find(|p| p.id == page.id) else { continue };
        if Arc::ptr_eq(page, was) {
            continue;
        }
        // Only the chunks of the page's list that the edit did not share are looked into, each beside the chunk in the same place before: a drop on a page of
        // 20,000 shapes looks at the one chunk it wrote, not at every shape (DROP-PAGE-SCAN's count of the list's reads).
        let (now, old) = (page.shapes.chunk_arcs(), was.shapes.chunk_arcs());
        let mut refs: Vec<ShapeRef> = Vec::new();
        let mut place = 0_usize;
        'chunks: for (k, chunk) in now.iter().enumerate() {
            let earlier = old.get(k);
            if earlier.is_some_and(|e| Arc::ptr_eq(e, chunk)) {
                place = place.saturating_add(chunk.len());
                continue;
            }
            for (offset, shape) in chunk.iter().enumerate() {
                let at_place = place.saturating_add(offset);
                if total.saturating_add(refs.len()) >= MAX_REFRESHED {
                    break 'chunks;
                }
                let before_shape = earlier.and_then(|e| e.get(offset));
                if before_shape.is_some_and(|w| Arc::ptr_eq(w, shape)) || !is_group(shape) {
                    continue;
                }
                let was = before_shape.filter(|w| w.id == shape.id);
                let data_same = was.is_some_and(|w| same_data(w, shape));
                // A position that stays of its master and whose data or whose words changed is looked at for its name and its title.
                let name_asked = was.is_some_and(|w| w.master == shape.master && (!data_same || texts_differ(w, shape)));
                if data_same && !name_asked {
                    continue;
                }
                let Ok(step) = u32::try_from(at_place) else { break 'chunks };
                let top = ShapeRef::top(Owner::Page(page.id), step);
                if kind_at(doc, shape, &top).is_none() {
                    continue;
                }
                if name_asked && named.len() < MAX_REFRESHED {
                    named.push((page.id, top.clone()));
                }
                if data_same {
                    continue;
                }
                refs.extend(field_members(doc, &top));
            }
            place = place.saturating_add(chunk.len());
        }
        total = total.saturating_add(refs.len());
        if !refs.is_empty() {
            work.push((page.id, refs));
        }
    }
    // The name or title a person typed is the position's Name or Title data, and one given in Shape Data is the words of a home that holds no field; then the
    // fields read what is there.
    for (page, top) in named {
        if total >= MAX_REFRESHED {
            break;
        }
        let homes = follow_words(before, doc, page, &top);
        if homes.is_empty() {
            continue;
        }
        let mut refs = field_members(doc, &top);
        for home in homes {
            if !refs.contains(&home) {
                refs.push(home);
            }
        }
        total = total.saturating_add(refs.len());
        work.push((page, refs));
    }
    for (page, refs) in work {
        crate::draw::fields::refresh_shapes(doc, page, &refs);
    }
}

/// The members of the position `top`, at any depth they are read, whose own text holds a field: the shapes whose shown words an edit of the position's data may change.
fn field_members(doc: &Document, top: &ShapeRef) -> Vec<ShapeRef> {
    parts(doc, top)
        .members
        .into_iter()
        .filter(|member| {
            doc.shape(&member.at).is_some_and(|m| m.text.as_ref().is_some_and(|t| t.parts.iter().any(|p| matches!(p, TextPart::Fld { .. }))))
        })
        .map(|member| member.at)
        .collect()
}

// ----: a name or title typed into a position is its Name or Title data ---------------------------------------

/// The shape data row that holds the word `role` of a position.
fn row_of(role: Role) -> &'static str {
    match role {
        Role::Name => "Name",
        Role::Title => "Title",
    }
}

/// The home of the word `role` among a position's `homes`, and the other word's.
fn homes_of(homes: &TextHomes, role: Role) -> (&Home, &Home) {
    match role {
        Role::Name => (&homes.name, &homes.title),
        Role::Title => (&homes.title, &homes.name),
    }
}

/// Whether two texts of a shape differ (one allocation is no difference).
fn text_differs(a: &Option<Arc<Text>>, b: &Option<Arc<Text>>) -> bool {
    match (a, b) {
        (None, None) => false,
        (Some(x), Some(y)) => !Arc::ptr_eq(x, y) && x.parts != y.parts,
        _ => true,
    }
}

/// Whether the text of `a` or of a member of it, at any depth, differs from the same shape's in `b`: the members one edit left shared are passed by their allocations, so a move of
/// a position reads nothing of its tree. A tree of more shapes than [`MAX_COMPARED`] is said to differ.
fn texts_differ(a: &Shape, b: &Shape) -> bool {
    let mut stack = vec![(a, b)];
    let mut seen = 0_usize;
    while let Some((x, y)) = stack.pop() {
        seen = seen.saturating_add(1);
        if seen > MAX_COMPARED || x.children.len() != y.children.len() || text_differs(&x.text, &y.text) {
            return true;
        }
        for (cx, cy) in x.children.iter().zip(y.children.iter()) {
            if !Arc::ptr_eq(cx, cy) {
                stack.push((&**cx, &**cy));
            }
        }
    }
    false
}

/// Whether `c` ends a line.
fn is_line_break(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// What a home holds that is a person's: the words of its text, when the text holds characters beside, or instead of, its fields. `None` for a text of fields alone, for words of more
/// than one line (a name or a title is one line: a text of two is a card's own, left as typed), and for a text of more than [`MAX_TEXT_PARTS`] parts (nobody typed it, and one edit reads no more).
fn typed_words(text: &Text) -> Option<String> {
    if text.parts.len() > MAX_TEXT_PARTS {
        return None;
    }
    let words: String = text.parts.iter().filter_map(|part| if let TextPart::Chars(chars) = part { Some(&**chars) } else { None }).collect();
    (!words.is_empty() && !words.chars().any(is_line_break)).then_some(words)
}

/// Whether every field among `parts`, as the shape `at` reads them, shows the word `role`: a text that holds the other word's field, or any other (Spacious's department), is not one
/// whose characters are told apart.
fn fields_all(doc: &Document, at: &ShapeRef, parts: &[TextPart], role: Role) -> bool {
    let resolver = Resolver::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    parts.iter().take(MAX_TEXT_PARTS).all(|part| !matches!(part, TextPart::Fld { ix, .. } if field_role_at(&resolver, &sheet, *ix) != Some(role)))
}

/// The text the Shape Data row `row` of the position `at` holds, of its own or through its master. `None` for a row that is not there or holds no text.
pub(super) fn data_text(doc: &Document, at: &ShapeRef, row: &str) -> Option<String> {
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at.clone()), &CellAddr::in_row("Property", None, RowKey::name(row), "Value"))?;
    let text = found.value.cell?.value.as_ref()?.text().to_owned();
    (!text.is_empty()).then_some(text)
}

/// The words a line of characters shows for the word `role` of the position `at`: its data, else what a Compact card shows for want of it: the master's placeholder `Name`, and the kind
/// the marker names for the title.
pub(super) fn data_words(doc: &Document, at: &ShapeRef, role: Role) -> String {
    data_text(doc, at, row_of(role)).unwrap_or_else(|| match role {
        Role::Name => row_of(role).to_owned(),
        Role::Title => doc.shape(at).and_then(|shape| kind_at(doc, shape, at)).unwrap_or_default(),
    })
}

/// **Typing**: the words typed into the name (or the title) of the position `at` are its `Name` (or `Title`) Shape Data too, so that the two never differ. The
/// word is where [`text_homes()`] puts it. A text that holds both words of a position (a position of the single form, a group with no member for either) is not told apart: a name is taken
/// from it only when it is the name's field that the text held (`was` says so: the text the home held before the edit, when it held that field; the text of the Staff card's one line),
/// and the title's it did not, and a title from it never. A text that also holds a field that shows another word (Spacious's department over its title) is not told apart either. A home that
/// holds the word's field now has the typed characters taken out and keeps the field, which shows the data; one that held it and was typed over whole gets the text it had back. Any other
/// home (Compact's line) keeps its words, which are the data's now. → the shape whose text was made again, for the caller to refresh the fields of. `None` when nothing was typed or the
/// data could not take it (a position with no such row, a cell a GUARD protects): the position is as it was.
pub(super) fn typed_to_data(doc: &mut Document, page: u32, at: &ShapeRef, role: Role, was: Option<&Option<Arc<Text>>>) -> Option<ShapeRef> {
    let homes = text_homes(doc, at);
    let (home, other) = homes_of(&homes, role);
    if home.at == other.at && (role == Role::Title || other.field || !(home.field || was.is_some())) {
        return None;
    }
    let text = doc.shape(&home.at)?.text.as_deref()?.clone();
    let restore_fits = was.is_none_or(|held| held.as_ref().is_none_or(|held_text| fields_all(doc, &home.at, &held_text.parts, role)));
    if !fields_all(doc, &home.at, &text.parts, role) || !restore_fits {
        return None;
    }
    let words = typed_words(&text)?;
    let id = doc.shape(at)?.id;
    // What the home shows now, of the data: a field shows the row alone, a line of characters shows what `data_words` says.
    let shown = if home.field { data_text(doc, at, row_of(role)).unwrap_or_default() } else { data_words(doc, at, role) };
    if words != shown {
        let spec = shapedata::FieldSpec { row: Some(row_of(role).to_owned()), value: Some(words), ..shapedata::FieldSpec::default() };
        let before = doc.clone();
        if shapedata::apply(doc, page, id, &[spec], false).is_err() {
            *doc = before;
            return None;
        }
    }
    let kept = match (home.field, was) {
        (true, _) => {
            let mut kept = text;
            kept.parts.retain(|part| !matches!(part, TextPart::Chars(_)));
            Some(Some(Arc::new(kept)))
        }
        (false, Some(field_form)) => Some(field_form.clone()),
        (false, None) => None,
    };
    if let Some(kept) = kept {
        shape_mut(doc, page, &home.at.path)?.text = kept;
    }
    Some(home.at.clone())
}

/// Both words of the position `at` ([`typed_to_data`]), for a caller that has no earlier state to say what a home held: a change of family. → whether the data took a word.
pub(super) fn words_to_data(doc: &mut Document, page: u32, at: &ShapeRef) -> bool {
    let name = typed_to_data(doc, page, at, Role::Name, None).is_some();
    let title = typed_to_data(doc, page, at, Role::Title, None).is_some();
    name || title
}

/// **The data's side**: a name (or title) given in Shape Data is the words of a home that is a member holding characters and no field (Compact's lines): its
/// characters become the words, after the markers that start its text. A member whose words are a field is refreshed from the row by [`refresh_fields_after_edit`]; a text that holds both
/// words of a position is not told apart; words of more than [`super::org_family::MAX_LINE_CHARS`] characters are left, as the card holds no longer line. → whether the member's text was made
/// again.
fn data_to_words(doc: &mut Document, page: u32, at: &ShapeRef, role: Role) -> bool {
    let homes = text_homes(doc, at);
    let (home, other) = homes_of(&homes, role);
    if home.field || home.at == other.at || home.at == *at {
        return false;
    }
    let words = data_words(doc, at, role);
    if words.chars().nth(super::org_family::MAX_LINE_CHARS).is_some() {
        return false;
    }
    let shown = shown_parts_with(&Resolver::new(doc), &home.at).into_owned();
    if shown.iter().any(|part| matches!(part, TextPart::Fld { .. })) {
        return false;
    }
    let now: String = shown.iter().filter_map(|part| if let TextPart::Chars(chars) = part { Some(&**chars) } else { None }).collect();
    if now == words {
        return false;
    }
    let mut parts: Vec<TextPart> = shown.into_iter().take_while(|part| !matches!(part, TextPart::Chars(_))).collect();
    parts.push(TextPart::Chars(Arc::from(words.as_str())));
    match shape_mut(doc, page, &home.at.path) {
        Some(shape) => {
            shape.text = Some(Arc::new(Text { parts, ..Text::default() }));
            true
        }
        None => false,
    }
}

/// After an edit of the position `at` of `page` that kept its master, for each of its two words: the words changed (typed), so the data takes them
/// ([`typed_to_data`]); or its data changed, so the characters of the words take it ([`data_to_words`]); the words win where an edit changed both. → the shapes to refresh the fields of,
/// for the first. A word that is not in the same shape as before is left.
fn follow_words(before: &Document, doc: &mut Document, page: u32, at: &ShapeRef) -> Vec<ShapeRef> {
    let mut refresh = Vec::new();
    let (Some(was), Some(now)) = (before.shape(at), doc.shape(at)) else { return refresh };
    if was.id != now.id || was.master != now.master {
        return refresh;
    }
    let was_homes = text_homes(before, at);
    for role in [Role::Name, Role::Title] {
        let home = homes_of(&text_homes(doc, at), role).0.at.clone();
        let (was_home, _) = homes_of(&was_homes, role);
        if was_home.at != home {
            continue;
        }
        let (Some(earlier), Some(later)) = (before.shape(&home), doc.shape(&home)) else { continue };
        let was_text = earlier.text.clone();
        if text_differs(&was_text, &later.text) {
            refresh.extend(typed_to_data(doc, page, at, role, was_home.field.then_some(&was_text)));
        } else if data_text(before, at, row_of(role)) != data_text(doc, at, row_of(role)) {
            data_to_words(doc, page, at, role);
        }
    }
    refresh
}

/// Whether two states of a shape hold the same Shape Data of their own.
fn same_data(a: &Shape, b: &Shape) -> bool {
    let data = |s: &Shape| s.sheet.sections.iter().filter(|x| x.name.as_str() == "Property").cloned().collect::<Vec<_>>();
    Arc::ptr_eq(&a.sheet, &b.sheet) || data(a) == data(b)
}

/// Takes the picture off the position `at` of `page` before a change of master makes its members again (Change Position Type and Change Family): the
/// `frame` member's picture, or a single-form position's own, with its box, its text block's cells and the hidden flag, so that the shape is again one a
/// change of master takes. `None`, with nothing changed, for a position that holds no picture.
pub fn take_picture(doc: &mut Document, page: u32, at: &ShapeRef) -> Result<Option<Carried>, Problem> {
    Ok(org_picture::take(doc, page, at, false)?.and_then(|taken| Some(Carried { foreign: taken.picture?, hidden: taken.hidden })))
}

/// Puts a picture that [`take_picture`] took on the position `to_at` of `page`, once its master has changed: on its `frame` member, or on a
/// single-form position, hidden as it was; on a `frame` of zero size it is kept and not drawn ([`Carry::Held`]); a position with no `frame` keeps no picture
/// ([`Carry::Dropped`]) and is left as it was.
pub fn carry_picture(doc: &mut Document, page: u32, from: &Carried, to_at: &ShapeRef) -> Result<Carry, Problem> {
    Ok(match org_picture::put(doc, page, to_at, Arc::clone(&from.foreign), from.hidden)? {
        org_picture::Put::Placed => Carry::Placed,
        org_picture::Put::Held => Carry::Held,
        org_picture::Put::NoFrame => Carry::Dropped,
    })
}
