//! Changing the family of an org chart, and the kind of a position: **`orgchart.change_family`** and **`orgchart.change_type`**, each one undo step.
//!
//! A change moves each position to the master of the same kind in the family (Change Shape's swap, `change.rs`: the shape keeps its `ID`, its cells,
//! data, text, picture and glue) and takes the new master's size round its centre: the "Apply Style" step. The layout after it is a step of its own
//! (`lay_out_again`). A family with no master of a kind takes its Staff card, and the marker brings the kind back later. A style worn by the page is
//! taken off before the swap and put on again after it, and words the data cannot take go with the position to their new home (`group_words`); a
//! Compact line is refused past `MAX_LINE_CHARS` characters. The chart's family is the page's row ([`FAMILY_ROW`], read to [`MAX_FAMILY_CHARS`]
//! characters), else the family the positions share, else Outline (`chart_family`); a drop of a position master takes it (`drop_master`).

mod group_words;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, Lookup, Owner, RowKey, ShapeRef, SheetRef, Text, TextPart, Value};

use super::org::{self, ChartRequest, Position};
use super::org_group::{Role, data_words};
use super::{org_group, org_locks, org_picture, org_style};
use crate::draw::change::{MAX_CHANGED_SHAPES, Replacement, change_shapes_keeping_ids};
use crate::draw::change_ids::{Move, follow_names};
use crate::draw::page::written::write_and_settle;
use crate::draw::{Problem, Reader, shape_mut, write_cells, write_length};
use crate::stencil::hooks::{self, Kind, Look};
use crate::stencil::orgchart::MARKER_ROW;
use crate::stencil::{self, MasterSpec};

// ---- the family of a chart ---------------------------------------------------------------------------------------------------------------------------------

/// The page's user row that holds the family chosen for its chart: the family's id (`Look::word`).
pub const FAMILY_ROW: &str = "DiaCraftOrgFamily";

/// The most characters the row is read to: a longer value is no choice (the limits).
pub const MAX_FAMILY_CHARS: usize = 32;

/// Two places this close, in drawing units, are one.
const SAME_PLACE: f64 = 1.0e-9;

/// The most characters a Compact card's line is written with.
pub(super) const MAX_LINE_CHARS: usize = 512;

/// What a change of family or of kind did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Moved {
    /// The positions of the page, and those whose master changed.
    pub positions: usize,
    pub changed: usize,
    /// Positions whose family has no master of their kind and took the family's Staff card.
    pub stood_in: usize,
    /// The style put on again over the new family, if the page wore one.
    pub style: Option<String>,
    /// Pictures kept on a frame of no size (the Vacancy's) and drawn nowhere, and pictures not kept because the new master has no frame (Compact).
    pub pictures_held: usize,
    pub pictures_dropped: usize,
    /// Whether the page's family row changed.
    pub chose: bool,
    /// The highest `ID` the swaps gave a shape (a member a new master made): the caller notes it as given (`Session::note_id`). `0` when no master changed.
    pub highest_id: u32,
}

/// What a drop of a master on a page is to make.
pub(crate) struct Dropping {
    /// The master to drop.
    pub spec: &'static MasterSpec,
    /// The chart's family, when the master dropped is not the one asked for.
    pub family: Option<Look>,
    /// The page's positions, when the rule read them (the page holds no choice): the drop's link reads them from here rather than walking the page again.
    pub positions: Option<Vec<Position>>,
}

/// A word a person typed that the position's data could not take.
struct Typed {
    text: Text,
    /// Whether it stood on the position's own text, in place of the field that shows it (the title of the ten families), and not on a member of its own.
    on_group: bool,
}

/// What a card holds before its master changes: read for every card first, so that the cards of one new master change together.
struct Card<'a> {
    position: &'a Position,
    spec: &'static MasterSpec,
    old_text: Option<Text>,
    typed: [Option<Typed>; 2],
    name: Option<Arc<str>>,
    picture: Option<org_group::Carried>,
}

fn family_addr() -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(FAMILY_ROW), "Value")
}

/// The text the page's own row holds, when it holds one of at most [`MAX_FAMILY_CHARS`] characters.
fn row_text(doc: &Document, page: u32) -> Option<&str> {
    let Lookup::Found(cell) = doc.page(page)?.sheet.lookup(&family_addr()) else { return None };
    let text = cell.value.as_ref()?.text();
    text.chars().nth(MAX_FAMILY_CHARS).is_none().then_some(text.trim())
}

/// The family page `page` chose: its row, when the row names one of the eleven families (blanks around the id and the case of its letters aside); `None` for no row, a
/// longer value or one that names no family.
pub(crate) fn chosen_family(doc: &Document, page: u32) -> Option<Look> {
    let word = row_text(doc, page)?;
    Look::ALL.into_iter().find(|look| look.word().eq_ignore_ascii_case(word))
}

/// The family of the built-in master the document's master `master` copies, when it is one of the ten families' (Compact's is not).
fn ten_family_of_master(doc: &Document, master: u32) -> Option<Look> {
    doc.master(master)
        .and_then(|own| stencil::builtin_of_master(own))
        .and_then(hooks::family_of)
        .map(|(look, _)| look)
        .filter(|look| *look != Look::Compact)
}

/// The family every position of the ten families among `positions` is of; Outline, the reference's default, when there is none or more than one. Each
/// master is looked up once.
fn shared_family(doc: &Document, positions: &[Position]) -> Look {
    let mut of_master: HashMap<u32, Option<Look>> = HashMap::new();
    let mut found: Option<Look> = None;
    for position in positions {
        let Some(master) = doc.shape(&position.at).and_then(|shape| shape.master) else { continue };
        let Some(look) = *of_master.entry(master).or_insert_with(|| ten_family_of_master(doc, master)) else { continue };
        match found {
            None => found = Some(look),
            Some(other) if other != look => return Look::Outline,
            Some(_) => {}
        }
    }
    found.unwrap_or(Look::Outline)
}

/// The family of the chart on `page`, whose positions are `positions` ([`org::positions`]): the page's choice ([`chosen_family`]), else the family all its
/// positions of the ten families share, else Outline.
pub(crate) fn chart_family(doc: &Document, page: u32, positions: &[Position]) -> Look {
    chosen_family(doc, page).unwrap_or_else(|| shared_family(doc, positions))
}

/// The family of the chart on `page` ([`chart_family`]) and whether the page holds a choice: what `orgchart.info` says.
pub(crate) fn family_of_chart(doc: &Document, page: u32, positions: &[Position]) -> (Look, bool) {
    match chosen_family(doc, page) {
        Some(look) => (look, true),
        None => (shared_family(doc, positions), false),
    }
}

/// Writes `look` as the page's choice, unless the row holds it already, and works out what reads the row. → whether it changed.
fn choose(doc: &mut Document, page: u32, look: Look) -> Result<bool, Problem> {
    if row_text(doc, page) == Some(look.word()) {
        return Ok(false);
    }
    let cell = Cell::constant(Value::from_text(look.word())).with_unit("STR");
    write_and_settle(doc, page, vec![(SheetRef::Page(page), family_addr(), CellEdit::Cell(cell))])?;
    Ok(true)
}

/// The master of the same kind as `spec` in the family `look`, when `spec` is a position master of the ten families of another family: its Staff card where `look` has none of
/// that kind. `None` for any other master (Compact's, and every master that is no position) and for one already of `look`.
pub(crate) fn in_family(spec: &MasterSpec, look: Look) -> Option<&'static MasterSpec> {
    let (own, kind) = hooks::family_of(spec).filter(|(own, kind)| *own != Look::Compact && kind.is_position())?;
    if own == look {
        return None;
    }
    target(look, kind).map(|(found, _)| found)
}

/// The master a drop of `spec` on `page` makes. A position master of the ten families is dropped as the master of the same kind in
/// the chart's family ([`chart_family`], [`in_family`]); any other master as itself, with nothing read. The page's positions are read only when it
/// holds no choice; a page past what the chart reads keeps the master asked for, and its drop says why (`org::on_drop`). Paste,
/// duplicate and Change Position Type keep the family a position has.
pub(crate) fn drop_master(doc: &Document, page: u32, spec: &'static MasterSpec) -> Dropping {
    let (found, positions) = family_rule(doc, page, spec);
    match found {
        Some((found, look)) => Dropping { spec: found, family: Some(look), positions },
        None => Dropping { spec, family: None, positions },
    }
}

/// [`drop_master`] for a caller that needs only the master a drop makes (the preview of a drop, `snap::drop_preview`): the chart family's master when the rule changes it.
pub(crate) fn dropped_as(doc: &Document, page: u32, spec: &MasterSpec) -> Option<&'static MasterSpec> {
    family_rule(doc, page, spec).0.map(|(found, _)| found)
}

/// The rule of [`drop_master`]: the master and the family a drop of `spec` takes when they are not `spec`'s, and the page's positions when they were read.
fn family_rule(doc: &Document, page: u32, spec: &MasterSpec) -> (Option<(&'static MasterSpec, Look)>, Option<Vec<Position>>) {
    if !hooks::family_of(spec).is_some_and(|(own, kind)| own != Look::Compact && kind.is_position()) {
        return (None, None);
    }
    let (look, positions) = match chosen_family(doc, page) {
        Some(look) => (look, None),
        None => match org::positions(doc, page) {
            Ok(positions) => (shared_family(doc, &positions), Some(positions)),
            Err(_) => return (None, None),
        },
    };
    (in_family(spec, look).map(|found| (found, look)), positions)
}

/// The family and the kind of the master the shape at `at` is an instance of, if it is one of the eleven families'.
fn master_family(doc: &Document, at: &ShapeRef) -> Option<(Look, Kind)> {
    hooks::family_of(stencil::builtin_of_master(doc.master(doc.shape(at)?.master?)?)?)
}

/// The master of `kind` in `look`, or the family's Staff card where it has none.
fn target(look: Look, kind: Kind) -> Option<(&'static MasterSpec, bool)> {
    hooks::master_of(look, kind).map(|m| (m, false)).or_else(|| hooks::master_of(look, Kind::Staff).map(|m| (m, true)))
}

fn marker() -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(MARKER_ROW), "Value")
}

/// Whether a text is fields alone: no characters but line breaks between its fields and its format marks (words a person typed are characters of their own).
fn fields_only(text: &Text) -> bool {
    text.parts.iter().all(|part| match part {
        TextPart::Chars(chars) => chars.chars().all(|c| matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')),
        _ => true,
    })
}

/// Whether two texts are the same sequence of runs and fields (the words a field shows apart).
fn same_form(a: &Text, b: &Text) -> bool {
    a.parts.len() == b.parts.len()
        && a.parts.iter().zip(&b.parts).all(|(x, y)| match (x, y) {
            (TextPart::Fld { ix: i, .. }, TextPart::Fld { ix: j, .. }) => i == j,
            _ => x == y,
        })
}

/// The plain characters of a text.
fn chars_of(text: &Text) -> String {
    text.parts.iter().filter_map(|part| if let TextPart::Chars(chars) = part { Some(&**chars) } else { None }).collect()
}

/// The `name` or `title` member (by `role`) of the position `at`, found by `org_group::parts` at any depth it reads.
fn member_of(doc: &Document, at: &ShapeRef, role: Role) -> Option<org_group::Member> {
    let parts = org_group::parts(doc, at);
    match role {
        Role::Name => parts.name().cloned(),
        Role::Title => parts.title().cloned(),
    }
}

/// The word `role` a person typed on its member of the position `at` that its data does not hold: the member's own text when that holds characters other than the position's data for the
/// word (a Compact card's line, written from that data, is no typing). After [`org_group::words_to_data`] that is a word the data could not take only. `None` where the member shows its
/// field. A word with no member of its own (the title of the ten families) is the position's own text's, when it holds characters ([`group_words::typed`]), for the card that shows it at
/// `target`.
fn typed_word(doc: &Document, at: &ShapeRef, role: Role, target: group_words::Target) -> Option<Typed> {
    let Some(member) = member_of(doc, at, role) else {
        return group_words::typed(doc, at, role, target).map(|text| Typed { text, on_group: true });
    };
    let text = doc.shape(&member.at)?.text.as_deref()?.clone();
    if fields_only(&text) {
        return None;
    }
    (chars_of(&text) != data_words(doc, at, role)).then_some(Typed { text, on_group: false })
}

/// Whether a position's own text becomes the new master's: it is the old master's or fields alone (`now`; `old` is the old master's text), or a word typed on it is taken off it
/// (`typed`) to be put back where the new card shows that word.
fn takes_masters_text(now: Option<&Text>, old: Option<&Text>, typed: &[Option<Typed>; 2]) -> bool {
    typed.iter().flatten().any(|word| word.on_group) || now.is_none_or(|now| fields_only(now) || old.is_some_and(|old| same_form(old, now)))
}

/// Writes the word `role` typed on the position `at`, where the new card shows that word: a word the position's data could not take ([`org_group::words_to_data`]: a position with no
/// such row, or words of more than one line) goes onto the new member, a Compact card's line included, which `compact_words` has written from the data; where the new card has no such
/// member, onto the card's own text in place of the field that shows the word, its other fields kept.
fn put_typed_word(doc: &mut Document, page: u32, at: &ShapeRef, role: Role, typed: Typed) -> Result<(), Problem> {
    let Some(member) = member_of(doc, at, role) else {
        // From a group's text to another's the marks go with the words; from a member's text they name that member's rows and are left.
        let words = if typed.on_group { typed.text } else { group_words::plain(&chars_of(&typed.text)) };
        return group_words::put(doc, page, at, role, &words);
    };
    if typed.on_group {
        group_words::fit_line(doc.shape(at).map_or(0, |shape| shape.id), &typed.text)?;
    }
    let shape = shape_mut(doc, page, &member.at.path).ok_or_else(|| Problem::failed("a member of the position went away"))?;
    shape.text = Some(Arc::new(typed.text));
    Ok(())
}

/// Where the position `position` is now: its own place in the page's list, which a swap in place keeps, else found by its `ID`. The page's positions are not read again for each
/// card of a chart.
fn place_of(doc: &Document, page: u32, position: &Position) -> Result<ShapeRef, Problem> {
    if doc.shape(&position.at).is_some_and(|shape| shape.id == position.id) {
        return Ok(position.at.clone());
    }
    doc.find_shape(Owner::Page(page), position.id).ok_or_else(|| Problem::failed("the position went away"))
}

/// The swap of the positions `moves` of a page (each to its master), keeping their size the new master's and their text the new family's where it was the old one's. The members
/// a new master makes take `ID`s above `above` (`Session::id_floor`) and above one another's; the highest is left in `moved`. The cards of one new master change in one call, which
/// reads the page once: the page is read for each master and not for each card.
fn swap(doc: &mut Document, page: u32, moves: &[(Position, &'static MasterSpec)], moved: &mut Moved, above: u32) -> Result<usize, Problem> {
    let before = doc.clone();
    let units = stencil::Units::of_page(doc, page);
    let mut cards = Vec::with_capacity(moves.len());
    // The `ID`s of the cards of each new master (by its `ID` in the drawing), in the order the masters are met.
    let mut batches: Vec<(u32, &'static MasterSpec, Vec<u32>)> = Vec::new();
    for (position, spec) in moves {
        // A position already wearing the target master needs no swap, and its picture must not come off for one that changes nothing (a change to the family it has keeps it).
        let master = stencil::ensure_master_in(doc, spec, units)?;
        if doc.shape(&position.at).and_then(|shape| shape.master) == Some(master) {
            continue;
        }
        let old_text = old_master_text(doc, &position.at);
        // A name or title that stands apart from the position's data (typed on a card whose file did not keep the two as one) is its data first, so that every
        // family shows it.
        org_group::words_to_data(doc, page, &position.at);
        let target = group_words::Target::of(spec);
        let typed = [Role::Name, Role::Title].map(|role| typed_word(doc, &position.at, role, target));
        let name = doc.shape(&position.at).and_then(|shape| shape.name_u.clone().or_else(|| shape.name.clone()));
        // The picture comes off the old frame (or the single shape) before the swap remakes the members, and goes onto the new frame after it.
        let picture = org_group::take_picture(doc, page, &position.at)?;
        match batches.iter_mut().find(|batch| batch.0 == master) {
            Some(batch) => batch.2.push(position.id),
            None => batches.push((master, spec, vec![position.id])),
        }
        cards.push(Card { position, spec, old_text, typed, name, picture });
    }
    let mut floor = above;
    let mut swapped = HashSet::new();
    for (_, spec, ids) in &batches {
        for ids in ids.chunks(MAX_CHANGED_SHAPES) {
            let done = change_shapes_keeping_ids(doc, page, ids, &Replacement::Builtin(spec), floor)?;
            floor = floor.max(done.highest_id);
            moved.highest_id = moved.highest_id.max(done.highest_id);
            if let Some(skipped) = done.skipped.first() {
                return Err(Problem::failed(format!("position {} could not change: {}", skipped.id, skipped.why)));
            }
            swapped.extend(done.changed);
        }
    }
    let mut touched = Vec::with_capacity(cards.len());
    // Where each card's middle stood before its size went to the new master's (each keeps its centre).
    let mut centres = Vec::with_capacity(cards.len());
    // Each position swapped, with the name a formula reached it by before: the swap gives an automatic name again.
    let mut named = Vec::with_capacity(cards.len());
    for Card { position, spec, old_text, typed, name, picture } in cards {
        if !swapped.contains(&position.id) {
            continue;
        }
        touched.push(position.id);
        let at = place_of(doc, page, position)?;
        centres.push((position.id, at.clone(), centre_of(doc, &at)));
        named.push(Move { at: at.clone(), was: position.id, now: position.id, name, stem: None });
        // The new family's size: the swap kept the old one as cells of the shape's own.
        let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the position went away"))?;
        {
            let mut counted = shape.counted_sheet();
            for name in ["Width", "Height"] {
                counted.remove_cell(&CellAddr::direct(name));
            }
        }
        // The new family's fields on the group (the title, or the Staff's name), where its words were the old master's (Compact's hidden word too) or fields alone; the
        // `name` member, made again from the new master, shows its own field.
        if takes_masters_text(shape.text.as_deref(), old_text.as_ref(), &typed)
            && let Some((text, _)) = hooks::dressing(spec)
        {
            shape.text = Some(Arc::new(text));
        }
        // A Compact card's lines are its members' words, written from the position's data; a name or title a person typed that the data could not take goes onto the new member.
        compact_words(doc, page, &at)?;
        for (role, text) in [Role::Name, Role::Title].into_iter().zip(typed) {
            if let Some(text) = text {
                put_typed_word(doc, page, &at, role, text)?;
            }
        }
        if let Some(picture) = &picture {
            match org_group::carry_picture(doc, page, picture, &at)? {
                org_group::Carry::Placed => {}
                org_group::Carry::Held => moved.pictures_held += 1,
                org_group::Carry::Dropped => moved.pictures_dropped += 1,
            }
        }
    }
    // The formulas that named a position by its old name name the new one, before the recalculation.
    follow_names(doc, page, &named)?;
    crate::draw::settle::settle(doc, &before, page, &touched, &[])?;
    recentre(doc, page, &centres)?;
    crate::draw::fields::refresh_all_after_edit(doc, &crate::draw::fields::Env::none());
    Ok(touched.len())
}

/// The middle of the box of the shape at `at`, in the frame of its parent.
fn centre_of(doc: &Document, at: &ShapeRef) -> (f64, f64) {
    let reader = Reader::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    reader.pose(&sheet).up((reader.number(&sheet, "Width") / 2.0, reader.number(&sheet, "Height") / 2.0))
}

/// A card whose local pin is not in the middle of its box has its middle put back where it was (`centres`, taken before the new master's size), once that size is
/// worked out: its `PinX` and `PinY` move, where they are values of its own. A card whose pin is in its middle does not move.
fn recentre(doc: &mut Document, page: u32, centres: &[(u32, ShapeRef, (f64, f64))]) -> Result<(), Problem> {
    let sized = doc.clone();
    let mut moved = Vec::new();
    for (id, at, was) in centres {
        let now = centre_of(doc, at);
        let (dx, dy) = (was.0 - now.0, was.1 - now.1);
        let shape = doc.shape(at).ok_or_else(|| Problem::failed("the position went away"))?;
        let own = ["PinX", "PinY"].iter().all(|name| shape.sheet.cell(name).is_some_and(|cell| !cell.owns_formula()));
        if !own || (dx.abs() <= SAME_PLACE && dy.abs() <= SAME_PLACE) || !dx.is_finite() || !dy.is_finite() {
            continue;
        }
        let sheet = SheetRef::Shape(at.clone());
        let reader = Reader::new(doc);
        let (x, y) = (reader.number(&sheet, "PinX") + dx, reader.number(&sheet, "PinY") + dy);
        write_length(doc, &sheet, "PinX", x)?;
        write_length(doc, &sheet, "PinY", y)?;
        moved.push(*id);
    }
    if moved.is_empty() {
        return Ok(());
    }
    crate::draw::settle::settle(doc, &sized, page, &moved, &[])
}

/// Writes a Compact card's `name` and `title` members' words from the position's Name and Title: what a change into Compact keeps of the person. The title, where the data has
/// none, is the kind the marker names. A line longer than [`MAX_LINE_CHARS`] is refused in words. Nothing for a position with no such members.
fn compact_words(doc: &mut Document, page: u32, at: &ShapeRef) -> Result<(), Problem> {
    let parts = org_group::parts(doc, at);
    let (Some(name), Some(title)) = (parts.name().cloned(), parts.title().cloned()) else { return Ok(()) };
    let lines = [(name, data_words(doc, at, Role::Name)), (title, data_words(doc, at, Role::Title))];
    for (member, words) in lines {
        if words.chars().count() > MAX_LINE_CHARS {
            return Err(Problem::bad(format!(
                "a line of position {} is longer than the {MAX_LINE_CHARS} characters a Compact card holds",
                member.id
            )));
        }
        let shape = shape_mut(doc, page, &member.at.path).ok_or_else(|| Problem::failed("a member of the position went away"))?;
        shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(words.as_str()))], ..Text::default() }));
    }
    Ok(())
}

/// The text a shape's master gives a shape dropped from it: what `hooks::dressing` made for it.
fn old_master_text(doc: &Document, at: &ShapeRef) -> Option<Text> {
    let master = doc.master(doc.shape(at)?.master?)?;
    hooks::dressing(stencil::builtin_of_master(master)?).map(|(text, _)| text)
}

/// Lays the chart of the page out again when it has links between its positions (`orgchart.relayout`'s layout). → whether it moved a position.
pub(crate) fn lay_out_again(doc: &mut Document, page: u32) -> Result<bool, Problem> {
    if org::chart(doc, page)?.links.is_empty() {
        return Ok(false);
    }
    Ok(org::lay_out(doc, page, &ChartRequest::default())?.changed)
}

/// Every position of `page` to the family `look`, each keeping its centre, and a style put on again over it: the "Apply Style"
/// step. The chart is not laid out here: the layout is a step of its own ([`lay_out_again`]). `above` is the floor of the new `ID`s (`Session::id_floor`).
pub(crate) fn change_family(doc: &mut Document, page: u32, look: Look, into_odg: bool, above: u32) -> Result<Moved, Problem> {
    let positions = org::positions(doc, page)?;
    // The page's choice, in the same undo step; on a page with no position, the row alone.
    let chose = choose(doc, page, look)?;
    if positions.is_empty() {
        return Ok(Moved { chose, ..Moved::default() });
    }
    let worn = org_style::page_style(doc, &positions);
    let style = (worn != org_style::DEFAULT && worn != org_style::MIXED).then_some(worn);
    if style.is_some() {
        org_style::change(doc, page, None, into_odg)?;
    }
    let mut moves = Vec::with_capacity(positions.len());
    let mut stood_in = 0;
    for position in &positions {
        let kind = Kind::of_word(&position.kind).or_else(|| master_family(doc, &position.at).map(|(_, k)| k)).unwrap_or(Kind::Position);
        let Some((spec, staff)) = target(look, kind) else { continue };
        stood_in += usize::from(staff);
        moves.push((position.clone(), spec));
    }
    let mut moved = Moved::default();
    let changed = org_locks::refuse_remake(doc, page, &positions, &moves).and_then(|()| swap(doc, page, &moves, &mut moved, above))?;
    if let Some(id) = &style {
        let family = crate::stencil::orgchart::families::family(id).ok_or_else(|| Problem::failed(format!("the style `{id}` is no style")))?;
        org_style::change(doc, page, Some(family), into_odg)?;
    }
    Ok(Moved { positions: positions.len(), changed, stood_in, style, chose, ..moved })
}

/// The positions `ids` of `page` to the master of `kind` in their own family, their marker written. `above` is the floor of the new `ID`s (`Session::id_floor`).
pub(crate) fn change_type(doc: &mut Document, page: u32, ids: &[u32], kind: Kind, above: u32) -> Result<Moved, Problem> {
    let word = kind.word().ok_or_else(|| Problem::bad("a position's kind is one of the seven positions"))?;
    let positions = org::positions(doc, page)?;
    let mut moves = Vec::new();
    let mut stood_in = 0;
    let mut seen = std::collections::HashSet::new();
    for id in ids {
        // A member's `ID` names its position.
        let found = org_group::position_of(doc, page, *id)?;
        if !seen.insert(found.id) {
            continue;
        }
        let position = positions
            .iter()
            .find(|p| p.id == found.id)
            .ok_or_else(|| Problem::bad(format!("shape {id} of page {page} is not a position of an org chart")))?;
        let look = master_family(doc, &position.at).map_or(Look::Outline, |(l, _)| l);
        let Some((spec, staff)) = target(look, kind) else { continue };
        if Kind::of_word(&position.kind) == Some(kind) && master_family(doc, &position.at) == Some((look, if staff { Kind::Staff } else { kind })) {
            continue;
        }
        stood_in += usize::from(staff);
        moves.push((position.clone(), spec));
    }
    let mut moved = Moved::default();
    let changed = org_locks::refuse_remake_deletes(doc, page, &moves).and_then(|()| swap(doc, page, &moves, &mut moved, above))?;
    let mut markers = Vec::with_capacity(moves.len());
    for (position, _) in &moves {
        markers.push((SheetRef::Shape(place_of(doc, page, position)?), marker(), CellEdit::Value(Value::from_text(word))));
    }
    write_cells(doc, markers)?;
    if changed > 0 {
        lay_out_again(doc, page)?;
    }
    Ok(Moved { positions: positions.len(), changed, stood_in, style: None, ..moved })
}

/// Hide Picture on a position's menu: hides its picture, or shows it again (`orgchart.picture_hide`). → whether it changed.
pub(crate) fn toggle_picture(doc: &mut Document, page: u32, id: u32) -> Result<bool, Problem> {
    let at = org::positions(doc, page)?
        .into_iter()
        .find(|p| p.id == id)
        .map(|p| p.at)
        .ok_or_else(|| Problem::bad(format!("shape {id} is not a position")))?;
    let now = org_picture::state(doc, &at);
    org_picture::hide_picture(doc, page, id, !now.hidden)
}

/// The id of the built-in stencil that holds family `family`'s masters (`outline` is the Organization Chart Shapes, `orgchart`; `round` is `orgchart-round`, and so on): what the
/// window opens in the Shapes window when a person chooses the family. `None` for a word that names no family.
pub fn stencil_of(family: &str) -> Option<&'static str> {
    Look::parse(family.trim()).map(Look::stencil)
}

/// The ten families of the Families gallery, each `(id, name)`, in the reference's Change Style order: no Compact, DiaCraft's name for the
/// reference's Cards. That is DiaCraft's own rule: `orgchart.change_family` still takes `compact`, so a drawing that already uses it keeps working.
pub fn families() -> Vec<(&'static str, &'static str)> {
    Look::GALLERY.iter().map(|l| (l.word(), l.name())).collect()
}

/// The family the positions of a page are of: its id, `mixed` when they are of several, `None` for a page with none of the eleven families' positions.
pub fn page_family(doc: &Document, positions: &[Position]) -> Option<String> {
    let mut found: Option<Look> = None;
    for position in positions {
        let Some((look, _)) = master_family(doc, &position.at) else { continue };
        match found {
            None => found = Some(look),
            Some(other) if other != look => return Some(org_style::MIXED.to_owned()),
            Some(_) => {}
        }
    }
    found.map(|l| l.word().to_owned())
}

/// The family the positions of page `page` are of ([`page_family`]): what the window's Families gallery marks. `None` for a page it cannot read or with no position of the families.
pub fn family_of_page(doc: &Document, page: u32) -> Option<String> {
    let positions = org::positions(doc, page).ok()?;
    page_family(doc, &positions)
}

/// A drawing of three positions of the family `id` (an executive over two managers, their words drawn as strokes): **the picture of the family's tile** in the window's gallery, on the same
/// board as the styles' tiles (`org_style::SAMPLE_WIDTH`).
pub fn sample(id: &str) -> Result<Document, Problem> {
    let look = Look::parse(id).ok_or_else(|| Problem::bad(format!("there is no org chart family `{id}`")))?;
    let mut doc = Document::new_blank();
    let page = doc.first_foreground_page().map(|p| p.id).ok_or_else(|| Problem::failed("a new drawing has no page"))?;
    crate::draw::set_size(&mut doc, page, crate::draw::SizeChoice::Custom { width: org_style::SAMPLE_WIDTH, height: org_style::SAMPLE_HEIGHT })?;
    let mut cards = [0_u32; 3];
    for (card, (kind, x, y)) in cards.iter_mut().zip([(Kind::Executive, 2.6, 2.3), (Kind::Manager, 1.35, 0.8), (Kind::Manager, 3.85, 0.8)]) {
        let spec = hooks::master_of(look, kind).ok_or_else(|| Problem::failed("a position master went away"))?;
        *card = crate::draw::drop_shape(&mut doc, page, spec, x, y)?.id;
    }
    let before = doc.clone();
    let mut writes = Vec::new();
    for position in org::positions(&doc, page)? {
        for (row, strokes) in [("Name", "\u{2014}\u{2014}\u{2014}\u{2014}"), ("Title", "\u{2014}\u{2014}\u{2014}")] {
            let addr = CellAddr::in_row("Property", None, RowKey::name(row), "Value");
            let cell = diacraft_doc::Cell::constant(Value::from_text(strokes)).with_unit("STR");
            writes.push((SheetRef::Shape(position.at.clone()), addr, CellEdit::Cell(cell)));
        }
    }
    write_cells(&mut doc, writes)?;
    let [boss, left, right] = cards;
    crate::draw::settle::settle(&mut doc, &before, page, &cards, &[])?;
    for report in [left, right] {
        let (from, to) = (crate::draw::End::Shape { id: boss, point: None }, crate::draw::End::Shape { id: report, point: None });
        crate::draw::add_connector_above(&mut doc, page, &from, &to, 0)?;
    }
    crate::draw::fields::refresh_all_after_edit(&mut doc, &crate::draw::fields::Env::none());
    Ok(doc)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/relayout/org_family/tests.rs"]
mod tests;
